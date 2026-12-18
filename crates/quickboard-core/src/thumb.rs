//! Clip thumbnails: a PNG decoded row by row and box-filtered down, so a
//! large screenshot never sits in memory as full RGBA.

use std::io::Cursor;

/// Longest side of a clip thumbnail, in pixels (the lane shows them at 44 pt).
pub(crate) const THUMB_MAX: u32 = 88;
/// Decoder allocation cap (interlaced images need a whole frame).
const DECODE_LIMIT: usize = 256 * 1024 * 1024;

/// A PNG thumbnail of `png`, at most `max` pixels on its longest side, or
/// `None` when the bytes are not a decodable PNG.
pub(crate) fn png_thumbnail(png: &[u8], max: u32) -> Option<Vec<u8>> {
    let mut dec = png::Decoder::new_with_limits(
        Cursor::new(png),
        png::Limits {
            bytes: DECODE_LIMIT,
        },
    );
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().ok()?;
    let (w, h, interlaced) = {
        let info = reader.info();
        (info.width, info.height, info.interlaced)
    };
    if w == 0 || h == 0 {
        return None;
    }
    let (color, _) = reader.output_color_type();
    let channels = match color {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => return None,
    };
    let scale = (max as f64 / w.max(h) as f64).min(1.0);
    let tw = ((w as f64 * scale).round() as u32).max(1);
    let th = ((h as f64 * scale).round() as u32).max(1);
    let mut acc = vec![0u64; (tw * th * 4) as usize];
    let mut cnt = vec![0u32; (tw * th) as usize];

    let mut add_row = |y: u32, row: &[u8]| {
        let ty = (y as u64 * th as u64 / h as u64) as u32;
        for x in 0..w {
            let tx = (x as u64 * tw as u64 / w as u64) as u32;
            let p = &row[(x as usize) * channels..(x as usize + 1) * channels];
            let rgba = match channels {
                1 => [p[0], p[0], p[0], 255],
                2 => [p[0], p[0], p[0], p[1]],
                3 => [p[0], p[1], p[2], 255],
                _ => [p[0], p[1], p[2], p[3]],
            };
            let i = (ty * tw + tx) as usize;
            for c in 0..4 {
                acc[i * 4 + c] += rgba[c] as u64;
            }
            cnt[i] += 1;
        }
    };

    if interlaced {
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let out = reader.next_frame(&mut buf).ok()?;
        for y in 0..h {
            let start = y as usize * out.line_size;
            add_row(y, &buf[start..start + out.line_size]);
        }
    } else {
        let mut y = 0;
        while let Some(row) = reader.next_row().ok()? {
            if y >= h {
                break;
            }
            add_row(y, row.data());
            y += 1;
        }
    }

    let mut px = vec![0u8; (tw * th * 4) as usize];
    for i in 0..(tw * th) as usize {
        let n = cnt[i].max(1) as u64;
        for c in 0..4 {
            px[i * 4 + c] = (acc[i * 4 + c] / n) as u8;
        }
    }
    encode_rgba(tw, th, &px)
}

pub(crate) fn encode_rgba(w: u32, h: u32, px: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().ok()?;
        writer.write_image_data(px).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(png: &[u8]) -> (u32, u32, Vec<u8>) {
        let mut r = png::Decoder::new(Cursor::new(png)).read_info().unwrap();
        let mut buf = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut buf).unwrap();
        (info.width, info.height, buf)
    }

    #[test]
    fn a_large_image_shrinks_to_the_max_side_keeping_its_aspect() {
        let (w, h) = (400u32, 200u32);
        let px: Vec<u8> = (0..w * h).flat_map(|_| [200, 10, 10, 255]).collect();
        let png = encode_rgba(w, h, &px).unwrap();
        let (tw, th, buf) = decode(&png_thumbnail(&png, 88).unwrap());
        assert_eq!((tw, th), (88, 44));
        assert_eq!(
            &buf[..4],
            &[200, 10, 10, 255],
            "colour survives the box filter"
        );
    }

    #[test]
    fn a_small_image_keeps_its_size_and_garbage_gives_none() {
        let png = encode_rgba(3, 2, &[9u8; 24]).unwrap();
        let (tw, th, _) = decode(&png_thumbnail(&png, 88).unwrap());
        assert_eq!((tw, th), (3, 2));
        assert!(png_thumbnail(b"not a png", 88).is_none());
    }
}
