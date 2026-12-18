//! Times one board-card cover at 2× (356×264), per style, in this build:
//!
//! ```sh
//! cargo run --release -p quickboard-core --example cover_bench
//! ```
//!
//! Draws every tint several times and prints the median and worst time per
//! cover for drawing alone and for drawing plus PNG encoding (what
//! `Core::cover_image` does on a cache miss, before encrypting).

use std::time::{Duration, Instant};

use quickboard_core::covers::{self, CoverSource, CoverSpec, CoverStyle, Tint, CARD_2X};

fn time(mut f: impl FnMut()) -> Duration {
    let t = Instant::now();
    f();
    t.elapsed()
}

fn report(label: &str, mut v: Vec<Duration>) {
    v.sort();
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    println!(
        "{label:<22} median {:6.2} ms   worst {:6.2} ms   ({} runs)",
        ms(v[v.len() / 2]),
        ms(v[v.len() - 1]),
        v.len()
    );
}

fn main() {
    let rounds = 5;
    for style in [CoverStyle::Silk, CoverStyle::Dither] {
        let (mut draw, mut full) = (Vec::new(), Vec::new());
        for round in 0..rounds {
            for (i, tint) in Tint::ALL.into_iter().enumerate() {
                let spec = CoverSpec {
                    style,
                    source: CoverSource::Tint(tint),
                    width: CARD_2X.0,
                    height: CARD_2X.1,
                    seed: (round * 100 + i) as u64,
                };
                draw.push(time(|| {
                    std::hint::black_box(covers::render(&spec));
                }));
                full.push(time(|| {
                    std::hint::black_box(covers::render_png(&spec).unwrap());
                }));
            }
        }
        let name = format!("{style:?}");
        report(&format!("{name} draw"), draw);
        report(&format!("{name} draw + PNG"), full);
    }
}
