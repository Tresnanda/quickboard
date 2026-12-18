//! Chunked, encrypted file blobs (format v2).
//!
//! A blob is `blobs/<blob name>` (the name is a random id stored on the Item
//! row, never the Item id, so a re-encrypted blob can be written beside the
//! old one and swapped in by a database commit). Layout:
//!
//! ```text
//! header:  magic "QBB" (3) | version 2 (1) | key_id (16) | segment size u32be (4)
//! records: nonce (12) | ciphertext+tag     one per segment, in order
//! ```
//!
//! Each segment holds `segment size` plaintext bytes (the last may be shorter,
//! or empty for an empty file) and is sealed with its own random nonce and the
//! AAD `header | binding | segment index u64be | final flag (1)`. The binding is
//! the Item's (id, field "file", confidential, kind), as in [`crate::crypto`].
//! Reordering, dropping or swapping segments fails authentication, and a
//! truncated blob fails because its last record was not sealed as final.
//!
//! Blobs are written to a temp file, synced and renamed into place, and are
//! read as a stream ([`BlobReader`]) without loading the whole file.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::Path;

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, Nonce};

use crate::crypto::{
    cipher, random_nonce, Binding, DataKey, KeyId, FORMAT_VERSION, NONCE_LEN, TAG_LEN,
};
use crate::fsutil;

const MAGIC: [u8; 3] = *b"QBB";
const HEADER_LEN: usize = 3 + 1 + KeyId::LEN + 4;
/// Plaintext bytes per segment.
pub(crate) const SEGMENT_SIZE: usize = 64 * 1024;
/// Largest segment size a reader accepts from a header.
const MAX_SEGMENT_SIZE: usize = 16 * 1024 * 1024;

/// The file extension of v2 blobs.
pub(crate) const EXT: &str = "qb2";

/// A fresh, unique blob file name.
pub(crate) fn new_name() -> String {
    format!("{}.{EXT}", uuid::Uuid::new_v4())
}

fn header(key_id: KeyId, segment_size: u32) -> [u8; HEADER_LEN] {
    let mut h = [0u8; HEADER_LEN];
    h[..3].copy_from_slice(&MAGIC);
    h[3] = FORMAT_VERSION;
    h[4..20].copy_from_slice(&key_id.0);
    h[20..].copy_from_slice(&segment_size.to_be_bytes());
    h
}

fn aad(prefix: &[u8], index: u64, last: bool) -> Vec<u8> {
    let mut aad = Vec::with_capacity(prefix.len() + 9);
    aad.extend_from_slice(prefix);
    aad.extend_from_slice(&index.to_be_bytes());
    aad.push(last as u8);
    aad
}

fn aad_prefix(header: &[u8], binding: &Binding) -> Vec<u8> {
    let mut p = header.to_vec();
    binding.write_to(&mut p);
    p
}

/// Read until `buf` is full or the source ends; returns the bytes read.
fn read_full(src: &mut dyn Read, buf: &mut [u8]) -> io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match src.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

/// Encrypt everything `src` yields into `dir/name`, atomically. Returns the
/// plaintext size.
pub(crate) fn write(
    dir: &Path,
    name: &str,
    key: &DataKey,
    key_id: KeyId,
    binding: &Binding,
    src: &mut dyn Read,
) -> Result<u64, String> {
    let h = header(key_id, SEGMENT_SIZE as u32);
    let prefix = aad_prefix(&h, binding);
    let cipher = cipher(key);
    let mut size = 0u64;
    fsutil::write_with(&dir.join(name), |f| {
        let mut out = BufWriter::new(f);
        out.write_all(&h)?;
        let mut cur = vec![0u8; SEGMENT_SIZE];
        let mut next = vec![0u8; SEGMENT_SIZE];
        let mut cur_len = read_full(src, &mut cur)?;
        let mut index = 0u64;
        loop {
            // A segment is final when it is short or nothing follows it.
            let (last, next_len) = if cur_len < SEGMENT_SIZE {
                (true, 0)
            } else {
                let n = read_full(src, &mut next)?;
                (n == 0, n)
            };
            seal_segment(&cipher, &prefix, index, last, &cur[..cur_len], &mut out)?;
            size += cur_len as u64;
            if last {
                break;
            }
            std::mem::swap(&mut cur, &mut next);
            cur_len = next_len;
            index += 1;
        }
        out.flush()
    })
    .map_err(|e| format!("blob write failed: {e}"))?;
    Ok(size)
}

fn seal_segment(
    cipher: &Aes256Gcm,
    prefix: &[u8],
    index: u64,
    last: bool,
    plaintext: &[u8],
    out: &mut dyn Write,
) -> io::Result<()> {
    let nonce = random_nonce();
    let ct = cipher
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: plaintext,
                aad: &aad(prefix, index, last),
            },
        )
        .map_err(|e| io::Error::other(format!("encryption failed: {e}")))?;
    out.write_all(&nonce)?;
    out.write_all(&ct)
}

/// Remove `dir/name`; a missing file is not an error.
pub(crate) fn delete(dir: &Path, name: &str) -> io::Result<()> {
    match std::fs::remove_file(dir.join(name)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// A streaming decryptor over one blob. Yields plaintext segment by segment;
/// any tampering or truncation surfaces as an [`io::ErrorKind::InvalidData`]
/// error, never as silently short output.
pub struct BlobReader {
    src: BufReader<File>,
    cipher: Aes256Gcm,
    prefix: Vec<u8>,
    segment_size: usize,
    index: u64,
    /// The byte read past a full record while checking for more.
    carry: Option<u8>,
    buf: Vec<u8>,
    pos: usize,
    done: bool,
}

fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("file blob {msg}"))
}

impl BlobReader {
    pub(crate) fn open(
        dir: &Path,
        name: &str,
        key: &DataKey,
        key_id: KeyId,
        binding: &Binding,
    ) -> Result<BlobReader, String> {
        let file = File::open(dir.join(name)).map_err(|e| format!("file blob: {e}"))?;
        let mut src = BufReader::new(file);
        let mut h = [0u8; HEADER_LEN];
        let n = read_full(&mut src, &mut h).map_err(|e| e.to_string())?;
        if n < HEADER_LEN || h[..3] != MAGIC {
            return Err("file blob: not a v2 blob".into());
        }
        if h[3] != FORMAT_VERSION {
            return Err(format!("file blob: unsupported format version {}", h[3]));
        }
        if h[4..20] != key_id.0 {
            return Err("file blob: encrypted under another key".into());
        }
        let segment_size = u32::from_be_bytes([h[20], h[21], h[22], h[23]]) as usize;
        if segment_size == 0 || segment_size > MAX_SEGMENT_SIZE {
            return Err("file blob: bad segment size".into());
        }
        Ok(BlobReader {
            src,
            cipher: cipher(key),
            prefix: aad_prefix(&h, binding),
            segment_size,
            index: 0,
            carry: None,
            buf: Vec::new(),
            pos: 0,
            done: false,
        })
    }

    fn next_segment(&mut self) -> io::Result<()> {
        let record_len = NONCE_LEN + self.segment_size + TAG_LEN;
        let mut rec = vec![0u8; record_len];
        let mut n = 0;
        if let Some(b) = self.carry.take() {
            rec[0] = b;
            n = 1;
        }
        n += read_full(&mut self.src, &mut rec[n..])?;
        if n == 0 {
            return Err(invalid("is truncated (no final segment)"));
        }
        let last = if n < record_len {
            true
        } else {
            let mut one = [0u8; 1];
            match read_full(&mut self.src, &mut one)? {
                0 => true,
                _ => {
                    self.carry = Some(one[0]);
                    false
                }
            }
        };
        if n < NONCE_LEN + TAG_LEN {
            return Err(invalid("is truncated"));
        }
        let (nonce, ct) = rec[..n].split_at(NONCE_LEN);
        self.buf = self
            .cipher
            .decrypt(
                Nonce::from_slice(nonce),
                Payload {
                    msg: ct,
                    aad: &aad(&self.prefix, self.index, last),
                },
            )
            .map_err(|_| invalid("failed authentication (tampered or truncated)"))?;
        self.pos = 0;
        self.index += 1;
        self.done = last;
        Ok(())
    }
}

impl Read for BlobReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        while self.pos == self.buf.len() {
            if self.done || out.is_empty() {
                return Ok(0);
            }
            self.next_segment()?;
        }
        let n = out.len().min(self.buf.len() - self.pos);
        out[..n].copy_from_slice(&self.buf[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
}
