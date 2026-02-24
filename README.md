# timefmt

Format the current time using [chrono](https://docs.rs/chrono) format strings.

```
$ timefmt
2026-02-25 14:30:00

$ timefmt --format "%Y/%m/%d"
2026/02/25

$ timefmt --twelve --no-seconds
02:30 PM

$ timefmt --unix
1740492600
```

## Features

- Custom format strings via `--format` (chrono / strftime syntax)
- 12-hour and 24-hour modes with `--twelve` / `--no-seconds`
- UTC output with `--utc`
- Unix timestamp with `--unix`
- Optional debug logging to file with `--log`
- Informative error messages via [color-eyre](https://docs.rs/color-eyre)

## Installation

### From source

```bash
git clone https://github.com/hisuic/timefmt
cd timefmt
make build          # → target/release/timefmt
sudo make install   # PREFIX=/usr/local が既定
```

### Cargo

```bash
cargo install timefmt
```

## Usage

```
timefmt [OPTIONS]

Options:
  -f, --format <FMT>   chrono format string [default: %Y-%m-%d %H:%M:%S]
      --twelve         12 時間表記 (--unix / --twentyfour と同時指定不可)
      --twentyfour     明示的に 24 時間表記
      --no-seconds     秒を省略 (--unix と同時指定不可)
      --utc            UTC で出力 (--unix と同時指定不可)
      --unix           Unix タイムスタンプ (秒)
      --log <FILE>     デバッグログをファイルに書き出す
  -h, --help           ヘルプを表示
  -V, --version        バージョンを表示
```

## Format directives (抜粋)

| 指定子 | 意味 | 例 |
|--------|------|----|
| `%Y`   | 4桁の年 | 2026 |
| `%m`   | 月 (ゼロ埋め) | 02 |
| `%d`   | 日 (ゼロ埋め) | 25 |
| `%H`   | 時 (24h) | 14 |
| `%I`   | 時 (12h) | 02 |
| `%M`   | 分 | 30 |
| `%S`   | 秒 | 00 |
| `%p`   | AM/PM | PM |
| `%s`   | Unix 秒 | 1740492600 |
| `%Z`   | タイムゾーン | JST |

完全なリストは [chrono の書式ドキュメント](https://docs.rs/chrono/latest/chrono/format/strftime/index.html) を参照。

## Development

```bash
cargo test          # 全テスト (ユニット + integration)
cargo test cli      # integration tests のみ
make check          # cargo test のエイリアス
```

## License

MIT — see [LICENSE](LICENSE).
