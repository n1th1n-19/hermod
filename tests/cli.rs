use std::process::Command;

fn hermod(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_hermod"))
        .args(args)
        .output()
        .expect("hermod runs")
}

#[test]
fn version_prints_tool_and_protocol_versions() {
    let out = hermod(&["version"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("hermod 0.0.1"), "{text}");
    assert!(text.contains("protocol 1"), "{text}");
}

#[test]
fn help_lists_adb_style_commands() {
    let out = hermod(&["help"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    for cmd in [
        "devices", "shell", "push", "pull", "logcat", "reboot", "pair",
    ] {
        assert!(text.contains(cmd), "help is missing {cmd}: {text}");
    }
}

#[test]
fn planned_command_says_not_implemented_and_exits_2() {
    let out = hermod(&["shell"]);
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("not implemented yet"), "{err}");
}

#[test]
fn unknown_command_exits_2() {
    let out = hermod(&["frobnicate"]);
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("unknown command"), "{err}");
}
