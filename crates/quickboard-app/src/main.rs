//! `quickboard`: the Rune app. The dogfood build by default; `--features production` is the
//! v1.0.0 release build ([`quickboard_app::identity::BUILD`]).
//!
//! ```text
//! quickboard                         run the app
//! quickboard --hidden                start in the menu bar (login launches pass it)
//! quickboard --demo                  (debug builds) run on throwaway demo data
//! quickboard --first-run             (debug builds) run on a throwaway empty folder (onboarding)
//! quickboard --import-from <dir>     (dogfood) copy a Quickboard data folder and its key in
//! ```
//!
//! Rune's own flags (`--snap`, `--tree`, `--script`, `--window`, …) work too in debug builds.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use quickboard_app::identity::BUILD;
use quickboard_app::launch::{DataSource, Launch};
use quickboard_app::login::HIDDEN_ARG;
use quickboard_app::platform::Platform;

fn main() -> ExitCode {
    // Before anything else: an update's `--apply-update` supervisor run (macOS) exits here, and
    // a relaunched update reports in to the supervisor that started it.
    #[cfg(target_os = "macos")]
    rune_update::macos::run_if_asked(|| None);
    rune::handoff::Handoff::new().init();

    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--import-from") {
        if BUILD.replaces_tauri {
            eprintln!("--import-from is a dogfood command; this is the production build.");
            return ExitCode::FAILURE;
        }
        let Some(dir) = args.get(i + 1) else {
            eprintln!("usage: quickboard --import-from <data dir>");
            return ExitCode::FAILURE;
        };
        return import(PathBuf::from(dir));
    }
    let allowed = quickboard_app::demo::ALLOWED;
    let first_run = allowed && args.iter().any(|a| a == "--first-run");
    let demo = first_run || (allowed && args.iter().any(|a| a == "--demo"));
    // Demo runs are throwaway and may run beside the real app (and headless snapshots).
    if !demo && !rune::single_instance(BUILD.bundle_id) {
        return ExitCode::SUCCESS;
    }
    let data = if demo {
        DataSource::Demo
    } else {
        DataSource::Identity
    };
    let mut launch = Launch::new(BUILD, data, Platform::native());
    launch.demo_seed = !first_run;
    launch.hidden = args.iter().any(|a| a == HIDDEN_ARG);
    if demo {
        launch.demo_flags = quickboard_app::launch::DemoFlags::from_env();
    } else if BUILD.replaces_tauri {
        launch.updater = Arc::new(quickboard_app::updater::RuneUpdater::system(BUILD));
        launch.check_updates_at_launch = true;
        launch.cutover_home = std::env::var_os("HOME")
            .filter(|h| !h.is_empty())
            .map(PathBuf::from);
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
    match quickboard_app::import::import_from(&dir, &BUILD) {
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
