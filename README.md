<p align="center">
  <img src="dev/assets/chibi_n.png" alt="m3imdl" width="220">
</p>

<h1 align="center">m3imdl</h1>

<p align="center">
  貼って、保存。かわいい動画・音声ダウンローダー (Windows)<br>
  <b>Rust · GPUI · yt-dlp</b>
</p>

---

YouTube などの URL を貼るだけで、動画も音声も、好きな画質と形式で保存できるデスクトップアプリです。
ダウンロードは [yt-dlp](https://github.com/yt-dlp/yt-dlp) と [ffmpeg](https://ffmpeg.org/) が担当し、画面は Rust 製の GUI フレームワーク [GPUI](https://www.gpui.rs/) で作っています。

<p align="center">
  <img src="docs/screenshot-queue.png" alt="ダウンロードのキュー" width="760">
</p>

## 特徴

- **貼るだけ**: URL を貼ると、タイトルとサムネイルを表示。複数の URL は、空白や改行で区切って一括で追加できます。
- **画質・形式を選べる**: 動画は MP4 / WebM / MKV、音声は MP3 / M4A / Opus / FLAC / WAV。解析した動画で選べる画質だけがドロップダウンに出ます。
- **キュー**: 同時ダウンロード数を指定でき、一時停止・再開・キャンセル・再試行ができます。進捗、速度、残り時間を表示します。
- **プレイリスト**: 一覧から、ほしいものだけを選んで追加できます。
- **履歴**: 検索、ファイルの場所を開く、もう一度ダウンロード。
- **細かい設定**: 保存先、ファイル名テンプレート、サムネイル・タグ・字幕の埋め込み、Cookie (ブラウザから取得 / cookies.txt)、プロキシ、速度制限。
- **エンジンの更新**: yt-dlp / ffmpeg / Deno を、設定からワンクリックで更新 (SHA256 を検証)。起動時に 1 日 1 回、自動で確認します。
- **403 などの一時的なエラー**は、自動で再試行します。
- ダークとライトのテーマ。表示言語は 9 つ (日本語・English・简体中文・繁體中文・한국어・Deutsch・Français・Italiano・Español)。設定で切り替えられます。

<p align="center">
  <img src="docs/screenshot-analyze.png" alt="解析と画質の選択" width="380">
  <img src="docs/screenshot-settings.png" alt="設定" width="380">
</p>

## インストール

1. [Releases](../../releases) から `m3imdl-setup-<版>.exe` をダウンロードして実行します (Windows 10 / 11, 64 ビット)。
2. 初回の起動で、`yt-dlp` / `ffmpeg` / `Deno` を自動で取得します (約 300 MB、インターネット接続が必要)。これらは `%LOCALAPPDATA%\m3imdl\engine` に保存されます。

> 署名をしていないため、初回の実行で Windows の SmartScreen が警告を出すことがあります。

### Deno について

最近の YouTube は、JavaScript ランタイムがないと、形式が欠けたり HTTP 403 になったりします。そのため、yt-dlp に Deno を渡して使っています (`--js-runtimes deno:<path>`)。

## 開発

必要なもの: Rust (nightly。`dev/rust-toolchain.toml` で固定)、Windows。

```sh
cd dev
cargo run                 # アプリを起動 (エンジンは初回起動時に取得します)
cargo build --release
```

インストーラーを作る (`setup/out/` に出力):

```sh
pwsh setup/build.ps1
```

紹介ページ (`web/`、Astro + bun):

```sh
cd web
bun install
bun run dev
```

## 構成

| フォルダ | 中身 |
| --- | --- |
| `dev/` | アプリ本体 (Cargo ワークスペース) |
| `dev/crates/core` | 設定、履歴、翻訳、配色、パス |
| `dev/crates/engine` | yt-dlp / ffmpeg の起動、進捗の読み取り、エンジンの更新 |
| `dev/crates/app` | GPUI の画面 |
| `dev/assets/` | アイコン、立ち絵、フォント |
| `setup/` | 自作のインストーラー (Rust + macroquad) |
| `web/` | 紹介ページ (Astro) |
| `SPEC.md` | 仕様書 |

設定は `%APPDATA%\m3imdl\config.toml`、履歴・ログ・エンジンは `%LOCALAPPDATA%\m3imdl\` に保存されます。

## 注意

著作権で保護されたコンテンツは、私的使用の範囲など、法令と各サービスの利用規約で認められる場合に限って使ってください。違法なダウンロードや規約違反について、作者は責任を負いません。
対応サイトの仕様変更で、ダウンロードできなくなることがあります。そのときは、設定の「エンジン」から更新してください。

## クレジット

- [yt-dlp](https://github.com/yt-dlp/yt-dlp) (Unlicense)
- [FFmpeg](https://ffmpeg.org/) (GPL。BtbN のビルドを取得して使用)
- [Deno](https://deno.com/) (MIT)
- [GPUI](https://www.gpui.rs/) / gpui-kit / gpui-component
- [LINE Seed JP / KR / TW](https://seed.line.me/)、[Noto Sans SC](https://fonts.google.com/noto/specimen/Noto+Sans+SC) (SIL Open Font License 1.1)

