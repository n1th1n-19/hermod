//! hermod: an adb-style command line tool for Linux phones, starting with PantheonOS.
//! This skeleton only answers `version` and `help`; the transport (SSH over USB) arrives in
//! PantheonOS phase 2.

use std::process::ExitCode;

/// Version of the PantheonOS link contract this build speaks (see pantheonOS docs/hermod-protocol.md).
const PROTOCOL: u32 = 1;

/// Commands that mirror adb, then PantheonOS extras.
const COMMANDS: &[(&str, &str)] = &[
    ("devices", "list phones on USB and the home network"),
    ("shell", "open a shell, or run one command"),
    ("exec-out", "run a command and pass its raw output through"),
    ("push", "copy files to the phone"),
    ("pull", "copy files from the phone"),
    ("install", "install a .deb package"),
    ("uninstall", "remove a package"),
    ("logcat", "follow the phone's logs"),
    ("bugreport", "collect logs and versions into a zip"),
    ("forward", "forward a local port to the phone"),
    ("reverse", "forward a phone port to this computer"),
    ("tcpip", "switch to Wi-Fi"),
    ("connect", "connect over Wi-Fi"),
    ("disconnect", "drop a Wi-Fi connection"),
    ("root", "start a root session"),
    ("reboot", "reboot, optionally into download mode"),
    ("sideload", "flash an image in download mode (asks first)"),
    (
        "pair",
        "trust this computer (approve on the phone with the PIN)",
    ),
    ("status", "memory, temperature, battery, loaded model"),
    ("models", "list, pull, load and remove models"),
    ("apis", "call the PantheonOS system API"),
    ("version", "print versions"),
    ("help", "print this list"),
];

fn main() -> ExitCode {
    let cmd = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "help".to_string());
    match cmd.as_str() {
        "version" | "--version" | "-V" => {
            println!("hermod {} (protocol {PROTOCOL})", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "help" | "--help" | "-h" => {
            println!(
                "hermod {}\n\nUsage: hermod <command> [args]\n",
                env!("CARGO_PKG_VERSION")
            );
            for (name, about) in COMMANDS {
                println!("  {name:<11} {about}");
            }
            ExitCode::SUCCESS
        }
        name if COMMANDS.iter().any(|(n, _)| *n == name) => {
            eprintln!("hermod: '{name}' is not implemented yet (arrives with PantheonOS phase 2)");
            ExitCode::from(2)
        }
        other => {
            eprintln!("hermod: unknown command '{other}'; see `hermod help`");
            ExitCode::from(2)
        }
    }
}
