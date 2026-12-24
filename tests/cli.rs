use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rusty_ulid"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn version() {
    let output = run(&["--version"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim_end(),
        concat!("rusty_ulid ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn help() {
    let output = run(&["--help"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let help = String::from_utf8(output.stdout).unwrap();
    assert!(help.contains("rusty_ulid [options] <args>..."));
    assert!(help.contains("--verbose"));
}

#[test]
fn valid_ulid_is_accepted_silently() {
    let output = run(&["01ARZ3NDEKTSV4RRFFQ69G5FAV"]);
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

#[test]
fn invalid_ulid_is_reported_on_stderr() {
    let output = run(&["01ARZ3NDEKTSV4RRFFQ69G5FAV", "foo"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap().trim_end(),
        r#"Invalid ULID strings: ["foo"]"#
    );
}

#[cfg(all(feature = "rand", any(feature = "chrono", feature = "time")))]
#[test]
fn no_args_generates_a_ulid() {
    let output = run(&[]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let text = stdout.trim_end();
    assert_eq!(text.parse::<rusty_ulid::Ulid>().unwrap().to_string(), text);
}

#[cfg(not(all(feature = "rand", any(feature = "chrono", feature = "time"))))]
#[test]
fn no_args_reports_unsupported_generation() {
    let output = run(&[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim_end(),
        "Generation of ULID not supported."
    );
}
