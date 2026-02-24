use clap::Parser;

/// timefmt — format the current time using chrono format strings
///
/// Examples:
///   timefmt                         # 2026-02-25 14:30:00
///   timefmt --format "%Y/%m/%d"     # 2026/02/25
///   timefmt --utc                   # UTC で出力
///   timefmt --unix                  # Unix タイムスタンプ
#[derive(Parser, Debug, Clone)]
#[command(name = "timefmt", version, about, long_about = None)]
pub struct Args {
    /// chrono format string
    #[arg(long, short = 'f', default_value = "%Y-%m-%d %H:%M:%S")]
    pub format: String,

    /// Use UTC instead of local time
    #[arg(long, conflicts_with = "unix")]
    pub utc: bool,

    /// Output Unix timestamp (seconds since epoch)
    #[arg(long)]
    pub unix: bool,
}
