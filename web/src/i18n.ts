// ページの文言。アプリが対応している 2 言語 (日本語・英語)。
export const LANGS = ["ja", "en"] as const;
export type Lang = (typeof LANGS)[number];

/** 言語の切り替えに出す名前 (その言語自身での表記) */
export const NATIVE: Record<Lang, string> = { ja: "日本語", en: "English" };

/** ページの場所。日本語が基準で、ほかは /<コード>/ */
export const pathFor = (l: Lang) => (l === "ja" ? "/" : `/${l}/`);

export interface Copy {
  title: string;
  description: string;
  nav: { features: string; light: string; needs: string; download: string; language: string; skip: string; onPage: string };
  hero: { title: string; kind: string; lead: string; primary: string; platform: string; secondary: string; shotAlt: string };
  needs: { title: string; artAlt: string; lead: string; rows: [string, string][] };
  features: { title: string; panels: { id: string; title: string; body: string; alt: string }[] };
  light: { title: string; rows: [string, string][]; note: string; shotAlt: string };
  more: { title: string; rows: [string, string][] };
  close: { title: string; lead: string; button: string; version: string; pending: string; smartscreen: string; shotAlt: string };
  archive: { link: string; title: string; lead: string; latest: string; download: string; changes: string; size: string; back: string; notes: Record<string, string[]> };
  footer: { text: string; mascotAlt: string };
}

const FOOT = "© 2026 mashiro3. All rights reserved.";

export const copy: Record<Lang, Copy> = {
  ja: {
    title: "m3imdl | 動画も音声も、URL を貼るだけで保存",
    description: "YouTube などの動画・音声を、URL を貼るだけで保存。画質も形式も選べる、かわいい Windows 用ダウンローダー。",
    nav: { features: "機能", light: "エンジン", needs: "動作環境", download: "ダウンロード", language: "言語", skip: "本文へ移動", onPage: "ページ内" },
    hero: {
      title: "貼って、|保存。",
      kind: "動画・音声ダウンローダー",
      lead: "URL を貼るだけ。動画も音声も、好きな画質と形式で保存できます。Windows 用のアプリです。",
      primary: "ダウンロード",
      platform: "Windows 10 / 11 (64ビット)",
      secondary: "機能を見る",
      shotAlt: "ダークテーマの m3imdl。ダウンロードのキューと、それぞれの進捗・速度・残り時間。",
    },
    needs: {
      title: "動作環境",
      artAlt: "m3imdl のキャラクター",
      lead: "入れるのに、特別なものは要りません。",
      rows: [
        ["対応 OS", "Windows 10 / 11 (64ビット)"],
        ["インストーラー", "約 53 MB"],
        ["保存できる形式", "動画: MP4 / WebM / MKV、音声: MP3 / M4A / Opus / FLAC / WAV"],
        ["初回の準備", "初回の起動で、yt-dlp・ffmpeg・Deno を自動で取得します (約 300 MB、インターネット接続が必要)"],
        ["表示言語", "日本語、English、简体中文、繁體中文、한국어、Deutsch、Français、Italiano、Español"],
        ["アンインストール", "設定と履歴を残すか消すか、選べます"],
      ],
    },
    features: {
      title: "ひとつずつ、見てみる。",
      panels: [
        { id: "analyze", title: "貼って、選ぶ", body: "URL を貼ると、タイトルとサムネイルを表示。その動画で選べる画質だけが出るので、迷いません。動画も音声も、形式を選んで保存できます。", alt: "解析した動画と、画質を選ぶドロップダウン" },
        { id: "queue", title: "まとめて、キューへ", body: "複数の URL も、プレイリストも。同時に進める数を決めて、一時停止・再開・キャンセルができます。進捗、速度、残り時間もひと目で。", alt: "進行中のダウンロードを並べたキュー" },
        { id: "history", title: "履歴から、もう一度", body: "保存したものを一覧で。検索したり、ファイルの場所を開いたり、同じものをもう一度ダウンロードできます。", alt: "ダウンロードの履歴の一覧" },
        { id: "settings", title: "細かいところまで", body: "保存先、ファイル名、サムネイルやタグの埋め込み、字幕、Cookie、プロキシ、速度制限。ダークとライトも選べます。", alt: "設定の画面" },
      ],
    },
    light: {
      title: "エンジンは、いつも最新に。",
      rows: [
        ["yt-dlp", "動画の取得を担当。設定から更新できます"],
        ["ffmpeg", "結合・変換を担当。設定から更新できます"],
        ["Deno", "YouTube の仕様変更に追従するために使います"],
        ["自動確認", "起動時に、1日1回、更新を確認します"],
      ],
      note: "対応サイトの仕様変更で、ダウンロードできなくなることがあります。そのときは、設定の「エンジン」から更新してください。",
      shotAlt: "設定のエンジンの画面。yt-dlp・ffmpeg・Deno のバージョンと、更新のボタン。",
    },
    more: {
      title: "ほかにも",
      rows: [
        ["音声", "MP3 (128 / 192 / 320 kbps)・M4A・Opus・FLAC・WAV。サムネイルとタグも埋め込めます。"],
        ["字幕", "言語を指定して、動画に埋め込めます。"],
        ["Cookie", "ブラウザの Cookie を使って、年齢制限やメンバー限定の動画にも対応できます。"],
        ["プレイリスト", "一覧から、ほしいものだけを選んで追加できます。"],
        ["速度制限・プロキシ", "回線に合わせて、速度の上限とプロキシを設定できます。"],
        ["自動で再試行", "一時的なエラー (403 など) は、自動でもう一度試します。"],
      ],
    },
    close: {
      title: "ダウンロード",
      lead: "Windows 10 / 11 用。",
      button: "Windows 版をダウンロード",
      version: "バージョン",
      pending: "配布ページは準備中です。",
      smartscreen: "署名をしていないため、初回の起動で Windows の SmartScreen が警告を出すことがあります。著作権で保護されたコンテンツは、法令と各サービスの利用規約に従ってご利用ください。",
      shotAlt: "履歴の画面。保存した動画と音声の一覧。",
    },
    archive: {
      link: "過去のバージョン",
      title: "アーカイブ",
      lead: "m3imdl のこれまでの版です。",
      latest: "最新",
      download: "ダウンロード",
      changes: "変更点",
      size: "サイズ",
      back: "← トップへ戻る",
      notes: { "0.1.0": ["最初のバージョンです。"] },
    },
    footer: { text: FOOT, mascotAlt: "m3imdl のキャラクター" },
  },

  en: {
    title: "m3imdl | save videos and audio by pasting a URL",
    description: "Save videos and audio from YouTube and more by pasting a URL. A cute downloader for Windows with your choice of quality and format.",
    nav: { features: "features", light: "engine", needs: "requirements", download: "download", language: "language", skip: "skip to content", onPage: "on this page" },
    hero: {
      title: "paste,|and save.",
      kind: "video and audio downloader",
      lead: "Just paste a URL. Save videos and audio in the quality and format you like. An app for Windows.",
      primary: "download",
      platform: "Windows 10 / 11 (64-bit)",
      secondary: "see the features",
      shotAlt: "m3imdl in the dark theme: a download queue with progress, speed and time left for each item.",
    },
    needs: {
      title: "requirements",
      artAlt: "The m3imdl character",
      lead: "Nothing special to install it.",
      rows: [
        ["system", "Windows 10 / 11 (64-bit)"],
        ["installer", "About 53 MB"],
        ["formats", "Video: MP4 / WebM / MKV, audio: MP3 / M4A / Opus / FLAC / WAV"],
        ["first run", "On first launch it fetches yt-dlp, ffmpeg and Deno (about 300 MB, internet required)"],
        ["languages", "Japanese, English, Simplified and Traditional Chinese, Korean, German, French, Italian and Spanish"],
        ["uninstall", "You choose whether to keep your settings and history"],
      ],
    },
    features: {
      title: "take a closer look.",
      panels: [
        { id: "analyze", title: "paste and choose", body: "Paste a URL to see the title and thumbnail. Only the qualities that video really offers are listed, so there is nothing to guess. Save video or audio in the format you want.", alt: "An analyzed video and the quality dropdown" },
        { id: "queue", title: "queue them up", body: "Several URLs, or a whole playlist. Choose how many run at once, and pause, resume or cancel. Progress, speed and time left at a glance.", alt: "A queue of downloads in progress" },
        { id: "history", title: "again from history", body: "Everything you saved, in one list. Search it, open the file's folder, or download the same thing again.", alt: "The download history list" },
        { id: "settings", title: "down to the details", body: "Save folders, file names, embedded thumbnails and tags, subtitles, cookies, proxy and speed limit. Dark and light themes too.", alt: "The settings screen" },
      ],
    },
    light: {
      title: "the engine, always up to date.",
      rows: [
        ["yt-dlp", "Fetches the videos. Update it from the settings"],
        ["ffmpeg", "Merges and converts. Update it from the settings"],
        ["Deno", "Keeps up with changes on YouTube"],
        ["auto check", "Checks for updates once a day at launch"],
      ],
      note: "A site can change and stop downloads from working. When that happens, update the engine in Settings.",
      shotAlt: "The engine settings: versions of yt-dlp, ffmpeg and Deno, and the update buttons.",
    },
    more: {
      title: "and more",
      rows: [
        ["audio", "MP3 (128 / 192 / 320 kbps), M4A, Opus, FLAC and WAV. Thumbnails and tags can be embedded."],
        ["subtitles", "Pick the languages and embed them in the video."],
        ["cookies", "Use your browser's cookies for age-restricted or members-only videos."],
        ["playlists", "Pick only the items you want from the list."],
        ["speed limit and proxy", "Set a speed limit and a proxy to suit your connection."],
        ["automatic retry", "Temporary errors such as 403 are retried automatically."],
      ],
    },
    close: {
      title: "download",
      lead: "For Windows 10 / 11.",
      button: "Download for Windows",
      version: "version",
      pending: "The download page is coming soon.",
      smartscreen: "The installer is not signed, so Windows SmartScreen may show a warning the first time you run it. Please use copyrighted content in accordance with the law and each service's terms.",
      shotAlt: "The history screen: a list of saved videos and audio.",
    },
    archive: {
      link: "previous versions",
      title: "archive",
      lead: "Every version of m3imdl released so far.",
      latest: "latest",
      download: "download",
      changes: "changes",
      size: "size",
      back: "← back to the top",
      notes: { "0.1.0": ["The first version."] },
    },
    footer: { text: FOOT, mascotAlt: "The m3imdl character" },
  },
};

/** アーカイブページの場所 */
export const archivePathFor = (l: Lang) => pathFor(l) + "archive/";

/** HTML の lang 属性・hreflang */
export const htmlLang = (l: Lang) => l;
