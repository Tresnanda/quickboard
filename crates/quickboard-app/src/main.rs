//! `quickboard`: the dogfood build of the Rune app.
//!
//! ```text
//! quickboard                         run the dogfood app
//! quickboard --demo                  (debug builds) run on throwaway demo data
//! quickboard --first-run             (debug builds) run on a throwaway empty folder (onboarding)
//! quickboard --import-from <dir>     copy a Quickboard data folder and its key into dogfood
//! ```
//!
//! Rune's own flags (`--snap`, `--tree`, `--script`, `--window`, …) work too in debug builds.

use std::path::PathBuf;
use std::process::ExitCode;

use quickboard_app::identity::DOGFOOD;
use quickboard_app::launch::{DataSource, Launch};
use quickboard_app::platform::Platform;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--import-from") {
        let Some(dir) = args.get(i + 1) else {
            eprintln!("usage: quickboard --import-from <data dir>");
            return ExitCode::FAILURE;
        };
        return import(PathBuf::from(dir));
    }
    let first_run = cfg!(debug_assertions) && args.iter().any(|a| a == "--first-run");
    let demo = first_run || (cfg!(debug_assertions) && args.iter().any(|a| a == "--demo"));
    // Demo runs are throwaway and may run beside the dogfood app (and headless snapshots).
    if !demo && !rune::single_instance(DOGFOOD.bundle_id) {
        return ExitCode::SUCCESS;
    }
    let data = if demo {
        DataSource::Demo
    } else {
        DataSource::Identity
    };
    let mut launch = Launch::new(DOGFOOD, data, Platform::native());
    launch.demo_seed = !first_run;
    if demo {
        launch.demo_flags = quickboard_app::launch::DemoFlags::from_env();
    }
    quickboard_app::app::build(launch).run();
    ExitCode::SUCCESS
}

fn import(dir: PathBuf) -> ExitCode {
    println!(
        "Importing {} into the dogfood app. Quit the installed Quickboard first; macOS may ask \
         for your keychain password to read its key.",
        dir.display()
    );
    match quickboard_app::import::import_from(&dir, &DOGFOOD) {
        Ok(report) => {
            println!(
                "Imported {} files into {} ({} items readable).",
                report.files,
                report.destination.display(),
                report.items
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Import failed: {e}");
            ExitCode::FAILURE
        }
    }
}
