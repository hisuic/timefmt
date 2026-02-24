use chrono::{Local, Utc};

/// ローカル時刻を指定フォーマットで文字列にして返す。
pub fn format_local(fmt: &str) -> String {
    Local::now().format(fmt).to_string()
}

/// UTC 時刻を指定フォーマットで文字列にして返す。
pub fn format_utc(fmt: &str) -> String {
    Utc::now().format(fmt).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_local_nonempty() {
        // フォーマット結果が空でないことを確認
        assert!(!format_local("%Y-%m-%d").is_empty());
    }

    #[test]
    fn test_format_utc_nonempty() {
        assert!(!format_utc("%H:%M:%S").is_empty());
    }

    #[test]
    fn test_format_year_is_four_digits() {
        // %Y は必ず4桁の数字になる
        let year = format_local("%Y");
        assert_eq!(year.len(), 4);
        assert!(year.parse::<u32>().is_ok(), "year should be numeric: {year}");
    }

    #[test]
    fn test_format_unix_is_numeric() {
        // %s は数値文字列になる
        let ts = format_local("%s");
        assert!(
            ts.parse::<i64>().is_ok(),
            "unix timestamp should be numeric, got: {ts}"
        );
    }
}
