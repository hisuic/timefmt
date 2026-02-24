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

impl Args {
    /// フラグの組み合わせから最終的なフォーマット文字列を決定する。
    pub fn effective_format(&self) -> String {
        if self.unix {
            // --unix は chrono の %s (Unix 秒) に固定
            "%s".to_string()
        } else {
            self.format.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_args() -> Args {
        Args {
            format: "%Y-%m-%d %H:%M:%S".into(),
            utc: false,
            unix: false,
        }
    }

    #[test]
    fn test_default_format_passthrough() {
        let args = default_args();
        assert_eq!(args.effective_format(), "%Y-%m-%d %H:%M:%S");
    }

    #[test]
    fn test_unix_flag_overrides_format() {
        let args = Args { unix: true, ..default_args() };
        assert_eq!(args.effective_format(), "%s");
    }

    #[test]
    fn test_custom_format() {
        let args = Args {
            format: "%Y/%m/%d".into(),
            ..default_args()
        };
        assert_eq!(args.effective_format(), "%Y/%m/%d");
    }
}
