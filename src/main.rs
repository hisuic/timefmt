mod cli;
mod format;

use clap::Parser;
use color_eyre::eyre::Result;

use cli::Args;

fn main() -> Result<()> {
    // color_eyre のパニックフックをインストール
    // クラッシュ時に読みやすいバックトレースを表示する
    color_eyre::install()?;

    let args = Args::parse();
    let fmt = args.effective_format();

    let output = if args.utc {
        format::format_utc(&fmt)
    } else {
        format::format_local(&fmt)
    };

    println!("{output}");
    Ok(())
}
