/// End-to-end tests for the `timefmt` binary.
///
/// `env!("CARGO_BIN_EXE_timefmt")` は cargo が自動で展開するマクロで、
/// ビルド済みバイナリのフルパスを文字列として返す。
/// これにより実際に `Command::new(...)` でバイナリを起動できる。
///
/// stardial の tests/cli.rs と同じ構成。
/// CLI の「形」をテストし、内部実装の変更に強いテストを書く。
use std::process::Command;

fn timefmt() -> Command {
    Command::new(env!("CARGO_BIN_EXE_timefmt"))
}

// ── ヘルプ / バージョン ──────────────────────────────────────────────────────

#[test]
fn help_exits_zero() {
    let out = timefmt().arg("--help").output().unwrap();
    assert!(out.status.success(), "--help は exit 0 でなければならない");
}

#[test]
fn version_exits_zero_and_contains_name() {
    let out = timefmt().arg("--version").output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("timefmt"),
        "バージョン出力にバイナリ名を含むこと: {stdout:?}"
    );
}

// ── 不正な引数 ────────────────────────────────────────────────────────────────

#[test]
fn unknown_flag_exits_nonzero() {
    // 存在しないオプションは clap がエラーにして exit 2 で終了する
    let out = timefmt().arg("--no-such-flag").output().unwrap();
    assert!(
        !out.status.success(),
        "不明なフラグは非ゼロ終了すべき"
    );
}

#[test]
fn conflict_twelve_and_unix_exits_nonzero() {
    // cli.rs で conflicts_with_all を宣言済み → clap が弾く
    let out = timefmt().args(["--twelve", "--unix"]).output().unwrap();
    assert!(
        !out.status.success(),
        "--twelve と --unix は同時指定不可"
    );
}

#[test]
fn conflict_utc_and_unix_exits_nonzero() {
    let out = timefmt().args(["--utc", "--unix"]).output().unwrap();
    assert!(!out.status.success(), "--utc と --unix は同時指定不可");
}

#[test]
fn conflict_twelve_and_twentyfour_exits_nonzero() {
    let out = timefmt()
        .args(["--twelve", "--twentyfour"])
        .output()
        .unwrap();
    assert!(!out.status.success(), "--twelve と --twentyfour は同時指定不可");
}

// ── 出力の形 ─────────────────────────────────────────────────────────────────

#[test]
fn default_output_is_datetime_shaped() {
    // デフォルトフォーマット "%Y-%m-%d %H:%M:%S" は 19 文字
    let out = timefmt().output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        s.trim().len(),
        19,
        "デフォルト出力は 'YYYY-MM-DD HH:MM:SS' (19文字) のはず: {s:?}"
    );
}

#[test]
fn unix_flag_outputs_positive_integer() {
    // --unix は Unix エポック秒 (正の整数) を出力する
    let out = timefmt().arg("--unix").output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    let ts: i64 = s
        .trim()
        .parse()
        .unwrap_or_else(|_| panic!("整数であるはず: {s:?}"));
    assert!(ts > 0, "Unix タイムスタンプは正のはず: {ts}");
}

#[test]
fn custom_format_year_only() {
    // --format "%Y" → 4桁の年を出力する
    let out = timefmt().args(["--format", "%Y"]).output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    let year: u32 = s
        .trim()
        .parse()
        .unwrap_or_else(|_| panic!("4桁の年であるはず: {s:?}"));
    assert!(year >= 2024, "年が古すぎる: {year}");
}

#[test]
fn utc_flag_produces_datetime_shaped_output() {
    // --utc でも出力の「形」はデフォルトと同じ
    let out = timefmt().arg("--utc").output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    assert_eq!(s.trim().len(), 19, "UTC 出力も 19 文字のはず: {s:?}");
}

#[test]
fn twelve_flag_output_ends_with_am_or_pm() {
    // 12 時間表記 → 末尾が "AM" または "PM"
    let out = timefmt().arg("--twelve").output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    let trimmed = s.trim();
    assert!(
        trimmed.ends_with("AM") || trimmed.ends_with("PM"),
        "--twelve 出力は AM/PM で終わるはず: {trimmed:?}"
    );
}

#[test]
fn no_seconds_flag_produces_hhmm() {
    // --no-seconds → "HH:MM" (5 文字)
    let out = timefmt().arg("--no-seconds").output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        s.trim().len(),
        5,
        "--no-seconds 出力は 'HH:MM' (5文字) のはず: {s:?}"
    );
}

#[test]
fn twelve_no_seconds_produces_hhmm_ampm() {
    // --twelve --no-seconds → "HH:MM AM" (8 文字)
    let out = timefmt()
        .args(["--twelve", "--no-seconds"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    let trimmed = s.trim();
    // "HH:MM AM" or "HH:MM PM" = 8 chars
    assert_eq!(
        trimmed.len(),
        8,
        "--twelve --no-seconds 出力は 8 文字のはず: {trimmed:?}"
    );
    assert!(
        trimmed.ends_with("AM") || trimmed.ends_with("PM"),
        "AM/PM で終わるはず: {trimmed:?}"
    );
}
