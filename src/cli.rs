use clap::Parser;

/// timefmt — format the current time using chrono format strings
///
/// Examples:
///   timefmt                          # 2026-02-25 14:30:00
///   timefmt --format "%Y/%m/%d"      # 2026/02/25
///   timefmt --utc                    # UTC で出力
///   timefmt --unix                   # Unix タイムスタンプ
///   timefmt --twelve                 # 02:30:00 PM (12 時間表記)
///   timefmt --twelve --no-seconds    # 02:30 PM
///   timefmt --no-seconds             # 14:30 (秒なし 24 時間表記)
///   timefmt --log /tmp/timefmt.log   # デバッグログをファイルへ
#[derive(Parser, Debug, Clone)]
#[command(name = "timefmt", version, about, long_about = None)]
pub struct Args {
    /// chrono format string
    ///
    /// --twelve / --unix が指定された場合はこのフォーマットより優先される。
    #[arg(long, short = 'f', default_value = "%Y-%m-%d %H:%M:%S")]
    pub format: String,

    /// 12 時間表記で出力する (--unix / --twentyfour と同時指定不可)
    ///
    /// conflicts_with によって clap が引数の組み合わせを自動検証する。
    /// コード本体で「もし両方指定されたら…」と書かずに済む。
    #[arg(long, conflicts_with_all = ["twentyfour", "unix"])]
    pub twelve: bool,

    /// 明示的に 24 時間表記を指定する (--twelve と同時指定不可)
    #[arg(long)]
    pub twentyfour: bool,

    /// 秒を省略する (--unix と同時指定不可)
    ///
    /// --twelve と組み合わせると "%I:%M %p"、単体だと "%H:%M" になる。
    #[arg(long, conflicts_with = "unix")]
    pub no_seconds: bool,

    /// Use UTC instead of local time
    #[arg(long, conflicts_with = "unix")]
    pub utc: bool,

    /// Output Unix timestamp (seconds since epoch)
    #[arg(long)]
    pub unix: bool,

    /// Write debug logs to this file
    ///
    /// stardial の --log と同等。WorkerGuard を main() で保持することで
    /// プロセス終了直前に確実に flush される。
    #[arg(long, value_name = "FILE")]
    pub log: Option<String>,
}

impl Args {
    /// フラグの組み合わせから最終的なフォーマット文字列を決定する。
    ///
    /// 優先順位: --unix > --twelve > --no-seconds > --format (デフォルト)
    ///
    /// この関数が存在することで `main()` はフラグの意味を意識しなくて済む。
    /// 「解決ロジックをここに閉じ込める」という設計は stardial と同じ。
    pub fn effective_format(&self) -> String {
        if self.unix {
            // --unix は chrono の %s (Unix 秒) に固定。他のフラグは無意味になる
            "%s".to_string()
        } else if self.twelve {
            if self.no_seconds {
                "%I:%M %p".to_string()
            } else {
                "%I:%M:%S %p".to_string()
            }
        } else if self.no_seconds {
            "%H:%M".to_string()
        } else {
            self.format.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // テスト専用のデフォルト構造体。実際の Args::parse() は呼ばない。
    // これにより単体テストが CLI なしで動く。
    fn default_args() -> Args {
        Args {
            format: "%Y-%m-%d %H:%M:%S".into(),
            twelve: false,
            twentyfour: false,
            no_seconds: false,
            utc: false,
            unix: false,
            log: None,
        }
    }

    #[test]
    fn test_default_format_passthrough() {
        // フラグ未指定 → --format の値がそのまま返る
        let args = default_args();
        assert_eq!(args.effective_format(), "%Y-%m-%d %H:%M:%S");
    }

    #[test]
    fn test_unix_flag_overrides_format() {
        // --unix はすべてのフォーマットフラグより優先される
        let args = Args { unix: true, ..default_args() };
        assert_eq!(args.effective_format(), "%s");
    }

    #[test]
    fn test_custom_format() {
        // --format に任意の chrono フォーマットを渡せる
        let args = Args {
            format: "%Y/%m/%d".into(),
            ..default_args()
        };
        assert_eq!(args.effective_format(), "%Y/%m/%d");
    }

    #[test]
    fn test_twelve_with_seconds() {
        // --twelve だけ → 秒を含む 12 時間表記
        let args = Args { twelve: true, ..default_args() };
        assert_eq!(args.effective_format(), "%I:%M:%S %p");
    }

    #[test]
    fn test_twelve_no_seconds() {
        // --twelve --no-seconds → 秒なし 12 時間表記
        let args = Args {
            twelve: true,
            no_seconds: true,
            ..default_args()
        };
        assert_eq!(args.effective_format(), "%I:%M %p");
    }

    #[test]
    fn test_no_seconds_only() {
        // --no-seconds だけ → 秒なし 24 時間表記
        let args = Args { no_seconds: true, ..default_args() };
        assert_eq!(args.effective_format(), "%H:%M");
    }
}
