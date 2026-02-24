use chrono::{Local, Utc};

/// ローカル時刻を指定フォーマットで文字列にして返す。
pub fn format_local(fmt: &str) -> String {
    Local::now().format(fmt).to_string()
}

/// UTC 時刻を指定フォーマットで文字列にして返す。
pub fn format_utc(fmt: &str) -> String {
    Utc::now().format(fmt).to_string()
}
