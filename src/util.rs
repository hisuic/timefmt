use std::io;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;

/// デバッグログをファイルに非同期で書き出すロガーを初期化する。
///
/// # 戻り値と WorkerGuard の寿命
///
/// `WorkerGuard` を保持している間はバックグラウンドスレッドが生きている。
/// `main()` の先頭で受け取り、`_guard` という名前で束縛すること。
/// (`_` だけだと即 drop されてログが失われる — アンダースコア1文字はNG)
///
/// ```text
/// let _guard = util::init_logging("timefmt.log")?;
/// //  ↑ drop は main() 末尾 → 確実に flush される
/// ```
///
/// # ログレベルの制御
///
/// `RUST_LOG` 環境変数でレベルを上書きできる (stardial と同じ方式)。
/// デフォルトは `timefmt=debug` — 本クレートの debug 以上を全記録。
///
/// ```bash
/// RUST_LOG=trace timefmt --log /tmp/timefmt.log
/// ```
pub fn init_logging(log_file: &str) -> io::Result<WorkerGuard> {
    // ファイルを作成 (既存なら上書き)
    let file = std::fs::File::create(log_file)?;

    // non_blocking() はバックグラウンドスレッドで I/O を行う。
    // main スレッドが tracing::debug! を呼んでも I/O 待ちしない。
    let (non_blocking, guard) = tracing_appender::non_blocking(file);

    tracing_subscriber::fmt()
        // RUST_LOG が設定されていればそれを使い、なければ "timefmt=debug" をデフォルトにする
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("timefmt=debug")),
        )
        .with_writer(non_blocking)
        .with_ansi(false) // ファイルには ANSI エスケープシーケンスを出力しない
        .init();

    Ok(guard)
}
