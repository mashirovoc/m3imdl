// ページの文言。アプリが対応している 9 言語 (日本語・英語・簡体字中国語・繁体字中国語・韓国語・ドイツ語・フランス語・イタリア語・スペイン語)。
export const LANGS = ["ja", "en", "zh", "tw", "ko", "de", "fr", "it", "es"] as const;
export type Lang = (typeof LANGS)[number];

/** 言語の切り替えに出す名前 (その言語自身での表記) */
export const NATIVE: Record<Lang, string> = { ja: "日本語", en: "English", zh: "简体中文", tw: "繁體中文", ko: "한국어", de: "Deutsch", fr: "Français", it: "Italiano", es: "Español" };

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

  zh: {
    title: "m3imdl | 粘贴网址，即可保存视频和音频",
    description: "粘贴网址，就能保存 YouTube 等网站的视频和音频。画质和格式任你选，可爱的 Windows 下载工具。",
    nav: { features: "功能", light: "引擎", needs: "运行环境", download: "下载", language: "语言", skip: "跳到正文", onPage: "本页内容" },
    hero: {
      title: "粘贴，|即保存。",
      kind: "视频和音频下载工具",
      lead: "只要粘贴网址。视频和音频都能按喜欢的画质和格式保存。适用于 Windows 的应用。",
      primary: "下载",
      platform: "Windows 10 / 11（64 位）",
      secondary: "查看功能",
      shotAlt: "深色主题的 m3imdl：下载队列，以及每一项的进度、速度和剩余时间。",
    },
    needs: {
      title: "运行环境",
      artAlt: "m3imdl 的角色",
      lead: "安装不需要任何特别的东西。",
      rows: [
        ["支持的系统", "Windows 10 / 11（64 位）"],
        ["安装程序", "约 53 MB"],
        ["可保存的格式", "视频：MP4 / WebM / MKV，音频：MP3 / M4A / Opus / FLAC / WAV"],
        ["首次准备", "首次启动时自动获取 yt-dlp、ffmpeg 和 Deno（约 300 MB，需要联网）"],
        ["显示语言", "日语、英语、简体中文、繁体中文、韩语、德语、法语、意大利语、西班牙语"],
        ["卸载", "可选择保留或删除设置和历史记录"],
      ],
    },
    features: {
      title: "逐一看看。",
      panels: [
        { id: "analyze", title: "粘贴，然后选择", body: "粘贴网址后，会显示标题和缩略图。只列出该视频实际提供的画质，不用猜。视频和音频都可以选择格式保存。", alt: "已解析的视频和选择画质的下拉菜单" },
        { id: "queue", title: "统一放进队列", body: "多个网址或整个播放列表都可以。可设置同时下载数，并能暂停、继续、取消。进度、速度和剩余时间一目了然。", alt: "正在进行的下载队列" },
        { id: "history", title: "从历史记录再下载", body: "保存过的内容一览无余。可以搜索、打开文件所在位置，也能再次下载同一个内容。", alt: "下载历史记录列表" },
        { id: "settings", title: "细节也能设置", body: "保存位置、文件名、嵌入缩略图和标签、字幕、Cookie、代理和速度限制。还有深色和浅色主题。", alt: "设置界面" },
      ],
    },
    light: {
      title: "引擎始终保持最新。",
      rows: [
        ["yt-dlp", "负责获取视频。可在设置中更新"],
        ["ffmpeg", "负责合并和转换。可在设置中更新"],
        ["Deno", "用于跟上 YouTube 的变化"],
        ["自动检查", "启动时每天检查一次更新"],
      ],
      note: "网站的改版可能导致无法下载。遇到这种情况，请在设置的“引擎”中更新。",
      shotAlt: "设置中的引擎页面：yt-dlp、ffmpeg、Deno 的版本和更新按钮。",
    },
    more: {
      title: "还有更多",
      rows: [
        ["音频", "MP3（128 / 192 / 320 kbps）、M4A、Opus、FLAC、WAV。还能嵌入缩略图和标签。"],
        ["字幕", "指定语言后，可嵌入到视频中。"],
        ["Cookie", "使用浏览器的 Cookie，也能下载有年龄限制或会员专享的视频。"],
        ["播放列表", "从列表中只选择想要的项目添加。"],
        ["速度限制和代理", "可根据网络环境设置速度上限和代理。"],
        ["自动重试", "403 等临时性错误会自动重试。"],
      ],
    },
    close: {
      title: "下载",
      lead: "适用于 Windows 10 / 11。",
      button: "下载 Windows 版",
      version: "版本",
      pending: "下载页面正在准备中。",
      smartscreen: "由于没有签名，首次运行时 Windows SmartScreen 可能会显示警告。受版权保护的内容，请遵守法律和各服务的使用条款。",
      shotAlt: "历史记录界面：已保存的视频和音频列表。",
    },
    archive: { link: "历史版本", title: "存档", lead: "m3imdl 迄今为止的所有版本。", latest: "最新", download: "下载", changes: "更新内容", size: "大小", back: "← 返回首页", notes: { "0.1.0": ["第一个版本。"] } },
    footer: { text: FOOT, mascotAlt: "m3imdl 的角色" },
  },

  tw: {
    title: "m3imdl | 貼上網址，就能儲存影片和音訊",
    description: "貼上網址，就能儲存 YouTube 等網站的影片和音訊。畫質和格式任你選，可愛的 Windows 下載工具。",
    nav: { features: "功能", light: "引擎", needs: "執行環境", download: "下載", language: "語言", skip: "跳到內文", onPage: "本頁內容" },
    hero: {
      title: "貼上，|即儲存。",
      kind: "影片和音訊下載工具",
      lead: "只要貼上網址。影片和音訊都能依喜歡的畫質和格式儲存。適用於 Windows 的應用程式。",
      primary: "下載",
      platform: "Windows 10 / 11（64 位元）",
      secondary: "查看功能",
      shotAlt: "深色主題的 m3imdl：下載佇列，以及每一項的進度、速度和剩餘時間。",
    },
    needs: {
      title: "執行環境",
      artAlt: "m3imdl 的角色",
      lead: "安裝不需要任何特別的東西。",
      rows: [
        ["支援的系統", "Windows 10 / 11（64 位元）"],
        ["安裝程式", "約 53 MB"],
        ["可儲存的格式", "影片：MP4 / WebM / MKV，音訊：MP3 / M4A / Opus / FLAC / WAV"],
        ["首次準備", "首次啟動時自動取得 yt-dlp、ffmpeg 和 Deno（約 300 MB，需要連線網路）"],
        ["顯示語言", "日文、英文、簡體中文、繁體中文、韓文、德文、法文、義大利文、西班牙文"],
        ["解除安裝", "可選擇保留或刪除設定和歷史記錄"],
      ],
    },
    features: {
      title: "逐一看看。",
      panels: [
        { id: "analyze", title: "貼上，然後選擇", body: "貼上網址後，會顯示標題和縮圖。只列出該影片實際提供的畫質，不用猜。影片和音訊都可以選擇格式儲存。", alt: "已解析的影片和選擇畫質的下拉選單" },
        { id: "queue", title: "統一放進佇列", body: "多個網址或整個播放清單都可以。可設定同時下載數，並能暫停、繼續、取消。進度、速度和剩餘時間一目了然。", alt: "進行中的下載佇列" },
        { id: "history", title: "從歷史記錄再下載", body: "儲存過的內容一覽無遺。可以搜尋、開啟檔案所在位置，也能再次下載同一個內容。", alt: "下載歷史記錄清單" },
        { id: "settings", title: "細節也能設定", body: "儲存位置、檔名、嵌入縮圖和標籤、字幕、Cookie、代理伺服器和速度限制。還有深色和淺色主題。", alt: "設定畫面" },
      ],
    },
    light: {
      title: "引擎始終保持最新。",
      rows: [
        ["yt-dlp", "負責取得影片。可在設定中更新"],
        ["ffmpeg", "負責合併和轉換。可在設定中更新"],
        ["Deno", "用於跟上 YouTube 的變化"],
        ["自動檢查", "啟動時每天檢查一次更新"],
      ],
      note: "網站改版可能導致無法下載。遇到這種情況，請在設定的「引擎」中更新。",
      shotAlt: "設定中的引擎頁面：yt-dlp、ffmpeg、Deno 的版本和更新按鈕。",
    },
    more: {
      title: "還有更多",
      rows: [
        ["音訊", "MP3（128 / 192 / 320 kbps）、M4A、Opus、FLAC、WAV。還能嵌入縮圖和標籤。"],
        ["字幕", "指定語言後，可嵌入到影片中。"],
        ["Cookie", "使用瀏覽器的 Cookie，也能下載有年齡限制或會員專屬的影片。"],
        ["播放清單", "從清單中只選擇想要的項目加入。"],
        ["速度限制和代理伺服器", "可依網路環境設定速度上限和代理伺服器。"],
        ["自動重試", "403 等暫時性錯誤會自動重試。"],
      ],
    },
    close: {
      title: "下載",
      lead: "適用於 Windows 10 / 11。",
      button: "下載 Windows 版",
      version: "版本",
      pending: "下載頁面準備中。",
      smartscreen: "由於沒有簽章，首次執行時 Windows SmartScreen 可能會顯示警告。受著作權保護的內容，請遵守法律和各服務的使用條款。",
      shotAlt: "歷史記錄畫面：已儲存的影片和音訊清單。",
    },
    archive: { link: "歷史版本", title: "封存", lead: "m3imdl 迄今為止的所有版本。", latest: "最新", download: "下載", changes: "更新內容", size: "大小", back: "← 回到首頁", notes: { "0.1.0": ["第一個版本。"] } },
    footer: { text: FOOT, mascotAlt: "m3imdl 的角色" },
  },

  ko: {
    title: "m3imdl | URL만 붙여넣으면 동영상도 음성도 저장",
    description: "URL을 붙여넣기만 하면 YouTube 등의 동영상과 음성을 저장합니다. 화질도 형식도 고를 수 있는 귀여운 Windows용 다운로더.",
    nav: { features: "기능", light: "엔진", needs: "사용 환경", download: "다운로드", language: "언어", skip: "본문으로 이동", onPage: "이 페이지" },
    hero: {
      title: "붙여넣고,|저장하세요.",
      kind: "동영상·음성 다운로더",
      lead: "URL을 붙여넣기만 하세요. 동영상도 음성도 원하는 화질과 형식으로 저장할 수 있습니다. Windows용 앱입니다.",
      primary: "다운로드",
      platform: "Windows 10 / 11 (64비트)",
      secondary: "기능 보기",
      shotAlt: "다크 테마의 m3imdl. 다운로드 대기열과 각 항목의 진행률·속도·남은 시간.",
    },
    needs: {
      title: "사용 환경",
      artAlt: "m3imdl의 캐릭터",
      lead: "설치에 특별한 것은 필요 없습니다.",
      rows: [
        ["지원 OS", "Windows 10 / 11 (64비트)"],
        ["설치 프로그램", "약 53 MB"],
        ["저장 가능한 형식", "동영상: MP4 / WebM / MKV, 음성: MP3 / M4A / Opus / FLAC / WAV"],
        ["첫 실행 준비", "처음 실행할 때 yt-dlp, ffmpeg, Deno를 자동으로 가져옵니다 (약 300 MB, 인터넷 연결 필요)"],
        ["표시 언어", "일본어, 영어, 중국어(간체·번체), 한국어, 독일어, 프랑스어, 이탈리아어, 스페인어"],
        ["제거", "설정과 기록을 남길지 지울지 선택할 수 있습니다"],
      ],
    },
    features: {
      title: "하나씩 살펴보기.",
      panels: [
        { id: "analyze", title: "붙여넣고, 고르기", body: "URL을 붙여넣으면 제목과 썸네일이 표시됩니다. 그 동영상에서 실제로 고를 수 있는 화질만 나오므로 헷갈리지 않습니다. 동영상도 음성도 형식을 골라 저장할 수 있습니다.", alt: "분석한 동영상과 화질을 고르는 드롭다운" },
        { id: "queue", title: "한꺼번에 대기열로", body: "여러 URL도, 재생목록도 가능합니다. 동시에 진행할 개수를 정하고 일시 정지·재개·취소할 수 있습니다. 진행률, 속도, 남은 시간도 한눈에.", alt: "진행 중인 다운로드를 나열한 대기열" },
        { id: "history", title: "기록에서 다시", body: "저장한 항목을 목록으로 볼 수 있습니다. 검색하거나, 파일 위치를 열거나, 같은 항목을 다시 다운로드할 수 있습니다.", alt: "다운로드 기록 목록" },
        { id: "settings", title: "세부 사항까지", body: "저장 위치, 파일 이름, 썸네일·태그 포함, 자막, 쿠키, 프록시, 속도 제한. 다크·라이트 테마도 고를 수 있습니다.", alt: "설정 화면" },
      ],
    },
    light: {
      title: "엔진은 항상 최신으로.",
      rows: [
        ["yt-dlp", "동영상을 가져옵니다. 설정에서 업데이트할 수 있습니다"],
        ["ffmpeg", "합치기와 변환을 담당합니다. 설정에서 업데이트할 수 있습니다"],
        ["Deno", "YouTube의 변경에 대응하기 위해 사용합니다"],
        ["자동 확인", "시작할 때 하루에 한 번 업데이트를 확인합니다"],
      ],
      note: "사이트의 사양 변경으로 다운로드가 안 될 수 있습니다. 그럴 때는 설정의 '엔진'에서 업데이트하세요.",
      shotAlt: "설정의 엔진 화면. yt-dlp·ffmpeg·Deno의 버전과 업데이트 버튼.",
    },
    more: {
      title: "그 밖에도",
      rows: [
        ["음성", "MP3(128 / 192 / 320 kbps), M4A, Opus, FLAC, WAV. 썸네일과 태그도 포함할 수 있습니다."],
        ["자막", "언어를 지정해 동영상에 포함할 수 있습니다."],
        ["쿠키", "브라우저의 쿠키를 사용해 연령 제한이나 멤버 전용 동영상도 받을 수 있습니다."],
        ["재생목록", "목록에서 원하는 것만 골라 추가할 수 있습니다."],
        ["속도 제한·프록시", "회선에 맞춰 속도 상한과 프록시를 설정할 수 있습니다."],
        ["자동 재시도", "403 같은 일시적인 오류는 자동으로 다시 시도합니다."],
      ],
    },
    close: {
      title: "다운로드",
      lead: "Windows 10 / 11용.",
      button: "Windows 버전 다운로드",
      version: "버전",
      pending: "배포 페이지를 준비 중입니다.",
      smartscreen: "서명하지 않았기 때문에 처음 실행할 때 Windows SmartScreen이 경고를 표시할 수 있습니다. 저작권으로 보호되는 콘텐츠는 법령과 각 서비스의 이용 약관을 지켜 이용하세요.",
      shotAlt: "기록 화면. 저장한 동영상과 음성 목록.",
    },
    archive: { link: "이전 버전", title: "아카이브", lead: "m3imdl의 지금까지의 버전입니다.", latest: "최신", download: "다운로드", changes: "변경 사항", size: "크기", back: "← 처음으로", notes: { "0.1.0": ["첫 번째 버전입니다."] } },
    footer: { text: FOOT, mascotAlt: "m3imdl의 캐릭터" },
  },

  de: {
    title: "m3imdl | Videos und Audio speichern – einfach URL einfügen",
    description: "URL einfügen und Videos und Audio von YouTube und mehr speichern. Ein niedlicher Downloader für Windows mit Wahl von Qualität und Format.",
    nav: { features: "Funktionen", light: "Engine", needs: "Voraussetzungen", download: "Download", language: "Sprache", skip: "Zum Inhalt springen", onPage: "Auf dieser Seite" },
    hero: {
      title: "Einfügen,|speichern.",
      kind: "Video- und Audio-Downloader",
      lead: "Einfach eine URL einfügen. Videos und Audio speichern Sie in der Qualität und dem Format Ihrer Wahl. Eine App für Windows.",
      primary: "Download",
      platform: "Windows 10 / 11 (64 Bit)",
      secondary: "Funktionen ansehen",
      shotAlt: "m3imdl im dunklen Design: eine Download-Warteschlange mit Fortschritt, Geschwindigkeit und Restzeit je Eintrag.",
    },
    needs: {
      title: "Voraussetzungen",
      artAlt: "Die Figur von m3imdl",
      lead: "Für die Installation brauchen Sie nichts Besonderes.",
      rows: [
        ["System", "Windows 10 / 11 (64 Bit)"],
        ["Installer", "Etwa 53 MB"],
        ["Formate", "Video: MP4 / WebM / MKV, Audio: MP3 / M4A / Opus / FLAC / WAV"],
        ["Erster Start", "Beim ersten Start werden yt-dlp, ffmpeg und Deno automatisch geholt (etwa 300 MB, Internetverbindung nötig)"],
        ["Sprachen", "Japanisch, Englisch, Chinesisch (vereinfacht und traditionell), Koreanisch, Deutsch, Französisch, Italienisch, Spanisch"],
        ["Deinstallation", "Sie wählen, ob Einstellungen und Verlauf erhalten bleiben"],
      ],
    },
    features: {
      title: "Alles der Reihe nach.",
      panels: [
        { id: "analyze", title: "Einfügen und auswählen", body: "Nach dem Einfügen einer URL erscheinen Titel und Vorschaubild. Es werden nur die Qualitäten angezeigt, die das Video wirklich bietet – kein Raten. Video oder Audio im gewünschten Format speichern.", alt: "Ein analysiertes Video und das Auswahlmenü für die Qualität" },
        { id: "queue", title: "Alles in die Warteschlange", body: "Mehrere URLs oder eine ganze Wiedergabeliste. Legen Sie fest, wie viele Downloads gleichzeitig laufen, und pausieren, setzen fort oder brechen ab. Fortschritt, Geschwindigkeit und Restzeit auf einen Blick.", alt: "Eine Warteschlange laufender Downloads" },
        { id: "history", title: "Aus dem Verlauf erneut laden", body: "Alles Gespeicherte in einer Liste. Durchsuchen, den Ordner der Datei öffnen oder dasselbe noch einmal herunterladen.", alt: "Die Liste des Download-Verlaufs" },
        { id: "settings", title: "Bis ins Detail", body: "Speicherorte, Dateinamen, eingebettete Vorschaubilder und Tags, Untertitel, Cookies, Proxy und Geschwindigkeitslimit. Dazu ein dunkles und ein helles Design.", alt: "Die Einstellungen" },
      ],
    },
    light: {
      title: "Die Engine, immer aktuell.",
      rows: [
        ["yt-dlp", "Holt die Videos. In den Einstellungen aktualisierbar"],
        ["ffmpeg", "Fügt zusammen und konvertiert. In den Einstellungen aktualisierbar"],
        ["Deno", "Hält mit Änderungen bei YouTube Schritt"],
        ["Automatische Prüfung", "Prüft beim Start einmal täglich auf Updates"],
      ],
      note: "Wenn sich eine Website ändert, können Downloads ausfallen. Aktualisieren Sie dann die Engine in den Einstellungen.",
      shotAlt: "Die Engine-Einstellungen: Versionen von yt-dlp, ffmpeg und Deno sowie die Update-Schaltflächen.",
    },
    more: {
      title: "und mehr",
      rows: [
        ["Audio", "MP3 (128 / 192 / 320 kbps), M4A, Opus, FLAC und WAV. Vorschaubilder und Tags lassen sich einbetten."],
        ["Untertitel", "Sprachen wählen und im Video einbetten."],
        ["Cookies", "Mit den Cookies Ihres Browsers auch altersbeschränkte oder Mitglieder-Videos laden."],
        ["Wiedergabelisten", "Nur die gewünschten Einträge aus der Liste hinzufügen."],
        ["Geschwindigkeitslimit und Proxy", "Limit und Proxy passend zur Verbindung einstellen."],
        ["Automatische Wiederholung", "Vorübergehende Fehler wie 403 werden automatisch erneut versucht."],
      ],
    },
    close: {
      title: "Download",
      lead: "Für Windows 10 / 11.",
      button: "Für Windows herunterladen",
      version: "Version",
      pending: "Die Download-Seite wird vorbereitet.",
      smartscreen: "Der Installer ist nicht signiert, daher kann Windows SmartScreen beim ersten Start warnen. Bitte nutzen Sie urheberrechtlich geschützte Inhalte nur gemäß Gesetz und Nutzungsbedingungen.",
      shotAlt: "Der Verlauf: eine Liste gespeicherter Videos und Audiodateien.",
    },
    archive: { link: "Frühere Versionen", title: "Archiv", lead: "Alle bisher veröffentlichten Versionen von m3imdl.", latest: "Aktuell", download: "Download", changes: "Änderungen", size: "Größe", back: "← Zurück zum Anfang", notes: { "0.1.0": ["Die erste Version."] } },
    footer: { text: FOOT, mascotAlt: "Die Figur von m3imdl" },
  },

  fr: {
    title: "m3imdl | Enregistrez vidéos et audio en collant une URL",
    description: "Collez une URL et enregistrez des vidéos et de l'audio depuis YouTube et d'autres sites. Un adorable téléchargeur pour Windows, avec le choix de la qualité et du format.",
    nav: { features: "fonctionnalités", light: "moteur", needs: "configuration", download: "télécharger", language: "langue", skip: "aller au contenu", onPage: "sur cette page" },
    hero: {
      title: "Collez,|enregistrez.",
      kind: "téléchargeur de vidéos et d'audio",
      lead: "Collez simplement une URL. Enregistrez vidéos et audio dans la qualité et le format de votre choix. Une application pour Windows.",
      primary: "Télécharger",
      platform: "Windows 10 / 11 (64 bits)",
      secondary: "Voir les fonctionnalités",
      shotAlt: "m3imdl en thème sombre : une file de téléchargements avec progression, débit et temps restant pour chacun.",
    },
    needs: {
      title: "Configuration requise",
      artAlt: "Le personnage de m3imdl",
      lead: "Rien de particulier n'est nécessaire pour l'installer.",
      rows: [
        ["Système", "Windows 10 / 11 (64 bits)"],
        ["Installateur", "Environ 53 Mo"],
        ["Formats", "Vidéo : MP4 / WebM / MKV, audio : MP3 / M4A / Opus / FLAC / WAV"],
        ["Premier lancement", "Au premier lancement, yt-dlp, ffmpeg et Deno sont récupérés automatiquement (environ 300 Mo, connexion Internet requise)"],
        ["Langues", "Japonais, anglais, chinois (simplifié et traditionnel), coréen, allemand, français, italien, espagnol"],
        ["Désinstallation", "Vous choisissez de conserver ou non vos paramètres et votre historique"],
      ],
    },
    features: {
      title: "Voyons cela de plus près.",
      panels: [
        { id: "analyze", title: "Collez et choisissez", body: "Collez une URL pour afficher le titre et la miniature. Seules les qualités réellement proposées par la vidéo sont listées : rien à deviner. Enregistrez la vidéo ou l'audio dans le format voulu.", alt: "Une vidéo analysée et le menu déroulant de la qualité" },
        { id: "queue", title: "Tout dans la file", body: "Plusieurs URL, ou toute une liste de lecture. Choisissez combien de téléchargements simultanés, puis mettez en pause, reprenez ou annulez. Progression, débit et temps restant en un coup d'œil.", alt: "Une file de téléchargements en cours" },
        { id: "history", title: "Retrouvez tout dans l'historique", body: "Tout ce que vous avez enregistré dans une seule liste. Recherchez, ouvrez le dossier du fichier ou retéléchargez la même chose.", alt: "La liste de l'historique des téléchargements" },
        { id: "settings", title: "Jusque dans les détails", body: "Dossiers, noms de fichiers, miniatures et tags intégrés, sous-titres, cookies, proxy et limite de débit. Avec un thème sombre et un thème clair.", alt: "L'écran des paramètres" },
      ],
    },
    light: {
      title: "Le moteur, toujours à jour.",
      rows: [
        ["yt-dlp", "Récupère les vidéos. Mise à jour depuis les paramètres"],
        ["ffmpeg", "Fusionne et convertit. Mise à jour depuis les paramètres"],
        ["Deno", "Suit les évolutions de YouTube"],
        ["Vérification automatique", "Recherche des mises à jour une fois par jour au lancement"],
      ],
      note: "Un site peut changer et empêcher les téléchargements. Dans ce cas, mettez le moteur à jour dans les paramètres.",
      shotAlt: "Les paramètres du moteur : versions de yt-dlp, ffmpeg et Deno, et boutons de mise à jour.",
    },
    more: {
      title: "et aussi",
      rows: [
        ["Audio", "MP3 (128 / 192 / 320 kbps), M4A, Opus, FLAC et WAV. Miniatures et tags peuvent être intégrés."],
        ["Sous-titres", "Choisissez les langues et intégrez-les à la vidéo."],
        ["Cookies", "Utilisez les cookies de votre navigateur pour les vidéos avec restriction d'âge ou réservées aux membres."],
        ["Listes de lecture", "N'ajoutez que les éléments voulus depuis la liste."],
        ["Limite de débit et proxy", "Réglez une limite de débit et un proxy adaptés à votre connexion."],
        ["Nouvelle tentative automatique", "Les erreurs temporaires comme 403 sont réessayées automatiquement."],
      ],
    },
    close: {
      title: "Télécharger",
      lead: "Pour Windows 10 / 11.",
      button: "Télécharger pour Windows",
      version: "version",
      pending: "La page de téléchargement arrive bientôt.",
      smartscreen: "L'installateur n'est pas signé : Windows SmartScreen peut afficher un avertissement au premier lancement. Utilisez les contenus protégés conformément à la loi et aux conditions de chaque service.",
      shotAlt: "L'écran de l'historique : la liste des vidéos et de l'audio enregistrés.",
    },
    archive: { link: "Versions précédentes", title: "Archives", lead: "Toutes les versions de m3imdl publiées jusqu'ici.", latest: "dernière", download: "télécharger", changes: "modifications", size: "taille", back: "← Retour à l'accueil", notes: { "0.1.0": ["La première version."] } },
    footer: { text: FOOT, mascotAlt: "Le personnage de m3imdl" },
  },

  it: {
    title: "m3imdl | Salva video e audio incollando un URL",
    description: "Incolla un URL e salva video e audio da YouTube e altri siti. Un adorabile downloader per Windows, con scelta di qualità e formato.",
    nav: { features: "funzioni", light: "motore", needs: "requisiti", download: "download", language: "lingua", skip: "vai al contenuto", onPage: "in questa pagina" },
    hero: {
      title: "Incolla,|e salva.",
      kind: "downloader di video e audio",
      lead: "Basta incollare un URL. Salva video e audio nella qualità e nel formato che preferisci. Un'app per Windows.",
      primary: "Scarica",
      platform: "Windows 10 / 11 (64 bit)",
      secondary: "Scopri le funzioni",
      shotAlt: "m3imdl con il tema scuro: una coda di download con avanzamento, velocità e tempo rimanente per ognuno.",
    },
    needs: {
      title: "Requisiti",
      artAlt: "Il personaggio di m3imdl",
      lead: "Per installarlo non serve nulla di speciale.",
      rows: [
        ["Sistema", "Windows 10 / 11 (64 bit)"],
        ["Programma di installazione", "Circa 53 MB"],
        ["Formati", "Video: MP4 / WebM / MKV, audio: MP3 / M4A / Opus / FLAC / WAV"],
        ["Primo avvio", "Al primo avvio recupera automaticamente yt-dlp, ffmpeg e Deno (circa 300 MB, serve una connessione a Internet)"],
        ["Lingue", "Giapponese, inglese, cinese (semplificato e tradizionale), coreano, tedesco, francese, italiano, spagnolo"],
        ["Disinstallazione", "Scegli tu se mantenere impostazioni e cronologia"],
      ],
    },
    features: {
      title: "Uno per uno.",
      panels: [
        { id: "analyze", title: "Incolla e scegli", body: "Incolla un URL per vedere titolo e miniatura. Vengono elencate solo le qualità che quel video offre davvero: niente da indovinare. Salva video o audio nel formato che vuoi.", alt: "Un video analizzato e il menu a discesa della qualità" },
        { id: "queue", title: "Tutto in coda", body: "Più URL, o un'intera playlist. Scegli quanti download far andare insieme e metti in pausa, riprendi o annulla. Avanzamento, velocità e tempo rimanente a colpo d'occhio.", alt: "Una coda di download in corso" },
        { id: "history", title: "Di nuovo dalla cronologia", body: "Tutto ciò che hai salvato in un solo elenco. Cerca, apri la cartella del file o scarica di nuovo lo stesso contenuto.", alt: "L'elenco della cronologia dei download" },
        { id: "settings", title: "Fino ai dettagli", body: "Cartelle di salvataggio, nomi dei file, miniature e tag incorporati, sottotitoli, cookie, proxy e limite di velocità. Con tema scuro e chiaro.", alt: "La schermata delle impostazioni" },
      ],
    },
    light: {
      title: "Il motore, sempre aggiornato.",
      rows: [
        ["yt-dlp", "Recupera i video. Si aggiorna dalle impostazioni"],
        ["ffmpeg", "Unisce e converte. Si aggiorna dalle impostazioni"],
        ["Deno", "Serve per stare al passo con i cambiamenti di YouTube"],
        ["Controllo automatico", "Cerca aggiornamenti una volta al giorno all'avvio"],
      ],
      note: "Se un sito cambia, i download possono smettere di funzionare. In tal caso aggiorna il motore dalle impostazioni.",
      shotAlt: "Le impostazioni del motore: versioni di yt-dlp, ffmpeg e Deno e pulsanti di aggiornamento.",
    },
    more: {
      title: "e altro",
      rows: [
        ["Audio", "MP3 (128 / 192 / 320 kbps), M4A, Opus, FLAC e WAV. Si possono incorporare miniature e tag."],
        ["Sottotitoli", "Scegli le lingue e incorporale nel video."],
        ["Cookie", "Usa i cookie del browser per video con limiti di età o riservati agli iscritti."],
        ["Playlist", "Aggiungi solo gli elementi che vuoi dall'elenco."],
        ["Limite di velocità e proxy", "Imposta un limite di velocità e un proxy adatti alla tua connessione."],
        ["Nuovi tentativi automatici", "Gli errori temporanei come il 403 vengono ritentati automaticamente."],
      ],
    },
    close: {
      title: "Download",
      lead: "Per Windows 10 / 11.",
      button: "Scarica per Windows",
      version: "versione",
      pending: "La pagina di download è in preparazione.",
      smartscreen: "Il programma di installazione non è firmato, quindi Windows SmartScreen può mostrare un avviso al primo avvio. Usa i contenuti protetti da copyright nel rispetto della legge e dei termini di ciascun servizio.",
      shotAlt: "La schermata della cronologia: l'elenco di video e audio salvati.",
    },
    archive: { link: "Versioni precedenti", title: "Archivio", lead: "Tutte le versioni di m3imdl pubblicate finora.", latest: "ultima", download: "scarica", changes: "modifiche", size: "dimensione", back: "← Torna all'inizio", notes: { "0.1.0": ["La prima versione."] } },
    footer: { text: FOOT, mascotAlt: "Il personaggio di m3imdl" },
  },

  es: {
    title: "m3imdl | Guarda vídeos y audio pegando una URL",
    description: "Pega una URL y guarda vídeos y audio de YouTube y más. Un adorable descargador para Windows, con calidad y formato a tu elección.",
    nav: { features: "funciones", light: "motor", needs: "requisitos", download: "descargar", language: "idioma", skip: "ir al contenido", onPage: "en esta página" },
    hero: {
      title: "Pega,|y guarda.",
      kind: "descargador de vídeo y audio",
      lead: "Solo pega una URL. Guarda vídeos y audio con la calidad y el formato que prefieras. Una aplicación para Windows.",
      primary: "Descargar",
      platform: "Windows 10 / 11 (64 bits)",
      secondary: "Ver las funciones",
      shotAlt: "m3imdl con el tema oscuro: una cola de descargas con progreso, velocidad y tiempo restante de cada una.",
    },
    needs: {
      title: "Requisitos",
      artAlt: "El personaje de m3imdl",
      lead: "No hace falta nada especial para instalarlo.",
      rows: [
        ["Sistema", "Windows 10 / 11 (64 bits)"],
        ["Instalador", "Unos 53 MB"],
        ["Formatos", "Vídeo: MP4 / WebM / MKV, audio: MP3 / M4A / Opus / FLAC / WAV"],
        ["Primer inicio", "En el primer inicio obtiene automáticamente yt-dlp, ffmpeg y Deno (unos 300 MB, requiere conexión a Internet)"],
        ["Idiomas", "Japonés, inglés, chino (simplificado y tradicional), coreano, alemán, francés, italiano y español"],
        ["Desinstalación", "Tú eliges si conservar los ajustes y el historial"],
      ],
    },
    features: {
      title: "Veámoslo de cerca.",
      panels: [
        { id: "analyze", title: "Pega y elige", body: "Pega una URL y verás el título y la miniatura. Solo se listan las calidades que ese vídeo ofrece de verdad, sin adivinar. Guarda vídeo o audio en el formato que quieras.", alt: "Un vídeo analizado y el menú desplegable de calidad" },
        { id: "queue", title: "Todo a la cola", body: "Varias URL o una lista de reproducción entera. Decide cuántas descargas van a la vez y pausa, reanuda o cancela. Progreso, velocidad y tiempo restante de un vistazo.", alt: "Una cola de descargas en curso" },
        { id: "history", title: "De nuevo desde el historial", body: "Todo lo que guardaste en una sola lista. Busca, abre la carpeta del archivo o vuelve a descargar lo mismo.", alt: "La lista del historial de descargas" },
        { id: "settings", title: "Hasta el último detalle", body: "Carpetas, nombres de archivo, miniaturas y etiquetas incrustadas, subtítulos, cookies, proxy y límite de velocidad. Con tema oscuro y claro.", alt: "La pantalla de ajustes" },
      ],
    },
    light: {
      title: "El motor, siempre al día.",
      rows: [
        ["yt-dlp", "Obtiene los vídeos. Se actualiza desde los ajustes"],
        ["ffmpeg", "Une y convierte. Se actualiza desde los ajustes"],
        ["Deno", "Sirve para seguir los cambios de YouTube"],
        ["Comprobación automática", "Busca actualizaciones una vez al día al iniciar"],
      ],
      note: "Si un sitio cambia, las descargas pueden dejar de funcionar. Entonces, actualiza el motor en los ajustes.",
      shotAlt: "Los ajustes del motor: versiones de yt-dlp, ffmpeg y Deno y los botones de actualización.",
    },
    more: {
      title: "y más",
      rows: [
        ["Audio", "MP3 (128 / 192 / 320 kbps), M4A, Opus, FLAC y WAV. Se pueden incrustar miniaturas y etiquetas."],
        ["Subtítulos", "Elige los idiomas e incrústalos en el vídeo."],
        ["Cookies", "Usa las cookies de tu navegador para vídeos con restricción de edad o solo para miembros."],
        ["Listas de reproducción", "Añade solo los elementos que quieras de la lista."],
        ["Límite de velocidad y proxy", "Configura un límite de velocidad y un proxy según tu conexión."],
        ["Reintento automático", "Los errores temporales, como el 403, se reintentan automáticamente."],
      ],
    },
    close: {
      title: "Descargar",
      lead: "Para Windows 10 / 11.",
      button: "Descargar para Windows",
      version: "versión",
      pending: "La página de descarga estará lista pronto.",
      smartscreen: "El instalador no está firmado, así que Windows SmartScreen puede mostrar una advertencia la primera vez. Usa el contenido protegido por derechos de autor conforme a la ley y a las condiciones de cada servicio.",
      shotAlt: "La pantalla del historial: la lista de vídeos y audio guardados.",
    },
    archive: { link: "Versiones anteriores", title: "Archivo", lead: "Todas las versiones de m3imdl publicadas hasta ahora.", latest: "última", download: "descargar", changes: "cambios", size: "tamaño", back: "← Volver al inicio", notes: { "0.1.0": ["La primera versión."] } },
    footer: { text: FOOT, mascotAlt: "El personaje de m3imdl" },
  },
};

/** アーカイブページの場所 */
export const archivePathFor = (l: Lang) => pathFor(l) + "archive/";

/** HTML の lang 属性・hreflang */
export const htmlLang = (l: Lang) => (l === "zh" ? "zh-Hans" : l === "tw" ? "zh-Hant" : l);
