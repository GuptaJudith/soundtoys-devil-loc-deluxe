//! Minimal command-line interface for the Soundtoys Devil Loc Deluxe helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Soundtoys Devil Loc Deluxe v3.3.19 - Windows helper\n\
     \n\
     USAGE:\n\
         soundtoys-devil-loc-deluxe-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Soundtoys Devil Loc Deluxe\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Soundtoys Devil Loc Deluxe and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
