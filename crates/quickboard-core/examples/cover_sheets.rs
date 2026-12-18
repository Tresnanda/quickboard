//! Renders the cover review sheets in `docs/design/`:
//!
//! ```sh
//! cargo run --release -p quickboard-core --example cover_sheets -- <out dir> [<refs dir>]
//! ```
//!
//! - `covers-silk.png`, `covers-dither.png`: all twelve tints at card size
//!   (356×264, the 2× board card), labelled.
//! - `covers-vs-refs.png` (only with `<refs dir>`, which holds the owner's
//!   reference JPEGs `2.jpg` and `4.jpg`): Silk renders beside crops of the
//!   references' gradient areas. The references are third-party designs, so
//!   this sheet is written to `~/dev/tmp/covers-review/`, never into the repo.

use std::path::Path;

use quickboard_core::covers::{self, CoverSource, CoverSpec, CoverStyle, Tint, CARD_2X};

const BG: [u8; 3] = [242, 241, 238];
const INK: [u8; 3] = [60, 60, 58];

struct Canvas {
    w: u32,
    h: u32,
    px: Vec<u8>,
}

impl Canvas {
    fn new(w: u32, h: u32) -> Self {
        let px = (0..w * h)
            .flat_map(|_| [BG[0], BG[1], BG[2], 255])
            .collect();
        Canvas { w, h, px }
    }

    fn blit(&mut self, x0: u32, y0: u32, w: u32, h: u32, rgba: &[u8]) {
        for y in 0..h {
            for x in 0..w {
                let (dx, dy) = (x0 + x, y0 + y);
                if dx >= self.w || dy >= self.h {
                    continue;
                }
                let s = ((y * w + x) * 4) as usize;
                let d = ((dy * self.w + dx) * 4) as usize;
                self.px[d..d + 4].copy_from_slice(&rgba[s..s + 4]);
            }
        }
    }

    fn text(&mut self, x0: u32, y0: u32, scale: u32, s: &str) {
        let mut x = x0;
        for ch in s.chars() {
            let rows = glyph(ch.to_ascii_uppercase());
            for (ry, bits) in rows.iter().enumerate() {
                for rx in 0..5 {
                    if bits & (0x10 >> rx) != 0 {
                        for sy in 0..scale {
                            for sx in 0..scale {
                                let (px, py) = (x + rx * scale + sx, y0 + ry as u32 * scale + sy);
                                if px < self.w && py < self.h {
                                    let d = ((py * self.w + px) * 4) as usize;
                                    self.px[d..d + 3].copy_from_slice(&INK);
                                }
                            }
                        }
                    }
                }
            }
            x += 6 * scale;
        }
    }

    fn save(&self, path: &Path) {
        let png = covers::encode_png(self.w, self.h, &self.px).unwrap();
        std::fs::write(path, png).unwrap();
        println!("wrote {}", path.display());
    }
}

/// A 5×7 bitmap font: the letters, digits and marks the labels use.
fn glyph(c: char) -> [u8; 7] {
    match c {
        'A' => [0x0e, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
        'B' => [0x1e, 0x11, 0x11, 0x1e, 0x11, 0x11, 0x1e],
        'C' => [0x0e, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0e],
        'D' => [0x1e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1e],
        'E' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x1f],
        'F' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x10],
        'G' => [0x0e, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0f],
        'H' => [0x11, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
        'I' => [0x0e, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0e],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1f],
        'M' => [0x11, 0x1b, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        'P' => [0x1e, 0x11, 0x11, 0x1e, 0x10, 0x10, 0x10],
        'R' => [0x1e, 0x11, 0x11, 0x1e, 0x14, 0x12, 0x11],
        'S' => [0x0f, 0x10, 0x10, 0x0e, 0x01, 0x01, 0x1e],
        'T' => [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0a, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0a],
        'X' => [0x11, 0x11, 0x0a, 0x04, 0x0a, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0a, 0x04, 0x04, 0x04, 0x04],
        '0' => [0x0e, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0e],
        '1' => [0x04, 0x0c, 0x04, 0x04, 0x04, 0x04, 0x0e],
        '2' => [0x0e, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1f],
        '3' => [0x1f, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0e],
        '4' => [0x02, 0x06, 0x0a, 0x12, 0x1f, 0x02, 0x02],
        '5' => [0x1f, 0x10, 0x1e, 0x01, 0x01, 0x11, 0x0e],
        '6' => [0x06, 0x08, 0x10, 0x1e, 0x11, 0x11, 0x0e],
        '7' => [0x1f, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0e, 0x11, 0x11, 0x0e, 0x11, 0x11, 0x0e],
        '9' => [0x0e, 0x11, 0x11, 0x0f, 0x01, 0x02, 0x0c],
        '-' => [0x00, 0x00, 0x00, 0x1f, 0x00, 0x00, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0c, 0x0c],
        ':' => [0x00, 0x0c, 0x0c, 0x00, 0x0c, 0x0c, 0x00],
        '/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
        _ => [0; 7],
    }
}

fn sheet(style: CoverStyle, out: &Path) {
    let (cw, ch) = CARD_2X;
    let (gap, label) = (24u32, 34u32);
    let cols = 4u32;
    let mut c = Canvas::new(gap + cols * (cw + gap), gap + 3 * (ch + label + gap));
    for (i, tint) in Tint::ALL.into_iter().enumerate() {
        let (col, row) = (i as u32 % cols, i as u32 / cols);
        let (x, y) = (gap + col * (cw + gap), gap + row * (ch + label + gap));
        let spec = CoverSpec {
            style,
            source: CoverSource::Tint(tint),
            width: cw,
            height: ch,
            seed: covers::seed_for(tint.name()),
        };
        c.blit(x, y, cw, ch, &covers::render(&spec));
        c.text(x, y + ch + 10, 3, tint.name());
    }
    c.save(out);
}

/// Decode a JPEG to RGBA8.
fn jpeg(path: &Path) -> (u32, u32, Vec<u8>) {
    use zune_jpeg::zune_core::bytestream::ZCursor;
    use zune_jpeg::zune_core::colorspace::ColorSpace;
    use zune_jpeg::zune_core::options::DecoderOptions;
    let bytes = std::fs::read(path).unwrap();
    let opts = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut d = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(&bytes), opts);
    let px = d.decode().unwrap();
    let (w, h) = d.dimensions().unwrap();
    (w as u32, h as u32, px)
}

fn crop(img: &(u32, u32, Vec<u8>), x0: u32, y0: u32, w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in y0..y0 + h {
        let s = ((y * img.0 + x0) * 4) as usize;
        out.extend_from_slice(&img.2[s..s + (w * 4) as usize]);
    }
    out
}

/// One reference crop and the two Silk tints shown under it.
struct RefCrop {
    label: &'static str,
    /// Index into the decoded references, then x, y, width, height.
    from: (usize, u32, u32, u32, u32),
    tints: [Tint; 2],
}

fn vs_refs(refs: &Path, out: &Path) {
    let imgs = [jpeg(&refs.join("2.jpg")), jpeg(&refs.join("4.jpg"))];
    // Gradient areas only: inside each card's cover, clear of rounded
    // corners and text.
    let crops = [
        RefCrop {
            label: "REF 2 LEFT",
            from: (0, 130, 128, 428, 222),
            tints: [Tint::Lilac, Tint::Sky],
        },
        RefCrop {
            label: "REF 2 RIGHT",
            from: (0, 642, 128, 428, 222),
            tints: [Tint::Violet, Tint::Rose],
        },
        RefCrop {
            label: "REF 4",
            from: (1, 190, 202, 300, 54),
            tints: [Tint::Clay, Tint::Amber],
        },
    ];
    let (gap, label) = (24u32, 34u32);
    let col_w = 428u32;
    let row_h = 222 + label + gap;
    let mut c = Canvas::new(gap + 3 * (col_w + gap), gap + 3 * row_h);
    // Row 1: the references. Rows 2–3: Silk at the same sizes, two tints
    // (with the seeds of their names) per reference.
    for (i, rc) in crops.iter().enumerate() {
        let (img, x0, y0, w, h) = rc.from;
        let x = gap + i as u32 * (col_w + gap);
        c.blit(x, gap, w, h, &crop(&imgs[img], x0, y0, w, h));
        c.text(x, gap + h + 10, 3, rc.label);
        for (row, t) in rc.tints.into_iter().enumerate() {
            let spec = CoverSpec {
                style: CoverStyle::Silk,
                source: CoverSource::Tint(t),
                width: w,
                height: h,
                seed: covers::seed_for(t.name()),
            };
            let y = gap + (row as u32 + 1) * row_h;
            c.blit(x, y, w, h, &covers::render(&spec));
            c.text(x, y + h + 10, 3, &format!("SILK {}", t.name()));
        }
    }
    c.save(out);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = Path::new(args.first().map(String::as_str).unwrap_or("docs/design"));
    std::fs::create_dir_all(out).unwrap();
    sheet(CoverStyle::Silk, &out.join("covers-silk.png"));
    sheet(CoverStyle::Dither, &out.join("covers-dither.png"));
    if let Some(refs) = args.get(1) {
        // Third-party reference crops: keep them out of the (public) repo.
        let home = std::env::var("HOME").expect("HOME");
        let review = Path::new(&home).join("dev/tmp/covers-review");
        std::fs::create_dir_all(&review).unwrap();
        vs_refs(Path::new(refs), &review.join("covers-vs-refs.png"));
    }
}
