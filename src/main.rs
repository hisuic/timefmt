mod cli;
mod format;
mod util;

use clap::Parser;
use color_eyre::eyre::Result;

use cli::Args;

fn main() -> Result<()> {
    // color_eyre のパニックフックをインストール。
    // クラッシュ時にスタックトレースを人間が読みやすい形式で表示する。
    color_eyre::install()?;

    let args = Args::parse();

    // --log が指定されていればファイルロガーを起動する。
    // `_guard` に束縛することで main() の末尾まで WorkerGuard を生かし続ける。
    // `_` だけにすると即 drop されてログが失われるため注意。
    let _guard = args
        .log
        .as_deref()
        .map(util::init_logging)
        .transpose()?; // io::Error → color_eyre::Report に変換

    // ロガーが起動済みなのでここから tracing マクロが使える
    tracing::debug!(?args, "parsed args");

    let fmt = args.effective_format();
    tracing::debug!(fmt, "resolved format");

    let output = if args.utc {
        format::format_utc(&fmt)
    } else {
        format::format_local(&fmt)
    };

    println!("{output}");
    Ok(())
}
