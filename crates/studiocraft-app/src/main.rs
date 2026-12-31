#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! studiocraft-app: L3 desktop host for StudioCraft (eframe/egui) plus `--smoke`.
//!
//! The GUI calls `studiocraft_core::dispatch` in-process. `--smoke` runs the
//! same parity checks without opening a window for CI.
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(clippy::unimplemented)]
#![deny(clippy::todo)]

/// English-as-key translation: `tl!(loc, "Text")` returns the locale's
/// translation, or the English source text when no row exists. Defined at
/// the crate root so the textual scope of every module sees it.
/// It must come before `mod app;`: macro_rules scope is textual.
macro_rules! tl {
    ($loc:expr, $key:literal) => {
        studiocraft_core::i18n::t($loc, $key)
    };
}

/// `tlf!(loc, "Hi {name}", "name" => value)` fills placeholders.
macro_rules! tlf {
    ($loc:expr, $key:literal, $($name:literal => $value:expr),* $(,)?) => {
        studiocraft_core::i18n::fmt(
            &studiocraft_core::i18n::t($loc, $key),
            &[$(($name, $value)),*],
        )
    };
}

/// `tln!(loc, "{n} item", "{n} items", n)` picks the locale's plural form.
macro_rules! tln {
    ($loc:expr, $one:literal, $other:literal, $n:expr) => {
        studiocraft_core::i18n::trn($loc, $one, $other, $n)
    };
}

mod app;

use app::{run_smoke_checks, StudioApp};

fn print_usage() {
    eprintln!("usage: studiocraft-app [--smoke]");
    eprintln!("  --smoke   headless parity checks (no window), exit 0 on success");
    eprintln!("  no args   open the StudioCraft host");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // Install the translation catalogs before anything draws.
    studiocraft_core::i18n::init();

    if args.iter().any(|arg| arg == "--smoke") {
        match run_smoke_checks() {
            Ok(lines) => {
                for line in lines {
                    println!("{line}");
                }
                println!("smoke: PASS");
            }
            Err(error) => {
                eprintln!("[studiocraft-app] smoke FAILED: {error}");
                std::process::exit(1);
            }
        }
        return;
    }

    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        print_usage();
        return;
    }

    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([960.0, 600.0]),
        ..Default::default()
    };
    let run = eframe::run_native(
        "StudioCraft",
        native_options,
        Box::new(
            |cc| -> Result<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>> {
                Ok(Box::new(StudioApp::new(cc)))
            },
        ),
    );
    if let Err(error) = run {
        eprintln!("[studiocraft-app] failed to start: {error}");
        std::process::exit(1);
    }
}
