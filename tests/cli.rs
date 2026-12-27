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

#[cfg(feature = "rand")]
#[test]
fn no_args_generates_a_ulid() {
    let output = run(&[]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let text = stdout.trim_end();
    assert_eq!(text.parse::<rusty_ulid::Ulid>().unwrap().to_string(), text);
}

#[cfg(all(feature = "rand", not(any(feature = "time", feature = "chrono"))))]
#[test]
fn verbose_generation_without_date_libraries_prints_unix_milliseconds() {
    let output = run(&["-v"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let mut lines = stdout.lines();
    let ulid = lines.next().unwrap().parse::<rusty_ulid::Ulid>().unwrap();
    assert_eq!(lines.next().unwrap(), ulid.timestamp().to_string());
}

#[cfg(feature = "chrono")]
#[test]
fn verbose_chrono_prints_utc_with_milliseconds() {
    let ulid = "01CB2EMMMV8P51SCR9ZH8K64CX";
    let output = run(&["-v", ulid]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("{ulid}\n2018-04-14T16:08:33.691Z\n\n")
    );
}

#[cfg(feature = "chrono")]
#[test]
fn verbose_chrono_formats_five_digit_years_and_continues() {
    let last = "76EZ91ZPZZ0000000000000000";
    let first_extended = "76EZ91ZQ000000000000000000";
    let max = "7ZZZZZZZZZZZZZZZZZZZZZZZZZ";
    let epoch = "00000000000000000000000000";
    let output = run(&["--verbose", last, first_extended, max, epoch]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!(
            "{last}\n9999-12-31T23:59:59.999Z\n\n\
             {first_extended}\n+10000-01-01T00:00:00.000Z\n\n\
             {max}\n+10889-08-02T05:31:50.655Z\n\n\
             {epoch}\n1970-01-01T00:00:00.000Z\n\n"
        )
    );
}

#[cfg(all(feature = "time", not(feature = "chrono")))]
#[test]
fn verbose_time_falls_back_to_unix_milliseconds_and_continues() {
    let max = "7ZZZZZZZZZZZZZZZZZZZZZZZZZ";
    let epoch = "00000000000000000000000000";
    let output = run(&["--verbose", max, epoch]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("{max}\n281474976710655\n\n{epoch}\n1970-01-01T00:00:00Z\n\n")
    );
}

#[cfg(not(feature = "rand"))]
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
