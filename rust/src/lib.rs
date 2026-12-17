pub mod appmenu;
pub mod audio;
pub mod aur;
pub mod autostart;
pub mod bus;
pub mod checks;
pub mod config;
pub mod disk_health;
pub mod history;
pub mod layout;
pub mod metadata;
pub mod migrate;
pub mod printers;
pub mod search;
pub mod session;
pub mod share;
pub mod usb;
pub mod util;

use anyhow::{bail, Result};
use std::env;

pub fn run() -> i32 {
    let mut args = env::args().skip(1);
    let Some(tool) = args.next() else {
        print_usage();
        return 0;
    };
    let args: Vec<String> = args.collect();

    match dispatch(&tool, &args) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{}", format_error(&error));
            1
        }
    }
}

pub fn dispatch(tool: &str, args: &[String]) -> Result<i32> {
    match tool {
        "werlist99-bus" | "bus" => bus::run(args),
        "werlist99-layout" | "layout" => layout::run(args),
        "werlist99-search" | "search" => search::run(args),
        "werlist99-aur" | "aur" => aur::run(args),
        "werlist99-appmenu" | "appmenu" => appmenu::run(args),
        "werlist99-migrate" | "migrate" => migrate::run(args),
        "werlist99-autostart" | "autostart" => autostart::run(args),
        "werlist99-disk-health" | "disk-health" => disk_health::run(args),
        "werlist99-share" | "share" => share::run(args),
        "werlist99-printers" | "printers" => printers::run(args),
        "werlist99-history" | "history" => history::run(args),
        "werlist99-usb" | "usb" => usb::run(args),
        "werlist99-session" | "session" => session::run(args),
        "werlist99-audio" | "audio" => audio::run(args),
        "check-settings" => checks::run_settings(args),
        "ci-check" => checks::run_ci(args),
        "metadata" => metadata::run(args),
        "help" | "--help" | "-h" | "werlist99-tools" => {
            print_usage();
            Ok(0)
        }
        _ => bail!("unknown Rust tool: {tool}; run werlist99-tools --help"),
    }
}

fn print_usage() {
    println!(
        "Werlist99 Rust tools\n\
         Usage: werlist99-tools <tool> [arguments]\n\
         Tools: bus, layout, search, aur, appmenu, migrate, autostart, disk-health, share, printers, history, usb, session, audio, check-settings, ci-check, metadata"
    );
}

fn format_error(error: &anyhow::Error) -> String {
    format!("error: {error:#}")
}
