'use strict';
/* Renderer: talks to the Rust daemon (or a mock with ?mock=1 for UI dev). */
const qs = new URLSearchParams(location.search);
const MOCK = qs.get('mock') === '1';
const BASE = MOCK ? null : `http://127.0.0.1:${qs.get('port')}`;
const TOKEN = MOCK ? null : qs.get('token');

const el = (id: string): any => document.getElementById(id);
const state: { lang: string; accent: string } = { lang: 'ru', accent: '#bfff00' };

/* ================= i18n (формальное «Вы»; en-US поддерживается) ================= */
const I18N = {
  ru: {
    navHome: 'Главная', navLibrary: 'Видео', navConvert: 'Конвертация', navHistory: 'История операций', navSettings: 'Настройки', navDoctor: 'Система',
    urlPh: 'Вставьте ссылку (YouTube, VK, Twitch…) и нажмите Enter…',
    httpChunkSize: 'Размер HTTP-блока (пусто — выключено):', dlSettings: 'Настройки загрузки (пресеты)', download: 'Скачать',
    dlPreset: 'Пресет кодека:', dlVideoPreset: 'Видео-пресет:', dlQuality: 'Макс. качество:',
    dlAudioOnly: 'Извлечь только аудио', qBest: 'Лучшее доступное (Max)', dlCut: 'Вырезка по времени (напр. 00:01:00-00:03:30, либо не указывайте):',
    dlSubs: 'Субтитры (ru,en)', dlSponsor: 'SponsorBlock (вырезать спонсорские сегменты)',
    dlMeta: 'Встраивать метаданные', dlThumb: 'Встраивать обложку (поиск миниатюр + перезапись файла)',
    brandHint1: 'Вставьте ссылку выше и нажмите Enter — начнётся загрузка',
    brandHint2: 'Alt+3 — редактор видео и аудио',
    slotsTitle: 'Загрузки', slotSizeHint: 'Ctrl + колесо — размер слотов',
    clearDone: 'Очистить завершённые', groupBtn: 'Сгруппировать', ungroup: 'Расформировать',
    groupName: 'Группа', waiting: 'Ожидает очереди', queued: 'В очереди…',
    interrupted: 'Прервано перезапуском', removeSlot: 'Убрать',
    dropHint: 'Перетащите файл в это окно, чтобы конвертировать его',
    dropSub: 'Файл будет открыт во вкладке «Конвертация»',
    convDrop: 'Перетащите медиафайл сюда либо выберите его ниже',
    browse: 'Обзор файлов', up: 'Вверх', convInput: 'Входной файл:',
    convInputPh: 'Выберите файл слева, перетащите его или укажите путь…',
    noFile: 'Файл не выбран', selected: 'Выбрано', convPreset: 'Профиль конвертации:',
    convOutput: 'Выходной файл (необязательно):',
    convOutputPh: 'Не указывайте — имя будет подобрано автоматически',
    convertBtn: 'Конвертировать', pickFileFirst: 'Сначала выберите входной файл.',
    pickPreset: 'Выберите профиль конвертации.', dirEmpty: 'Пустая папка',
    appearance: 'Оформление', accentCustom: 'Свой акцентный цвет (hex):',
    language: 'Язык интерфейса:', videoPreset: 'Видео-пресет по умолчанию:',
    langNote: 'Американский английский (en-US) поддерживается полностью.',
    dlSettingsGroup: 'Загрузки', dlDir: 'Папка загрузок:', audioFmt: 'Аудио-формат:',
    subLangs: 'Языки субтитров:', proxy: 'Прокси:', frags: 'Параллельных фрагментов:',
    queueMax: 'Макс. фоновых задач:', noMtime: 'Не изменять время файла (--no-mtime)',
    winNames: 'Безопасные имена файлов (--windows-filenames)', archive: 'Архив загрузок (без повторов)',
    save: 'Сохранить настройки', history: 'История операций', clear: 'Очистить',
    histEmpty: 'История пуста.', remove: 'Убрать', delFile: 'Удалить файл',
    cancel: 'Отмена', refresh: 'Обновить',
    libEmpty: 'Папка пуста. Скачайте что-нибудь — файлы появятся здесь с превью.',
    confirmDelFile: 'Удалить файл с диска?', confirmClear: 'Очистить всю историю операций?',
    recheck: 'Проверить снова', checking: 'Проверка…',
    tDlFail: 'Не удалось начать загрузку:', tConvStarted: 'Конвертация началась.',
    tConvFail: 'Конвертация не началась:', tSaved: 'Настройки сохранены.',
    tSaveFail: 'Не удалось сохранить:', tLoadFail: 'Не удалось загрузить настройки:',
    tBadAccent: 'Укажите цвет в формате hex, например #bfff00.',
    tDropNoPath: 'Не удалось получить путь к файлу. Укажите его вручную в «Конвертации».',
    tErr: 'Ошибка', taskLost: 'Связь с задачей потеряна', loading: 'Загрузка…',
    setTabGen: 'Основные', setTabCodecs: 'Видео и кодеки', setTabNet: 'Ускорение и сеть', setTabTools: 'Инструменты', setTabIface: 'Интерфейс',
    userGoal: 'Основная цель:', cookiesMode: 'Авторизация (Cookies):',
    cookiesFile: 'Путь к cookies.txt:', cookiesBrowser: 'Браузер для чтения cookies:',
    archiveFile: 'Файл архива:', proxyUrl: 'Proxy URL:',
    transcodeMode: 'Движок транскодинга:', transcEmbedded: 'Встроенный (yt-dlp --recode)',
    transcExternal: 'Внешний FFmpeg (отдельно, тот же результат)',
    thumbFormat: 'Формат обложек:', ffmpegSuffix: 'Суффиксы в именах FFmpeg',
    overwriteOrig: 'Заменять исходный файл',
    ffmpegPath: 'Путь к ffmpeg:', ffmpegPathPh: 'Пусто — искать в PATH',
    ffmpegHint: 'Укажите полный путь, если yt-dlp не находит ffmpeg из PATH.', ffmpegCheck: 'Проверить',
    tuiTheme: 'Тема консоли (TUI):', progressStyle: 'Стиль прогресса (консоль):',
    termBg: 'Прозрачный фон терминала', notifyBell: 'Звуковой сигнал по завершении',
    autoCheck: 'Проверять зависимости при старте', showLogo: 'Показывать логотип на главном экране', logoMode: 'Режим логотипа (консоль):',
    logoAscii: 'ASCII-пресет:', logoProto: 'Протокол картинок:', logoImage: 'Картинка логотипа (путь):',
    logoNote: 'Картинки работают только в Kitty / iTerm2 / WezTerm.',
    defaultEditor: 'Редактор по умолчанию:', resetBtn: 'Сбросить к заводским',
    confirmReset: 'Сбросить все настройки к заводским?',
    logWaiting: 'Логов пока нет — слот ожидает очереди.', logEmpty: 'Логов пока нет.',
    ckNone: 'Отключено', ckFile: 'Файл cookies.txt', ckBrowser: 'Из браузера',
    logoAsciiMode: 'ASCII', logoImgMode: 'Картинка',
    dlSavedPreset: 'Сохранённый пресет:', dlSavePreset: 'Сохранить как пресет…', dlNoPresets: 'Нет сохранённых пресетов', dlManual: 'Не использовать (ручные настройки)',
    presetsTitle: 'Пресеты загрузок', presetsHint: 'Ctrl+Shift+I — быстрый доступ', presetHint: 'Сохранённые наборы настроек для быстрой загрузки. Выберите пресет на шестерёнке при скачивании.',
    presetCreate: 'Сохранить текущие…', presetEmpty: 'Нет сохранённых пресетов. Сохраните текущие настройки на шестерёнке.', presetDelete: 'Удалить', presetUse: 'Использовать',
    presetDeleteConfirm: 'Удалить пресет?', presetNamePrompt: 'Имя пресета:', presetCreated: 'Пресет сохранён', presetDeleted: 'Пресет удалён', tPresetFail: 'Не удалось сохранить пресет:',
    presetEditorTitle: 'Редактор пресета', presetName: 'Имя пресета:', presetTabGen: 'Основные', presetTabCodecs: 'Видео и аудио', presetTabSubs: 'Субтитры', presetTabNet: 'Сеть', presetTabAuth: 'Авторизация',
    presetQuality: 'Макс. качество:', presetSection: 'Вырезка по времени:', presetTemplate: 'Шаблон имени файла:', presetRestrict: 'ASCII имена', presetVcodec: 'Видео-кодек:', presetFps: 'Лимит FPS:',
    presetAudioOnly: 'Только аудио', presetAudioQuality: 'Качество аудио:', presetSubsEnabled: 'Скачивать субтитры', presetAutoSubs: 'Авто-субтитры', presetEmbedSubs: 'Встраивать субтитры', presetEmbedMeta: 'Метаданные', presetEmbedThumb: 'Обложка', presetEmbedChapters: 'Главы', presetSplitChapters: 'Разделить по главам', presetWriteExtra: 'Описание и миниатюра', presetSponsorBlock: 'SponsorBlock:', presetRetries: 'Ретраи:', presetRatelimit: 'Лимит скорости:', presetGeobypass: 'Geo-bypass', presetLiveStart: 'Live from start', presetVideoPassword: 'Пароль видео:', presetCookiesMode: 'Cookies режим:', presetProxyMode: 'Proxy режим:', presetForceOverwrite: 'Принудительная перезапись (--force-overwrites)',
    presetEdit: 'Редактировать',
    paletteTitle: 'Команды', palettePh: 'Поиск команды…', paletteEmpty: 'Ничего не найдено',
    paletteHint: '↑↓ — выбор, Enter — выполнить, Esc — закрыть',
    wsEmptyTitle: 'Универсальный редактор — всё в одном месте', wsEmptyHint: 'Перетащи файл на это окно (или на главную) или выбери слева — откроется единый редактор: звук-микс, pipeline, фильтры, субтитры, метаданные, preview.', wsEmptyAlt: 'открыть/переключить редактор', wsNavFile: 'Файл', wsNavInspector: 'Инспектор', wsNavVideo: 'Видео', wsNavAudio: 'Аудио / Микс', wsNavCut: 'Обрезка / Aspect', wsNavFilter: 'Фильтры', wsNavSubs: 'Субтитры', wsNavMeta: 'Метаданные', wsExport: 'ЭКСПОРТ', wsNoFile: 'не выбран — перетащи файл или выбери слева', wsSecInspectorHint: 'Детальная информация ffprobe уже в блоке Файл — здесь можно скопировать команду.', wsSecVideoHint: 'Выбери пресет или задай кодек вручную и нажми Добавить — появится в Pipeline.', wsPreviewTitle: 'Предпросмотр', wsSecAudioHint: 'Микс звука, громкость, нормализация, добавление дорожки.',
    consoleTitle: 'Консоль', consolePh: 'help — список команд',
  },
  en: {
    navHome: 'Home', navLibrary: 'Library', navConvert: 'Convert', navHistory: 'Operation history', navSettings: 'Settings', navDoctor: 'System',
    urlPh: 'Paste a link (YouTube, VK, Twitch…) and press Enter…',
    httpChunkSize: 'HTTP chunk size (empty disables):', dlSettings: 'Download settings (presets)', download: 'Download',
    dlPreset: 'Codec preset:', dlVideoPreset: 'Video preset:', dlQuality: 'Max quality:',
    dlAudioOnly: 'Extract audio only', qBest: 'Best available (Max)', dlCut: 'Time range cut (e.g. 00:01:00-00:03:30, or leave empty):',
    dlSubs: 'Subtitles (ru,en)', dlSponsor: 'SponsorBlock (cut sponsor segments)',
    dlMeta: 'Embed metadata', dlThumb: 'Embed thumbnail (thumbnail hunt + file rewrite)',
    brandHint1: 'Paste a link above and press Enter to start a download',
    brandHint2: 'Alt+3 — video and audio editor',
    slotsTitle: 'Downloads', slotSizeHint: 'Ctrl + wheel — slot size',
    clearDone: 'Clear finished', groupBtn: 'Group', ungroup: 'Ungroup',
    groupName: 'Group', waiting: 'Queued in group', queued: 'Queued…',
    interrupted: 'Interrupted by restart', removeSlot: 'Remove',
    dropHint: 'Drag and drop a file here to convert it',
    dropSub: 'The file will open in the Convert view',
    convDrop: 'Drag a media file here or pick one below',
    browse: 'Browse files', up: 'Up', convInput: 'Input file:',
    convInputPh: 'Pick a file on the left, drag it here or type a path…',
    noFile: 'No file selected', selected: 'Selected', convPreset: 'Conversion profile:',
    convOutput: 'Output file (optional):',
    convOutputPh: 'Leave empty — a name will be generated automatically',
    convertBtn: 'Convert', pickFileFirst: 'Please select an input file first.',
    pickPreset: 'Please select a conversion profile.', dirEmpty: 'Empty folder',
    appearance: 'Appearance (customise colours)', accentCustom: 'Custom accent colour (hex):',
    language: 'Interface language:', videoPreset: 'Default video preset:',
    langNote: 'British English spelling is used across the interface.',
    dlSettingsGroup: 'Downloads', dlDir: 'Download folder:', audioFmt: 'Audio format:',
    subLangs: 'Subtitle languages:', proxy: 'Proxy:', frags: 'Concurrent fragments:',
    queueMax: 'Max background tasks:', noMtime: 'Keep file timestamps (--no-mtime)',
    winNames: 'Safe filenames (--windows-filenames)', archive: 'Download archive (no duplicates)',
    save: 'Save settings', history: 'Operation history', clear: 'Clear',
    histEmpty: 'History is empty.', remove: 'Remove', delFile: 'Delete file',
    cancel: 'Cancel', refresh: 'Refresh',
    libEmpty: 'The folder is empty. Download something — files will appear here with thumbnails.',
    confirmDelFile: 'Delete the file from disk?', confirmClear: 'Clear the entire operation history?',
    recheck: 'Re-check', checking: 'Checking…',
    tDlFail: 'Could not start the download:', tConvStarted: 'Conversion started.',
    tConvFail: 'Could not start the conversion:', tSaved: 'Settings saved.',
    tSaveFail: 'Could not save:', tLoadFail: 'Could not load settings:',
    tBadAccent: 'Please enter a hex colour, e.g. #bfff00.',
    tDropNoPath: 'Could not read the file path. Please enter it manually in Convert.',
    tErr: 'Error', taskLost: 'Lost contact with the task', loading: 'Loading…',
    setTabGen: 'General', setTabCodecs: 'Video & Codecs', setTabNet: 'Speed & Network', setTabTools: 'Tools', setTabIface: 'Interface',
    userGoal: 'Primary use-case:', cookiesMode: 'Authentication (Cookies):',
    cookiesFile: 'Path to cookies.txt:', cookiesBrowser: 'Browser to read cookies from:',
    archiveFile: 'Archive file:', proxyUrl: 'Proxy URL:',
    transcodeMode: 'Transcoding engine:', transcEmbedded: 'Embedded (yt-dlp --recode)',
    transcExternal: 'External FFmpeg (separate, same output)',
    thumbFormat: 'Thumbnail format:', ffmpegSuffix: 'FFmpeg filename suffixes',
    overwriteOrig: 'Replace the source file',
    ffmpegPath: 'Path to ffmpeg:', ffmpegPathPh: 'Empty — search in PATH',
    ffmpegHint: 'Set a full path if yt-dlp cannot find ffmpeg from PATH.', ffmpegCheck: 'Check',
    tuiTheme: 'Console theme (TUI):', progressStyle: 'Progress style (console):',
    termBg: 'Transparent terminal background', notifyBell: 'Bell on finish',
    autoCheck: 'Check dependencies at startup', showLogo: 'Show logo on the home screen', logoMode: 'Logo mode (console):',
    logoAscii: 'ASCII preset:', logoProto: 'Image protocol:', logoImage: 'Logo image (path):',
    logoNote: 'Images work only in Kitty / iTerm2 / WezTerm.',
    defaultEditor: 'Default editor:', resetBtn: 'Reset to defaults',
    confirmReset: 'Reset all settings to factory defaults?',
    logWaiting: 'No logs yet — the slot is queued.', logEmpty: 'No logs yet.',
    ckNone: 'Disabled', ckFile: 'cookies.txt file', ckBrowser: 'From browser',
    logoAsciiMode: 'ASCII', logoImgMode: 'Image',
    dlSavedPreset: 'Saved preset:', dlSavePreset: 'Save as preset…', dlNoPresets: 'No saved presets', dlManual: 'Manual settings (no preset)',
    presetsTitle: 'Download Presets', presetsHint: 'Ctrl+Shift+I — quick access', presetHint: 'Saved settings bundles for quick downloads. Pick a preset from the gear menu when downloading.',
    presetCreate: 'Save current…', presetEmpty: 'No saved presets yet. Save current gear settings as a preset.', presetDelete: 'Delete', presetUse: 'Use',
    presetDeleteConfirm: 'Delete preset?', presetNamePrompt: 'Preset name:', presetCreated: 'Preset saved', presetDeleted: 'Preset deleted', tPresetFail: 'Could not save preset:',
    presetEditorTitle: 'Preset Editor', presetName: 'Preset name:', presetTabGen: 'General', presetTabCodecs: 'Video & Codecs', presetTabSubs: 'Subtitles', presetTabNet: 'Network', presetTabAuth: 'Auth',
    presetQuality: 'Max quality:', presetSection: 'Time range:', presetTemplate: 'File name template:', presetRestrict: 'ASCII names', presetVcodec: 'Video codec:', presetFps: 'FPS limit:',
    presetAudioOnly: 'Audio only', presetAudioQuality: 'Audio quality:', presetSubsEnabled: 'Download subtitles', presetAutoSubs: 'Auto-subs', presetEmbedSubs: 'Embed subs', presetEmbedMeta: 'Metadata', presetEmbedThumb: 'Thumbnail', presetEmbedChapters: 'Chapters', presetSplitChapters: 'Split by chapters', presetWriteExtra: 'Description & thumbnail', presetSponsorBlock: 'SponsorBlock:', presetRetries: 'Retries:', presetRatelimit: 'Rate limit:', presetGeobypass: 'Geo-bypass', presetLiveStart: 'Live from start', presetVideoPassword: 'Video password:', presetCookiesMode: 'Cookies mode:', presetProxyMode: 'Proxy mode:', presetForceOverwrite: 'Force overwrite (--force-overwrites)',
    presetEdit: 'Edit',
    paletteTitle: 'Commands', palettePh: 'Search commands…', paletteEmpty: 'No matches',
    paletteHint: '↑↓ — navigate, Enter — run, Esc — close',
    wsEmptyTitle: 'Universal editor — everything in one place', wsEmptyHint: 'Drag a file here (or onto Home) or pick from left — unified editor will open: audio mix, pipeline, filters, subtitles, metadata, preview.', wsEmptyAlt: 'open/switch editor', wsNavFile: 'File', wsNavInspector: 'Inspector', wsNavVideo: 'Video', wsNavAudio: 'Audio / Mix', wsNavCut: 'Cut / Aspect', wsNavFilter: 'Filters', wsNavSubs: 'Subtitles', wsNavMeta: 'Metadata', wsExport: 'EXPORT', wsNoFile: 'not selected — drag file or pick from left', wsSecInspectorHint: 'Detailed ffprobe info is in File block — copy command here.', wsSecVideoHint: 'Pick preset or set codec manually and click Add — appears in Pipeline.', wsPreviewTitle: 'Preview', wsSecAudioHint: 'Audio mix, volume, normalize, add track.',
    consoleTitle: 'Console', consolePh: 'help — list commands',
  },
  'en-US': {
    navHome: 'Home', navLibrary: 'Library', navConvert: 'Convert', navHistory: 'Operation history', navSettings: 'Settings', navDoctor: 'System',
    urlPh: 'Paste a link (YouTube, VK, Twitch…) and press Enter…',
    httpChunkSize: 'HTTP chunk size (empty disables):', dlSettings: 'Download settings (presets)', download: 'Download',
    dlPreset: 'Codec preset:', dlVideoPreset: 'Video preset:', dlQuality: 'Max quality:',
    dlAudioOnly: 'Extract audio only', qBest: 'Best available (Max)', dlCut: 'Time range cut (e.g. 00:01:00-00:03:30, or leave empty):',
    dlSubs: 'Subtitles (ru,en)', dlSponsor: 'SponsorBlock (cut sponsor segments)',
    dlMeta: 'Embed metadata', dlThumb: 'Embed thumbnail (thumbnail hunt + file rewrite)',
    brandHint1: 'Paste a link above and press Enter to start a download',
    brandHint2: 'Alt+3 — video and audio editor',
    slotsTitle: 'Downloads', slotSizeHint: 'Ctrl + wheel — slot size',
    clearDone: 'Clear finished', groupBtn: 'Group', ungroup: 'Ungroup',
    groupName: 'Group', waiting: 'Queued in group', queued: 'Queued…',
    interrupted: 'Interrupted by restart', removeSlot: 'Remove',
    dropHint: 'Drag and drop a file here to convert it',
    dropSub: 'The file will open in the Convert view',
    convDrop: 'Drag a media file here or pick one below',
    browse: 'Browse files', up: 'Up', convInput: 'Input file:',
    convInputPh: 'Pick a file on the left, drag it here or type a path…',
    noFile: 'No file selected', selected: 'Selected', convPreset: 'Conversion profile:',
    convOutput: 'Output file (optional):',
    convOutputPh: 'Leave empty — a name will be generated automatically',
    convertBtn: 'Convert', pickFileFirst: 'Please select an input file first.',
    pickPreset: 'Please select a conversion profile.', dirEmpty: 'Empty folder',
    appearance: 'Appearance (customize colors)', accentCustom: 'Custom accent color (hex):',
    language: 'Interface language:', videoPreset: 'Default video preset:',
    langNote: 'American English spelling is used across the interface.',
    dlSettingsGroup: 'Downloads', dlDir: 'Download folder:', audioFmt: 'Audio format:',
    subLangs: 'Subtitle languages:', proxy: 'Proxy:', frags: 'Concurrent fragments:',
    queueMax: 'Max background tasks:', noMtime: 'Keep file timestamps (--no-mtime)',
    winNames: 'Safe filenames (--windows-filenames)', archive: 'Download archive (no duplicates)',
    save: 'Save settings', history: 'Operation history', clear: 'Clear',
    histEmpty: 'History is empty.', remove: 'Remove', delFile: 'Delete file',
    cancel: 'Cancel', refresh: 'Refresh',
    libEmpty: 'The folder is empty. Download something — files will appear here with thumbnails.',
    confirmDelFile: 'Delete the file from disk?', confirmClear: 'Clear the entire operation history?',
    recheck: 'Re-check', checking: 'Checking…',
    tDlFail: 'Could not start the download:', tConvStarted: 'Conversion started.',
    tConvFail: 'Could not start the conversion:', tSaved: 'Settings saved.',
    tSaveFail: 'Could not save:', tLoadFail: 'Could not load settings:',
    tBadAccent: 'Please enter a hex color, e.g. #bfff00.',
    tDropNoPath: 'Could not read the file path. Please enter it manually in Convert.',
    tErr: 'Error', taskLost: 'Lost contact with the task', loading: 'Loading…',
    setTabGen: 'General', setTabCodecs: 'Video & Codecs', setTabNet: 'Speed & Network', setTabTools: 'Tools', setTabIface: 'Interface',
    userGoal: 'Primary use-case:', cookiesMode: 'Authentication (Cookies):',
    cookiesFile: 'Path to cookies.txt:', cookiesBrowser: 'Browser to read cookies from:',
    archiveFile: 'Archive file:', proxyUrl: 'Proxy URL:',
    transcodeMode: 'Transcoding engine:', transcEmbedded: 'Embedded (yt-dlp --recode)',
    transcExternal: 'External FFmpeg (separate, same output)',
    thumbFormat: 'Thumbnail format:', ffmpegSuffix: 'FFmpeg filename suffixes',
    overwriteOrig: 'Replace the source file',
    ffmpegPath: 'Path to ffmpeg:', ffmpegPathPh: 'Empty — search in PATH',
    ffmpegHint: 'Set a full path if yt-dlp cannot find ffmpeg from PATH.', ffmpegCheck: 'Check',
    tuiTheme: 'Console theme (TUI):', progressStyle: 'Progress style (console):',
    termBg: 'Transparent terminal background', notifyBell: 'Bell on finish',
    autoCheck: 'Check dependencies at startup', showLogo: 'Show logo on the home screen', logoMode: 'Logo mode (console):',
    logoAscii: 'ASCII preset:', logoProto: 'Image protocol:', logoImage: 'Logo image (path):',
    logoNote: 'Images work only in Kitty / iTerm2 / WezTerm.',
    defaultEditor: 'Default editor:', resetBtn: 'Reset to defaults',
    confirmReset: 'Reset all settings to factory defaults?',
    logWaiting: 'No logs yet — the slot is queued.', logEmpty: 'No logs yet.',
    ckNone: 'Disabled', ckFile: 'cookies.txt file', ckBrowser: 'From browser',
    logoAsciiMode: 'ASCII', logoImgMode: 'Image',
    dlSavedPreset: 'Saved preset:', dlSavePreset: 'Save as preset…', dlNoPresets: 'No saved presets', dlManual: 'Manual settings (no preset)',
    presetsTitle: 'Download Presets', presetsHint: 'Ctrl+Shift+I — quick access', presetHint: 'Saved settings bundles for quick downloads. Pick a preset from the gear menu when downloading.',
    presetCreate: 'Save current…', presetEmpty: 'No saved presets yet. Save current gear settings as a preset.', presetDelete: 'Delete', presetUse: 'Use',
    presetDeleteConfirm: 'Delete preset?', presetNamePrompt: 'Preset name:', presetCreated: 'Preset saved', presetDeleted: 'Preset deleted', tPresetFail: 'Could not save preset:',
    presetEditorTitle: 'Preset Editor', presetName: 'Preset name:', presetTabGen: 'General', presetTabCodecs: 'Video & Codecs', presetTabSubs: 'Subtitles', presetTabNet: 'Network', presetTabAuth: 'Auth',
    presetQuality: 'Max quality:', presetSection: 'Time range:', presetTemplate: 'File name template:', presetRestrict: 'ASCII names', presetVcodec: 'Video codec:', presetFps: 'FPS limit:',
    presetAudioOnly: 'Audio only', presetAudioQuality: 'Audio quality:', presetSubsEnabled: 'Download subtitles', presetAutoSubs: 'Auto-subs', presetEmbedSubs: 'Embed subs', presetEmbedMeta: 'Metadata', presetEmbedThumb: 'Thumbnail', presetEmbedChapters: 'Chapters', presetSplitChapters: 'Split by chapters', presetWriteExtra: 'Description & thumbnail', presetSponsorBlock: 'SponsorBlock:', presetRetries: 'Retries:', presetRatelimit: 'Rate limit:', presetGeobypass: 'Geo-bypass', presetLiveStart: 'Live from start', presetVideoPassword: 'Video password:', presetCookiesMode: 'Cookies mode:', presetProxyMode: 'Proxy mode:', presetForceOverwrite: 'Force overwrite (--force-overwrites)',
    presetEdit: 'Edit',
    paletteTitle: 'Commands', palettePh: 'Search commands…', paletteEmpty: 'No matches',
    paletteHint: '↑↓ — navigate, Enter — run, Esc — close',
    wsEmptyTitle: 'Universal editor — everything in one place', wsEmptyHint: 'Drag a file here (or onto Home) or pick from left — unified editor will open: audio mix, pipeline, filters, subtitles, metadata, preview.', wsEmptyAlt: 'open/switch editor', wsNavFile: 'File', wsNavInspector: 'Inspector', wsNavVideo: 'Video', wsNavAudio: 'Audio / Mix', wsNavCut: 'Cut / Aspect', wsNavFilter: 'Filters', wsNavSubs: 'Subtitles', wsNavMeta: 'Metadata', wsExport: 'EXPORT', wsNoFile: 'not selected — drag file or pick from left', wsSecInspectorHint: 'Detailed ffprobe info is in File block — copy command here.', wsSecVideoHint: 'Pick preset or set codec manually and click Add — appears in Pipeline.', wsPreviewTitle: 'Preview', wsSecAudioHint: 'Audio mix, volume, normalize, add track.',
    consoleTitle: 'Console', consolePh: 'help — list commands',
  },
};

const T = (key) => desktopText(key, state.lang) || (I18N[state.lang] && I18N[state.lang][key]) || I18N.ru[key] || key;
Object.assign(I18N.ru, {
  wsOpen:'Открыть', wsTrimTitle:'Обрезка длины', wsTrimHint:'Укажите начало и конец. Работает для видео и аудио.',
  wsSetStart:'Начало = позиция плеера', wsSetEnd:'Конец = позиция плеера', wsFastCut:'Быстро, по ключевым кадрам',
  wsAddTrim:'Применить обрезку', wsAspectTitle:'Соотношение сторон', wsRatio:'Соотношение W:H',
  wsCustom:'Своё…', wsResolution:'Разрешение', wsApplyAspect:'Применить формат',
  wsQueue:'Задачи редактора', wsPreviewBtn:'Предпросмотр результата (5 с)', wsOriginal:'Оригинал',
  wsSelectedTitle:'Выбранные теги', wsSelectedHint:'Перетащите тег справа сюда или нажмите на него. Правая кнопка по выбранному тегу удаляет его.',
  wsDropHint:'Перетащите сюда тег →', wsAvailableTitle:'Теги действий', wsAvailableHint:'Перетащите тег в выбранные или нажмите на него.',
  wsShowCommand:'Показать команду', wsSavePreset:'Сохранить набор', wsCodec:'Видеокодек', wsCancel:'Отмена', wsAdd:'Добавить',
  wsFileFormat:'Формат файла', wsQuality:'Качество (CRF)', wsEncodeSpeed:'Скорость кодирования',
  wsEmptyHint:'Перетащите видео или аудио в окно либо укажите путь к файлу.', wsNavCut:'Обрезка / Кадр', wsSecVideoHint:'Дополнительные настройки кодеков.',
  wsAdvanced:'Точная настройка',
  wsStart:'Начало', wsEnd:'Конец', wsFitMode:'Как вписать видео', wsVideoFilter:'Видеофильтр FFmpeg (например, hflip)', wsAudioFilter:'Аудиофильтр FFmpeg (например, volume=0.8)',
});
for (const lang of ['en', 'en-US']) Object.assign(I18N[lang], {
  wsOpen:'Open', wsTrimTitle:'Trim duration', wsTrimHint:'Set start and end. Works for video and audio.',
  wsSetStart:'Start = playhead', wsSetEnd:'End = playhead', wsFastCut:'Fast, keyframe aligned',
  wsAddTrim:'Apply trim', wsAspectTitle:'Aspect ratio', wsRatio:'Ratio W:H',
  wsCustom:'Custom…', wsResolution:'Resolution', wsApplyAspect:'Apply aspect',
  wsQueue:'Editor tasks', wsPreviewBtn:'Preview result (5 s)', wsOriginal:'Original',
  wsSelectedTitle:'Selected tags', wsSelectedHint:'Drag a tag here or click it. Right-click a selected tag to remove it.',
  wsDropHint:'Drop a tag here →', wsAvailableTitle:'Action tags', wsAvailableHint:'Drag a tag to selected tags or click it.',
  wsShowCommand:'Show command', wsSavePreset:'Save set', wsCodec:'Video codec', wsCancel:'Cancel', wsAdd:'Add',
  wsFileFormat:'File format', wsQuality:'Quality (CRF)', wsEncodeSpeed:'Encoding speed',
  wsEmptyHint:'Drop a video or audio file here, or enter its path.', wsNavCut:'Trim / Frame', wsSecVideoHint:'Additional codec settings.',
  wsAdvanced:'Detailed settings',
  wsStart:'Start', wsEnd:'End', wsFitMode:'How to fit video', wsVideoFilter:'FFmpeg video filter (e.g. hflip)', wsAudioFilter:'FFmpeg audio filter (e.g. volume=0.8)',
});

// Загрузка локалей из файлов locales/*.json (с фолбэком на встроенный I18N)
async function loadLocales() {
  const files = [
    { lang: 'ru', file: 'ru_ru.json' },
    { lang: 'en', file: 'en_gb.json' },
    { lang: 'en-US', file: 'en_us.json' },
  ];
  for (const { lang, file } of files) {
    try {
      // Сначала пробуем статику (работает в Electron file:// и в dev)
      let res = await fetch(`locales/${file}`);
      // Если не получилось и есть daemon — пробуем через API (на будущее)
      if (!res.ok && BASE) {
        try { res = await fetch(`${BASE}/api/locales/${file}`, { headers: { Authorization: `Bearer ${TOKEN}` } }); } catch { /* ignore */ }
      }
      if (res && res.ok) {
        const data = await res.json();
        I18N[lang] = { ...(I18N[lang] || {}), ...data };
      }
    } catch { /* оставляем встроенный */ }
  }
}

const t2 = (key) => T(key); // алиас для совместимости

function isAudioPresetId(id) { return typeof id === 'string' && id.startsWith('audio_'); }

function dlVideoPresetOptions() {
  const all = videoPresetsCache.length ? videoPresetsCache : [];
  const videoOnly = all.filter((p) => !isAudioPresetId(p.id));
  if (!videoOnly.length && all.length) return all.map((p) => ({ value: p.id, label: `${presetLabel(p)}` }));
  return videoOnly.map((p, i) => ({ value: p.id, label: `${i}. ${presetLabel(p)}` }));
}

function applyI18n() {
  document.querySelectorAll<HTMLElement>('[data-i18n]').forEach((n) => { n.textContent = T(n.dataset.i18n); });
  document.querySelectorAll<HTMLInputElement>('[data-i18n-ph]').forEach((n) => { n.placeholder = T(n.dataset.i18nPh); });
  document.querySelectorAll<HTMLElement>('[data-i18n-title]').forEach((n) => { n.title = T(n.dataset.i18nTitle); });
  document.querySelectorAll<HTMLElement>('[data-i18n-aria]').forEach((n) => n.setAttribute('aria-label', T(n.dataset.i18nAria)));
  document.documentElement.lang = state.lang;
  updateAppNavigation();
  cselectSet('quality', qualityOptions(cselectGet('quality')), cselectGet('quality'));
  cselectSet('preset-quality', qualityOptions(cselectGet('preset-quality')), cselectGet('preset-quality'));
  if (videoPresetsCache.length) {
    const vOpts = dlVideoPresetOptions();
    // dl preset - only video presets (audio separated)
    cselectSet('preset', vOpts, cselectGet('preset'));
    cselectSet('set-video-preset', videoPresetsCache.map((p) => ({ value: p.id, label: presetLabel(p) })), cselectGet('set-video-preset'));
    if (cselects['preset-video-preset']) {
      const cur = cselectGet('preset-video-preset');
      const plain = videoPresetsCache.map((p) => ({ value: p.id, label: presetLabel(p) }));
      cselectSet('preset-video-preset', plain.length ? plain : [{ value: 'default', label: 'default' }], cur || 'default');
    }
  }
  if (cselects['dl-vcodec']) cselectSet('dl-vcodec', presetVcodecOptions(), cselectGet('dl-vcodec'));
  if (cselects['dl-fps']) cselectSet('dl-fps', presetFpsOptions(), cselectGet('dl-fps'));
  if (cselects['dl-audio-format']) cselectSet('dl-audio-format', metaCache.audio_formats.map((v) => ({ value: v, label: v })), cselectGet('dl-audio-format'));
  if (cselects['dl-audio-quality']) cselectSet('dl-audio-quality', presetAudioQualityOptions(), cselectGet('dl-audio-quality'));
  if (convertPresetsCache.length) {
    cselectSet('conv-preset', convertPresetsCache.map((p) => ({ value: p.id, label: convPresetLabel(p) })), cselectGet('conv-preset'));
    updateConvertDesc();
  }
  if (cselects['dl-saved-preset']) refreshSavedPresetSelect();
  rebuildSettingsSelects();
  renderSlots();
  renderPresetsList();
}

function presetLabel(p) { return state.lang === 'ru' ? (p.name_ru || p.name_en) : p.name_en; }
function convPresetLabel(p) { return state.lang === 'ru' ? (p.name_ru || p.name_en) : p.name_en; }

const GOALS = {
  ru: {
    editing: 'Видеомонтаж (DaVinci / Premiere)', downloading: 'Обычная загрузка видео',
    audio: 'Извлечение и архивация аудио', transcoding: 'Локальная конвертация FFmpeg',
  },
  en: {
    editing: 'Video Editing (DaVinci / Premiere)', downloading: 'General Media Downloading',
    audio: 'Audio Extraction & Archiving', transcoding: 'FFmpeg Transcoding & Encoding',
  },
  'en-US': {
    editing: 'Video Editing (DaVinci / Premiere)', downloading: 'General Media Downloading',
    audio: 'Audio Extraction & Archiving', transcoding: 'FFmpeg Transcoding & Encoding',
  },
};
const goalLabel = (v) => ((GOALS[state.lang] || GOALS.ru)[v] || v);

/* Справочники из GET /api/meta (single source of truth — Rust). */
let metaCache = {
  themes: [],
  browsers: ['chrome', 'firefox', 'brave', 'edge', 'opera', 'vivaldi', 'chromium', 'safari'],
  logo_ascii: ['standard', 'coder_mini', 'toilet', 'rubifont'],
  logo_protocols: ['kitty', 'iterm2'],
  progress_styles: ['blocks', 'classic', 'dots', 'minimal'],
  user_goals: ['editing', 'downloading', 'audio', 'transcoding'],
  thumbnail_format: ['png', 'jpg', 'webp'],
  audio_formats: ['mp3', 'flac', 'wav', 'm4a', 'opus', 'ogg'],
  video_heights: ['', '144', '240', '360', '420', '480', '720', '1080', '1440', '2160', '4320'],
};
async function loadMeta() {
  try {
    const m = await backend.meta();
    if (m) metaCache = { ...metaCache, ...m };
  } catch { /* fallback-списки выше */ }
}

/* ================= Тосты ================= */
function toast(msg: string, isError = false) {
  const box = el('toasts');
  const div = document.createElement('div');
  div.className = 'toast' + (isError ? ' error' : '');
  div.textContent = msg;
  box.appendChild(div);
  setTimeout(() => {
    div.classList.add('out');
    setTimeout(() => div.remove(), 260);
  }, 3600);
}

/* ================= Кастомный dropdown ================= */
const cselects: Record<string, any> = {};

function cselectInit(id: string, onChange: ((value: string) => void) | null = null) {
  const root = el(id);
  root.classList.add('cselect');
  root.innerHTML = `<button type="button" class="cselect-btn"><span class="cselect-label">…</span><span class="cselect-arrow">▾</span></button><div class="cselect-list hidden"></div>`;
  const st = { value: '', options: [], onChange: onChange || null };
  cselects[id] = st;
  root.querySelector('.cselect-btn').onclick = (e) => {
    e.stopPropagation();
    const wasOpen = root.classList.contains('open');
    closeAllSelects();
    if (!wasOpen) {
      root.classList.add('open');
      root.querySelector('.cselect-list').classList.remove('hidden');
    }
  };
}

function cselectSet(id, options, value) {
  const st = cselects[id];
  if (!st) return;
  st.options = options || [];
  if (value === undefined || !st.options.some((o) => o.value === value)) {
    value = st.options.length ? st.options[0].value : '';
  }
  st.value = value;
  const root = el(id);
  root.querySelector('.cselect-label').textContent =
    (st.options.find((o) => o.value === value) || {}).label || '…';
  const list = root.querySelector('.cselect-list');
  list.innerHTML = '';
  st.options.forEach((o, i) => {
    const item = document.createElement('div');
    item.className = 'cselect-opt' + (o.value === value ? ' selected' : '');
    item.style.setProperty('--i', i);
    item.textContent = o.label;
    item.title = o.label;
    item.onclick = (e) => {
      e.stopPropagation();
      st.value = o.value;
      root.querySelector('.cselect-label').textContent = o.label;
      list.querySelectorAll('.cselect-opt').forEach((x) => x.classList.remove('selected'));
      item.classList.add('selected');
      closeAllSelects();
      if (st.onChange) st.onChange(o.value);
    };
    list.appendChild(item);
  });
}

function cselectGet(id) { return cselects[id] ? cselects[id].value : ''; }

function closeAllSelects() {
  document.querySelectorAll<HTMLElement>('.cselect.open').forEach((r) => {
    r.classList.remove('open');
    r.querySelector('.cselect-list').classList.add('hidden');
  });
}
document.addEventListener('click', closeAllSelects);

function qualityOptions(current = '') {
  const heights = [...metaCache.video_heights];
  if (current && !heights.includes(current)) heights.push(current);
  const names = { '1440': '2K (1440p)', '2160': '4K (2160p)', '4320': '8K (4320p)' };
  return heights.map((value) => ({
    value,
    label: value ? names[value] || `${value}p` : T('qBest'),
  }));
}

/* ================= Акцентный цвет ================= */
const ACCENT_SWATCHES = ['#bfff00', '#00ff88', '#00e5ff', '#ffaa00', '#ff5da2'];

function hexToRgb(hex) {
  const m = /^#([0-9a-fA-F]{6})$/.exec((hex || '').trim());
  if (!m) return null;
  const n = parseInt(m[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function applyAccent(hex) {
  const rgb = hexToRgb(hex);
  if (!rgb) return false;
  state.accent = '#' + hex.trim().slice(1).toLowerCase();
  document.documentElement.style.setProperty('--lime', state.accent);
  document.documentElement.style.setProperty('--lime-dim', `rgba(${rgb[0]}, ${rgb[1]}, ${rgb[2]}, 0.35)`);
  const prev = el('accent-prev');
  if (prev) prev.style.background = state.accent;
  const inp = el('set-accent');
  if (inp && document.activeElement !== inp) inp.value = state.accent;
  document.querySelectorAll<HTMLElement>('.swatch').forEach((s) => {
    s.classList.toggle('current', s.dataset.color.toLowerCase() === state.accent);
  });
  return true;
}

function buildSwatches() {
  const box = el('accent-swatches');
  box.innerHTML = '';
  ACCENT_SWATCHES.forEach((c) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'swatch';
    b.dataset.color = c;
    b.style.background = c;
    b.title = c;
    b.onclick = () => applyAccent(c);
    box.appendChild(b);
  });
}

/* ================= API layer ================= */
const api = {
  async req(method: string, path: string, body?: unknown): Promise<any> {
    const res = await fetch(BASE + path, {
      method,
      headers: {
        Authorization: `Bearer ${TOKEN}`,
        ...(body ? { 'Content-Type': 'application/json' } : {}),
      },
      body: body ? JSON.stringify(body) : undefined,
    });
    if (!res.ok) {
      const txt = await res.text().catch(() => '');
      let message = `${method} ${path}: ${res.status} ${txt}`;
      try { message = JSON.parse(txt).error || message; } catch { /* response may be plain text */ }
      const err: Error & { status?: number } = new Error(message);
      err.status = res.status;
      throw err;
    }
    return res.json();
  },
  presets: () => api.req('GET', '/api/presets'),
  convertPresets: () => api.req('GET', '/api/convert/presets'),
  convert: (payload) => api.req('POST', '/api/convert', payload),
  library: (folder = '') => api.req('GET', '/api/library?' + new URLSearchParams({ folder })),
  browse: (path) => api.req('GET', '/api/browse?path=' + encodeURIComponent(path || '')),
  tasks: () => api.req('GET', '/api/tasks'),
  waveform: (input: string, start: number) => api.req('GET', '/api/waveform?' + new URLSearchParams({ path: input, start: String(start) })),
  ranges: (payload) => api.req('POST', '/api/ranges', payload),
  retryTask: (id: number) => api.req('POST', `/api/tasks/${id}/retry`),
  retryHistory: (index: number, entry: unknown) => api.req('POST', `/api/history/${index}/retry`, { entry }),
  download: (payload) => api.req('POST', '/api/downloads', payload),
  validateDownload: (payload) => api.req('POST', '/api/downloads/validate', payload),
  cancel: (id) => api.req('POST', `/api/tasks/${id}/cancel`),
  history: () => api.req('GET', '/api/history'),
  historyDelete: (entry, deleteFile) => api.req('POST', '/api/history/delete', { ...entry, delete_file: deleteFile }),
  historyClear: () => api.req('DELETE', '/api/history'),
  config: () => api.req('GET', '/api/config'),
  saveConfig: (cfg) => api.req('PUT', '/api/config', cfg),
  resetConfig: () => api.req('POST', '/api/config/reset'),
  status: () => api.req('GET', '/api/status'),
  updateDownloader: () => api.req('POST', '/api/tools/yt-dlp', { update: true }),
  meta: () => api.req('GET', '/api/meta'),
  task: (id: number): Promise<TaskSnapshot> => api.req('GET', `/api/tasks/${id}`),
  ffmpegCheck: (path) => api.req('GET', '/api/tools/ffmpeg?path=' + encodeURIComponent(path || '')),
  ffprobeCheck: (path) => api.req('GET', '/api/tools/ffprobe?path=' + encodeURIComponent(path || '')),
  probe: (path) => api.req('GET', '/api/probe?path=' + encodeURIComponent(path)),
  pipelineDryRun: (payload: MediaPipeline) => api.req('POST', '/api/pipeline/dry-run', payload),
  pipelineRun: (payload: MediaPipeline) => api.req('POST', '/api/pipeline/run', payload),
  pipelinePreview: (payload) => api.req('POST', '/api/pipeline/preview', payload),
  mediaPresets: () => api.req('GET', '/api/pipeline/presets'),
  saveMediaPreset: (p) => api.req('POST', '/api/pipeline/presets', p),
  deleteMediaPreset: (id) => api.req('DELETE', `/api/pipeline/presets/${encodeURIComponent(id)}`),
  batch: (payload) => api.req('POST', '/api/batch', payload),
  cancelGroup: (groupId) => api.req('POST', `/api/tasks/group/${encodeURIComponent(groupId)}/cancel`),
  opAspect: (payload) => api.req('POST', '/api/operations/aspect', payload),
  opMux: (payload) => api.req('POST', '/api/operations/mux', payload),
  eventsUrl: (id) => `${BASE}/api/tasks/${id}/events?token=${encodeURIComponent(TOKEN)}`,
  fileUrl: (name) => `${BASE}/api/library/file?name=${encodeURIComponent(name)}&token=${encodeURIComponent(TOKEN)}`,
  mediaUrl: (path) => `${BASE}/api/media/file?path=${encodeURIComponent(path)}&token=${encodeURIComponent(TOKEN)}`,
  thumbUrl: (name) => `${BASE}/api/library/thumb?name=${encodeURIComponent(name)}&token=${encodeURIComponent(TOKEN)}`,
};

/* Mock for `npm run dev`. */
const mockApi: Record<string, any> = {
  _id: 0,
  _tasks: [],
  _listeners: {},
  _mediaPresets: [],
  _history: [{ time: '2026-01-01 10:00:00', type: 'Download', source: 'https://example/v', target: 'video.mp4', status: 'Success' }],
  _config: {
    download_dir: '/tmp/MediaGUI', language: 'ru', video_preset: 'default',
    audio_format: 'mp3', sub_langs: 'ru,en', proxy_mode: 'system', proxy_url: '',
    concurrent_fragments: 4, bg_queue_max: 3, no_mtime: true, windows_filenames: true, use_archive: false,
    accent_color: '#bfff00', download_presets: [], show_home_logo: true,
  },
  _library: [
    { name: 'demo-video.mp4', size: 12345678, mtime: '2026-09-01 12:00:00', is_media: true },
    { name: 'demo-audio.mp3', size: 4567890, mtime: '2026-09-02 12:00:00', is_media: true },
    { name: 'notes.txt', size: 123, mtime: '2026-09-03 12:00:00', is_media: false },
  ],
  _convertPresets: [
    { id: 'standard_mp4', name_en: 'Standard MP4 (H.264 + AAC)', name_ru: 'Стандартный MP4 (H.264 + AAC)', desc_en: 'H.264 video + AAC audio.', desc_ru: 'Видео H.264 + аудио AAC.', ext: 'mp4', suffix: '_mp4', flags: [] },
    { id: 'audio_mp3', name_en: 'Extract Audio MP3', name_ru: 'Извлечь аудио MP3', desc_en: 'Audio only.', desc_ru: 'Только аудио.', ext: 'mp3', suffix: '_audio', flags: [] },
  ],
  _browsePath: '/tmp/MediaGUI',
  async presets() {
    // also expose saved download_presets in mock (persisted via localStorage config)
    let dlPresets = [];
    try {
      const raw = localStorage.getItem('mc_mock_cfg_v1');
      if (raw) {
        const c = JSON.parse(raw);
        if (Array.isArray(c.download_presets)) dlPresets = c.download_presets;
      }
    } catch { /* ignore */ }
    if (!dlPresets.length && this._config.download_presets) dlPresets = this._config.download_presets;
    return {
      video_presets: [
        { id: 'default', name_en: 'Original / Lossless Merge — Best Quality', name_ru: 'Оригинал без пережатия — лучшее качество' },
        { id: 'standard_mp4', name_en: 'Standard MP4 (H.264 + AAC)', name_ru: 'Стандартный MP4 (H.264 + AAC)' },
        { id: 'mkv_av1', name_en: 'Modern MKV (AV1 + Opus/AAC)', name_ru: 'Современный MKV (AV1 + Opus/AAC)' },
      ],
      download_presets: dlPresets,
    };
  },
  async convertPresets() { return { convert_presets: this._convertPresets }; },
  async library(folder = '') {
    return { dir: folder ? `/tmp/MediaGUI/${folder}` : '/tmp/MediaGUI', dirs: folder ? [] : ['Playlist'], files: this._library };
  },
  async browse() {
    return {
      path: this._browsePath, parent: '/tmp',
      dirs: ['subdir'],
      files: this._library.map((f) => ({ ...f })),
    };
  },
  async convert(payload) {
    const task = {
      id: ++this._id, title: 'Convert: ' + payload.input, source: payload.input,
      target: payload.output || (payload.input + '.out'),
      status: 'running', stage: '[Convert] 0.0%', progress: 0,
    };
    this._tasks.unshift(task);
    const timer = setInterval(() => {
      if (task.status === 'cancelled') { clearInterval(timer); (this._listeners[task.id] || []).forEach((cb) => cb({ ...task })); return; }
      task.progress = Math.min(100, task.progress + 9);
      task.stage = `[Convert] ${task.progress.toFixed(1)}%`;
      (this._listeners[task.id] || []).forEach((cb) => cb({ ...task }));
      if (task.progress >= 100) {
        clearInterval(timer);
        task.status = 'done';
        task.stage = 'Completed successfully';
        (this._listeners[task.id] || []).forEach((cb) => cb({ ...task }));
      }
    }, 300);
    return { task_id: task.id, output: task.target };
  },
  async tasks() { return { tasks: this._tasks }; },
  async validateDownload(_payload) { return { ok: true }; },
  async download(payload) {
    const task = {
      id: ++this._id, title: payload.url, source: payload.url,
      status: 'running', stage: '[Download] 0.0%', progress: 0,
    };
    this._tasks.unshift(task);
    const timer = setInterval(() => {
      if (task.status === 'cancelled') { clearInterval(timer); (this._listeners[task.id] || []).forEach((cb) => cb({ ...task })); return; }
      task.progress = Math.min(100, task.progress + 7);
      task.stage = `[Download] ${task.progress.toFixed(1)}%`;
      (this._listeners[task.id] || []).forEach((cb) => cb({ ...task }));
      if (task.progress >= 100) {
        clearInterval(timer);
        task.status = 'done';
        task.stage = 'Completed successfully';
        (this._listeners[task.id] || []).forEach((cb) => cb({ ...task }));
      }
    }, 300);
    return { task_id: task.id };
  },
  async cancel(id) {
    const t = this._tasks.find((x) => x.id === id);
    if (!t) throw new Error('not found');
    t.status = 'cancelled';
    return { ok: true };
  },
  async history() { return { history: this._history }; },
  async historyDelete(entry) {
    this._history = this._history.filter((h) => h.time !== entry.time);
    return { ok: true };
  },
  async historyClear() { this._history = []; return { ok: true }; },
  async config() {
    try {
      const raw = localStorage.getItem('mc_mock_cfg_v1');
      if (raw) {
        const saved = JSON.parse(raw);
        this._config = { ...this._config, ...saved };
      }
    } catch { /* ignore */ }
    return { ...this._config };
  },
  async saveConfig(cfg) {
    this._config = { ...cfg };
    try { localStorage.setItem('mc_mock_cfg_v1', JSON.stringify(this._config)); } catch { /* ignore */ }
    return { ...this._config };
  },
  async resetConfig() {
    this._config = {
    download_dir: '/tmp/MediaGUI', language: 'ru', video_preset: 'default',
      audio_format: 'mp3', sub_langs: 'ru,en', proxy_mode: 'system', proxy_url: '',
      concurrent_fragments: 4, bg_queue_max: 3, no_mtime: true, windows_filenames: true, use_archive: false,
      accent_color: '#bfff00', ffmpeg_path: '', download_presets: [], show_home_logo: true,
    };
    try { localStorage.setItem('mc_mock_cfg_v1', JSON.stringify(this._config)); } catch { /* ignore */ }
    return { ...this._config };
  },
  async meta() {
    return {
      themes: [
        { id: 'cyan', name_en: 'Arch Cyan (Default)', name_ru: 'Arch Cyan (По умолчанию)' },
        { id: 'nord', name_en: 'Nord Blue', name_ru: 'Nord Blue' },
      ],
      browsers: ['chrome', 'firefox'], logo_ascii: ['standard'], logo_protocols: ['kitty', 'iterm2'],
      progress_styles: ['blocks', 'classic'], user_goals: ['editing', 'downloading'],
      thumbnail_format: ['png', 'jpg'], audio_formats: metaCache.audio_formats,
    };
  },
  async task(id) {
    const t = this._tasks.find((x) => x.id === Number(id));
    if (!t) throw new Error('not found');
    return { ...t, log_tail: [t.stage || t.status] };
  },
  async probe(path) { return { path, format:{ format_name:'mp4', duration:'60', duration_sec:60, size:'1000000', bit_rate:'200000', tags:{} }, streams:[{index:0, codec_type:'video', codec_name:'h264', width:1920, height:1080, pix_fmt:'yuv420p'}], chapters:[] }; },
  async pipelineDryRun(payload){ return { commands:[`ffmpeg -y -i ${payload.inputs[0]} -c:v libx264 mock_out.mp4`], count:1 }; },
  async pipelineRun(payload) {
    const { task_id, output } = await this.convert({ input: payload.inputs[0], output: payload.output?.path });
    return { task_ids: [task_id], group_id: 'mock_group', target: output };
  },
  async pipelinePreview(payload){ return { preview_path:'#', command:'mock preview' }; },
  async mediaPresets() { return { presets: this._mediaPresets }; },
  async saveMediaPreset(payload) {
    const preset = { id: `mock_${this._mediaPresets.length + 1}`, ...payload };
    this._mediaPresets.push(preset);
    return { ok: true, preset };
  },
  async deleteMediaPreset(id){ return { ok:true }; },
  async batch(payload) {
    const items = payload.inputs.map(input => ({ input, output: input + '.out.mp4', valid: true }));
    const report = { items, valid_count: items.length, invalid_count: 0 };
    if (payload.dry_run) return report;
    const task_ids = [];
    for (const input of payload.inputs) {
      const task = await this.pipelineRun({ inputs: [input] });
      task_ids.push(...task.task_ids);
    }
    return { task_ids, count: task_ids.length, report };
  },
  async ranges(payload) { return this.pipelineRun({ inputs: [payload.input] }); },
  async waveform() { return Array.from({ length: 80 }, (_, index) => Math.abs(Math.sin(index / 5) * Math.cos(index / 11))); },
  async retryTask(id) {
    const task = await this.task(id);
    return { task_ids: [(await this.download({ url: task.source })).task_id] };
  },
  async retryHistory(_index, entry) {
    return { task_ids: [(await this.download({ url: entry.source })).task_id] };
  },
  async ffmpegCheck(path) {
    if (path && path.includes('bad')) return { configured: path, resolved: path, found: false, error: 'mock: file not found' };
    return { configured: path || '', resolved: 'ffmpeg', found: true, version: 'mock ffmpeg 7.x' };
  },
  async ffprobeCheck(path){ return { configured:path||'', resolved:'ffprobe', found:true, version:'mock ffprobe 7.x'}; },
  async updateDownloader() { return { path: '/usr/bin/yt-dlp' }; },
  async status() {
    return {
      ok: true, version: 'mock',
      dependencies: [
        { name: 'yt-dlp', available: true, required: true },
        { name: 'ffmpeg', available: true, required: true },
        { name: 'deno', available: false, required: false },
      ],
    };
  },
  eventsUrl: (id) => `mock:${id}`,
  fileUrl: (name) => '#',
  mediaUrl: (path) => '#',
  thumbUrl: (name) => null,
};
if (MOCK) {
  mockApi.subscribe = (id, cb) => {
    (mockApi._listeners[id] = mockApi._listeners[id] || []).push(cb);
  };
}

const backend = (MOCK ? mockApi : api) as typeof api & { subscribe?: (id: number, callback: (task: any) => void) => void };

function interfaceIcon(name: string) {
  const namespace = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(namespace, 'svg');
  svg.classList.add('ic');
  svg.setAttribute('aria-hidden', 'true');
  const symbol = document.createElementNS(namespace, 'use');
  symbol.setAttribute('href', `#i-${name}`);
  svg.appendChild(symbol);
  return svg;
}

function browseLabel(name: string, icon: string) {
  const label = document.createElement('span');
  label.className = 'browse-label';
  const caption = document.createElement('span');
  caption.textContent = name;
  label.append(interfaceIcon(icon), caption);
  return label;
}

/* ================= Виды (только горячие клавиши) ================= */
let currentView = 'home';

function showView(name) {
   currentView = name;
   updateAppNavigation();
   document.querySelectorAll<HTMLElement>('.view').forEach((p) => {
     const show = p.id === `view-${name}`;
     p.classList.toggle('hidden', !show);
     if (show) {
       p.classList.remove('page-enter');
       void p.offsetWidth;
       p.classList.add('page-enter');
     }
   });
    if (name === 'home') renderSlots();
    if (name === 'queue') void refreshTaskQueue(true);
    if (name === 'library') loadLibrary();
    if (name === 'convert') { loadConvertPresets(); loadBrowse(currentBrowsePath); }
    if (name === 'settings') loadSettings();
    if (name === 'doctor') loadDoctor();
    if (name === 'presets') { void loadVideoPresets(); renderPresetsList(); }
    if (name === 'workspace') { wsLoadBrowse(''); wsRenderTagPalette(); wsRenderOps(); void wsRefreshQueue(); }
}

/* ================= Пресеты загрузок (Ctrl+Shift+I, шестерёнка) ================= */
function syncDlAudioMode() {
  const audioOnly = !!el('dl-audio-only')?.checked;
  const vg = el('dl-video-group');
  const ag = el('dl-audio-group');
  if (vg) vg.classList.toggle('hidden', audioOnly);
  if (ag) ag.classList.toggle('hidden', !audioOnly);
}

function collectDlFields() {
  const audioOnly = !!el('dl-audio-only')?.checked;
  const base: Record<string, any> = {};
  if (el('timerange').value.trim()) base.download_section = el('timerange').value.trim();
  if (el('subs').checked) { base.subs_enabled = true; base.embed_subs = !audioOnly; }
  if (el('sponsor').checked) base.sponsorblock = 'remove';
  base.embed_metadata = el('emb-meta').checked;
  base.embed_thumbnail = el('emb-thumb').checked;
  if (audioOnly) {
    base.audio_only = true;
    base.audio_format = cselectGet('dl-audio-format') || 'mp3';
    base.audio_quality = cselectGet('dl-audio-quality') || '0';
    // video fields are irrelevant when audio_only, but keep quality out
    return base;
  }
  base.video_preset = cselectGet('preset') || 'default';
  if (cselectGet('quality')) base.quality = cselectGet('quality');
  const vcodec = cselectGet('dl-vcodec');
  if (vcodec && vcodec !== 'auto') base.vcodec = vcodec;
  else if (vcodec === 'auto') base.vcodec = 'auto';
  const fps = cselectGet('dl-fps');
  if (fps) base.fps_limit = fps;
  return base;
}

// Полноценный редактор пресета — повторяет консольный ScreenManualPresetConfig
let editingPresetId = null;

function showPresetPane(name) {
  document.querySelectorAll<HTMLElement>('#preset-tabs .settab').forEach((b) => b.classList.toggle('active', b.dataset.presetPane === name));
  document.querySelectorAll<HTMLElement>('#preset-editor .setpane').forEach((p) => {
    const show = p.id === `preset-pane-${name}`;
    p.classList.toggle('hidden', !show);
    if (show) { p.classList.remove('page-enter'); void p.offsetWidth; p.classList.add('page-enter'); }
  });
}

function syncPresetEditorConditionalRows() {
  const cm = cselectGet('preset-cookies-mode');
  const prow = el('row-preset-cookies-browser');
  const frow = el('row-preset-cookies-file');
  if (prow) prow.classList.toggle('hidden', cm !== 'browser');
  if (frow) frow.classList.toggle('hidden', cm !== 'file');
  const pm = cselectGet('preset-proxy-mode');
  const prow2 = el('row-preset-proxy-url');
  if (prow2) prow2.classList.toggle('hidden', pm !== 'custom');
}

function presetVcodecOptions() {
  return [
    { value: 'auto', label: 'Auto' },
    { value: 'av1', label: 'AV1 (av01)' },
    { value: 'vp9', label: 'VP9' },
    { value: 'h264', label: 'H.264 (avc1)' },
  ];
}
function presetFpsOptions() {
  return [
    { value: '', label: 'Max' },
    { value: '60', label: '60 FPS' },
    { value: '30', label: '30 FPS' },
  ];
}
function presetAudioQualityOptions() {
  return [
    { value: '0', label: 'Best (0)' },
    { value: '2', label: 'High (2)' },
    { value: '5', label: 'Medium (5)' },
    { value: '9', label: 'Small (9)' },
  ];
}
function presetSponsorOptions() {
  return [
    { value: 'off', label: 'Off' },
    { value: 'remove', label: 'Remove' },
    { value: 'mark', label: 'Mark' },
  ];
}
function presetCookiesModeOptions() {
  return [
    { value: 'default', label: 'Default (global)' },
    { value: 'none', label: T('ckNone') },
    { value: 'browser', label: T('ckBrowser') },
    { value: 'file', label: T('ckFile') },
  ];
}
function presetProxyModeOptions() {
  return [
    { value: 'default', label: 'Default (global)' },
    { value: 'none', label: 'Direct' },
    { value: 'custom', label: 'Custom' },
  ];
}

function populatePresetEditor(preset) {
  const f = (preset && preset.fields) ? preset.fields : {};
  const defaults = {
    quality: '', video_preset: 'default', vcodec: 'auto', fps_limit: '', audio_only: false, audio_format: 'mp3', audio_quality: '0',
    download_section: '', output_template: '', windows_filenames: true, restrict_filenames: false, no_mtime: true, use_archive: false, force_overwrite: false,
    subs_enabled: false, sub_langs: 'ru,en', auto_subs: false, embed_subs: false, embed_metadata: true, embed_thumbnail: true, embed_chapters: true, split_chapters: false, write_extra: false, sponsorblock: 'off',
    http_chunk_size: '', concurrent_fragments: '4', retries: '10', ratelimit: '', geobypass: false, live_start: false, video_password: '',
    cookies_mode: 'default', cookies_browser: '', cookies_file: '', proxy_mode: 'default', proxy_url: '',
  };
  const get = (k) => (f[k] !== undefined ? f[k] : defaults[k]);
  el('preset-editor-name').value = preset ? (preset.name || '') : `Preset ${savedPresetsCache.length + 1}`;
  const quality = String(get('quality') || '');
  cselectSet('preset-quality', qualityOptions(quality), quality);
  el('preset-section').value = get('download_section') || '';
  el('preset-template').value = get('output_template') || '';
  el('preset-win-names').checked = !!get('windows_filenames');
  el('preset-restrict').checked = !!get('restrict_filenames');
  el('preset-no-mtime').checked = !!get('no_mtime');
  el('preset-use-archive').checked = !!get('use_archive');
  el('preset-force-overwrite').checked = !!get('force_overwrite');
  // video & codecs
  const vpOpts = videoPresetsCache.length ? videoPresetsCache.map((p) => ({ value: p.id, label: presetLabel(p) })) : [{ value: 'default', label: 'default' }];
  cselectSet('preset-video-preset', vpOpts, get('video_preset') || 'default');
  cselectSet('preset-vcodec', presetVcodecOptions(), get('vcodec') || 'auto');
  cselectSet('preset-fps', presetFpsOptions(), String(get('fps_limit') || ''));
  el('preset-audio-only').checked = !!get('audio_only');
  cselectSet('preset-audio-format', metaCache.audio_formats.map((v) => ({ value: v, label: v })), get('audio_format') || 'mp3');
  cselectSet('preset-audio-quality', presetAudioQualityOptions(), String(get('audio_quality') || '0'));
  // subs
  el('preset-subs-enabled').checked = !!get('subs_enabled');
  el('preset-sub-langs').value = get('sub_langs') || 'ru,en';
  el('preset-auto-subs').checked = !!get('auto_subs');
  el('preset-embed-subs').checked = !!get('embed_subs');
  el('preset-embed-metadata').checked = get('embed_metadata') !== false;
  el('preset-embed-thumb').checked = get('embed_thumbnail') !== false;
  el('preset-embed-chapters').checked = get('embed_chapters') !== false;
  el('preset-split-chapters').checked = !!get('split_chapters');
  el('preset-write-extra').checked = !!get('write_extra');
  cselectSet('preset-sponsorblock', presetSponsorOptions(), get('sponsorblock') || 'off');
  // net
  cselectSet('preset-frags', ['2','4','8','16'].map((v) => ({ value: v, label: v })), String(get('concurrent_fragments') || '4'));
  cselectSet('preset-retries', ['5','10','20','infinite'].map((v) => ({ value: v, label: v })), String(get('retries') || '10'));
  el('preset-chunk-size').value = get('http_chunk_size') || '';
  el('preset-ratelimit').value = get('ratelimit') || '';
  el('preset-geobypass').checked = !!get('geobypass');
  el('preset-live-start').checked = !!get('live_start');
  el('preset-video-password').value = get('video_password') || '';
  // auth
  cselectSet('preset-cookies-mode', presetCookiesModeOptions(), get('cookies_mode') || 'default');
  cselectSet('preset-cookies-browser', (metaCache.browsers || ['chrome']).map((v) => ({ value: v, label: v })), get('cookies_browser') || 'chrome');
  el('preset-cookies-file').value = get('cookies_file') || '';
  cselectSet('preset-proxy-mode', presetProxyModeOptions(), get('proxy_mode') || 'default');
  el('preset-proxy-url').value = get('proxy_url') || '';
  syncPresetEditorConditionalRows();
  showPresetPane('gen');
}

function collectPresetEditorFields() {
  const f: Record<string, any> = {};
  const q = cselectGet('preset-quality'); if (q !== '') f.quality = q; else f.quality = '';
  f.download_section = el('preset-section').value.trim();
  f.output_template = el('preset-template').value.trim();
  f.windows_filenames = el('preset-win-names').checked;
  f.restrict_filenames = el('preset-restrict').checked;
  f.no_mtime = el('preset-no-mtime').checked;
  f.use_archive = el('preset-use-archive').checked;
  f.force_overwrite = el('preset-force-overwrite').checked;
  f.video_preset = cselectGet('preset-video-preset') || 'default';
  f.vcodec = cselectGet('preset-vcodec') || 'auto';
  f.fps_limit = cselectGet('preset-fps') || '';
  f.audio_only = el('preset-audio-only').checked;
  f.audio_format = cselectGet('preset-audio-format') || 'mp3';
  f.audio_quality = cselectGet('preset-audio-quality') || '0';
  f.subs_enabled = el('preset-subs-enabled').checked;
  f.sub_langs = el('preset-sub-langs').value.trim() || 'ru,en';
  f.auto_subs = el('preset-auto-subs').checked;
  f.embed_subs = el('preset-embed-subs').checked;
  f.embed_metadata = el('preset-embed-metadata').checked;
  f.embed_thumbnail = el('preset-embed-thumb').checked;
  f.embed_chapters = el('preset-embed-chapters').checked;
  f.split_chapters = el('preset-split-chapters').checked;
  f.write_extra = el('preset-write-extra').checked;
  f.sponsorblock = cselectGet('preset-sponsorblock') || 'off';
  f.concurrent_fragments = cselectGet('preset-frags') || '4';
  f.retries = cselectGet('preset-retries') || '10';
  f.http_chunk_size = el('preset-chunk-size').value.trim();
  f.ratelimit = el('preset-ratelimit').value.trim();
  f.geobypass = el('preset-geobypass').checked;
  f.live_start = el('preset-live-start').checked;
  f.video_password = el('preset-video-password').value.trim();
  f.cookies_mode = cselectGet('preset-cookies-mode') || 'default';
  f.cookies_browser = cselectGet('preset-cookies-browser') || '';
  f.cookies_file = el('preset-cookies-file').value.trim();
  f.proxy_mode = cselectGet('preset-proxy-mode') || 'default';
  f.proxy_url = el('preset-proxy-url').value.trim();
  return f;
}

function openPresetEditor(preset) {
  editingPresetId = preset ? preset.id : null;
  if (!videoPresetsCache.length) { void loadVideoPresets().then(() => populatePresetEditor(preset || { fields: collectDlFields(), name: '' })); }
  else populatePresetEditor(preset || { fields: collectDlFields(), name: '' });
  el('preset-editor-title').textContent = preset ? preset.name : T('presetEditorTitle');
  el('preset-editor').classList.remove('hidden');
}

function closePresetEditor() {
  el('preset-editor').classList.add('hidden');
  editingPresetId = null;
}

async function savePresetEditor() {
  const name = el('preset-editor-name').value.trim();
  if (!name) { toast(T('presetNamePrompt'), true); return; }
  const fields = collectPresetEditorFields();
  try {
    const cfg = await backend.config();
    cfg.download_presets = cfg.download_presets || [];
    if (editingPresetId) {
      const idx = cfg.download_presets.findIndex((p) => p.id === editingPresetId);
      if (idx >= 0) cfg.download_presets[idx] = { id: editingPresetId, name, fields };
      else cfg.download_presets.push({ id: editingPresetId, name, fields });
    } else {
      const preset = { id: `preset_${Date.now()}`, name, fields };
      cfg.download_presets.push(preset);
      editingPresetId = preset.id;
    }
    await backend.saveConfig(cfg);
    savedPresetsCache = cfg.download_presets;
    refreshSavedPresetSelect();
    if (editingPresetId) {
      if (cselects['dl-saved-preset']) cselectSet('dl-saved-preset',
        [{ value: '', label: T('dlManual') }].concat(savedPresetsCache.map((p) => ({ value: p.id, label: p.name }))),
        editingPresetId);
      updateDlPresetDesc();
    }
    renderPresetsList();
    closePresetEditor();
    toast(T('presetCreated'));
  } catch (e) { toast(`${T('tPresetFail')} ${e.message}`, true); }
}

async function saveCurrentDlAsPreset() {
  // Открываем полноценный редактор с текущими настройками шестерёнки как начальными
  openPresetEditor({ id: null, name: `Preset ${savedPresetsCache.length + 1}`, fields: collectDlFields() });
}

function renderPresetsList() {
  const box = el('presets-list');
  if (!box) return;
  if (!savedPresetsCache.length) {
    box.innerHTML = `<div class="muted small">${T('presetEmpty')}</div>`;
    return;
  }
  box.innerHTML = '';
  savedPresetsCache.forEach((p, i) => {
    const row = document.createElement('div');
    row.className = 'hrow';
    row.style.setProperty('--i', String(i));
    const info = document.createElement('div');
    info.style.minWidth = '0';
    const b = document.createElement('b');
    b.textContent = p.name;
    const sub = document.createElement('div');
    sub.className = 'muted small';
    const f = p.fields || {};
    const parts = [];
    if (f.video_preset) parts.push(f.video_preset);
    if (f.quality) parts.push(f.quality + 'p');
    if (f.download_section) parts.push(f.download_section);
    if (f.vcodec && f.vcodec !== 'auto') parts.push(f.vcodec);
    if (f.audio_only) parts.push('audio:' + (f.audio_format || 'mp3'));
    if (f.sponsorblock && f.sponsorblock !== 'off') parts.push('sponsor:' + f.sponsorblock);
    sub.textContent = parts.join(' • ') || p.id;
    info.appendChild(b);
    info.appendChild(sub);
    const btns = document.createElement('div');
    btns.className = 'row';
    const btnEdit = document.createElement('button');
    btnEdit.className = 'btn small';
    btnEdit.textContent = T('presetEdit');
    btnEdit.onclick = () => openPresetEditor(p);
    const btnUse = document.createElement('button');
    btnUse.className = 'btn small';
    btnUse.textContent = T('presetUse');
    btnUse.onclick = () => {
      cselectSet('dl-saved-preset', [{ value: '', label: T('dlManual') }].concat(savedPresetsCache.map((x) => ({ value: x.id, label: x.name }))), p.id);
      updateDlPresetDesc();
      showView('home');
      el('dlpanel').classList.remove('hidden');
      toast(p.name);
    };
    const btnDel = document.createElement('button');
    btnDel.className = 'btn small danger';
    btnDel.textContent = T('presetDelete');
    btnDel.onclick = async () => {
      if (!confirm(`${T('presetDeleteConfirm')}\n${p.name}`)) return;
      try {
        const cfg = await backend.config();
        cfg.download_presets = (cfg.download_presets || []).filter((x) => x.id !== p.id);
        await backend.saveConfig(cfg);
        savedPresetsCache = cfg.download_presets || [];
        refreshSavedPresetSelect();
        renderPresetsList();
        toast(T('presetDeleted'));
      } catch (e) { toast(`${T('tErr')}: ${e.message}`, true); }
    };
    btns.appendChild(btnEdit);
    btns.appendChild(btnUse);
    btns.appendChild(btnDel);
    row.appendChild(info);
    row.appendChild(btns);
    box.appendChild(row);
  });
}

/* ================= Полоса по краям экрана ================= */
function edgeFlash() {
  const d = document.createElement('div');
  d.className = 'edge-run';
  d.innerHTML = '<svg preserveAspectRatio="none" viewBox="0 0 100 100"><rect x="1" y="1" width="98" height="98" pathLength="1"/></svg>';
  document.body.appendChild(d);
  setTimeout(() => d.remove(), 1200);
}

/* ================= Слоты загрузок + группы ================= */
let slots = [];   // {key,url,fields,status,taskId,groupId,createdAt,title,stage,progress}
let groups = [];  // {id,name,createdAt}
let groupSeq = 0;
let slotSeq = 0;
const selected = new Set();
const TERMINAL = ['done', 'failed', 'cancelled', 'interrupted'];
const isTerminalSlot = (s) => TERMINAL.includes(s.status);

function persistUI() {
  try {
    const term = slots.filter(isTerminalSlot).slice(0, 30);
    const live = slots.filter((s) => !isTerminalSlot(s));
    localStorage.setItem('mc_ui_v1', JSON.stringify({ slots: [...live, ...term], groups, groupSeq, slotSeq }));
  } catch { /* приватный режим — просто не сохраняем */ }
}

function restoreUI() {
  try {
    const raw = localStorage.getItem('mc_ui_v1');
    if (!raw) return;
    const data = JSON.parse(raw);
    slots = Array.isArray(data.slots) ? data.slots : [];
    groups = Array.isArray(data.groups) ? data.groups : [];
    groupSeq = data.groupSeq || groups.length;
    slotSeq = data.slotSeq || slots.length;
    // Задачи прошлого запуска мертвы вместе с демоном — помечаем честно.
    // Развёрнутые логи закрываем: контент подтянется заново при клике.
    slots.forEach((s) => {
      if (s.status === 'active') { s.status = 'interrupted'; s.stage = T('statusInterrupted'); s.progress = 0; }
      s.open = false;
    });
    // Чистим ссылки на удалённые группы.
    const gids = new Set(groups.map((g) => g.id));
    slots.forEach((s) => { if (s.groupId && !gids.has(s.groupId)) s.groupId = null; });
  } catch { slots = []; groups = []; }
}

function groupName(g) { return g.name; }
function groupOf(slot) { return groups.find((g) => g.id === slot.groupId) || null; }

/* Планировщик: вне групп — сразу, внутри группы — строго по очереди. */
function pumpQueue() {
  slots.filter((s) => s.status === 'waiting' && !s.groupId).forEach((s) => { void startSlot(s); });
  groups.forEach((g) => {
    const members = slots.filter((s) => s.groupId === g.id);
    if (members.some((s) => s.status === 'active')) return;
    const next = members.filter((s) => s.status === 'waiting').sort((a, b) => a.createdAt - b.createdAt)[0];
    if (next) void startSlot(next);
  });
}

async function startSlot(slot) {
  if (slot.status !== 'waiting') return;
  slot.status = 'active';
  slot.stage = T('queued');
  slot.progress = 0;
  paintSlot(slot);
  persistUI();
  try {
    const { task_id } = await backend.download({
      url: slot.url, fields: slot.fields, ...slot.downloadOptions,
    });
    slot.taskId = task_id;
    // Слот могли удалить/расформировать, пока шёл запрос, — проверяем.
    if (!slots.includes(slot)) return;
    persistUI();
    paintSlot(slot);
    subscribeSlot(slot);
  } catch (e) {
    if (!slots.includes(slot)) return;
    slot.status = 'failed';
    slot.stage = `${T('tErr')}: ${e.message}`;
    renderSlots();
    persistUI();
    pumpQueue();
  }
}

/* Опрос задачи до терминального статуса. Переживает transient-сбои сети
   (бюджет последовательных ошибок), а пропавшую задачу (404) и молчание
   демона фиксирует честно — вместо вечного зависания слота. */
function pollTaskUntilTerminal(taskId, onSnap) {
  let fails = 0;
  const timer = setInterval(async () => {
    let snap;
    try {
      snap = await backend.req('GET', `/api/tasks/${taskId}`);
    } catch (e) {
      if (e && e.status === 404) {
        clearInterval(timer);
        onSnap({ status: 'failed', stage: T('taskLost'), progress: 0 });
        return;
      }
      fails += 1;
      if (fails >= 30) {
        clearInterval(timer);
        onSnap({ status: 'failed', stage: T('taskLost'), progress: 0 });
      }
      return;
    }
    fails = 0;
    onSnap(snap);
    if (TERMINAL.includes(snap.status)) clearInterval(timer);
  }, 1000);
  return () => clearInterval(timer);
}

function stopSlotLive(slot) {
  if (slot._stopLive) {
    try { slot._stopLive(); } catch { /* ignore */ }
    slot._stopLive = null;
  }
}

function subscribeSlot(slot) {
  slot._lastSnapAt = Date.now();
  const onSnap = (snap) => {
    if (!slots.includes(slot)) { stopSlotLive(slot); return; }
    slot._lastSnapAt = Date.now();
    slot.title = snap.title && snap.title !== 'Download' ? snap.title : (snap.source || slot.url);
    slot.stage = snap.stage || snap.status;
    slot.progress = snap.progress || 0;
    if (TERMINAL.includes(snap.status)) {
      slot.status = snap.status;
      stopSlotLive(slot);
      trimTerminal();
      renderSlots();
      persistUI();
      pumpQueue();
    } else {
      slot.status = 'active';
      paintSlot(slot);
    }
  };
  if (MOCK) {
    mockApi.subscribe(slot.taskId, onSnap);
    return;
  }
  stopSlotLive(slot);
  const stops = [];
  const es = new EventSource(backend.eventsUrl(slot.taskId));
  es.onmessage = (ev) => {
    try {
      const snap = JSON.parse(ev.data);
      onSnap(snap);
      if (TERMINAL.includes(snap.status)) es.close();
    } catch { /* keep-alive */ }
  };
  es.onerror = () => {
    es.close();
    // SSE оборвался до терминального статуса — добираем опросом.
    stops.push(pollTaskUntilTerminal(slot.taskId, onSnap));
  };
  stops.push(() => { try { es.close(); } catch { /* ignore */ } });
  // Сторож тишины: соединение может молча зависнуть без error —
  // тогда дёргаем API сами, слот не бросаем.
  const watch = setInterval(async () => {
    if (!slots.includes(slot) || isTerminalSlot(slot)) { stopSlotLive(slot); return; }
    if (Date.now() - (slot._lastSnapAt || 0) < 20000) return;
    try {
      onSnap(await backend.req('GET', `/api/tasks/${slot.taskId}`));
    } catch (e) {
      if (e && e.status === 404) {
        onSnap({ status: 'failed', stage: T('taskLost'), progress: 0 });
      }
      // transient — ждём следующий тик, слот не бросаем
    }
  }, 5000);
  stops.push(() => clearInterval(watch));
  slot._stopLive = () => { stops.forEach((fn) => { try { fn(); } catch { /* ignore */ } }); };
}

function trimTerminal() {
  const term = slots.filter(isTerminalSlot);
  if (term.length > 30) {
    const drop = new Set(term.slice(30).map((s) => s.key));
    slots = slots.filter((s) => !drop.has(s.key));
  }
}

function createDownloadSlot(url, fields, downloadOptions = {}) {
  const slot = {
    key: `s${Date.now()}_${slotSeq++}`,
    url, fields, downloadOptions,
    status: 'waiting',
    taskId: null,
    groupId: null,
    createdAt: Date.now(),
    title: url,
    stage: T('queued'),
    progress: 0,
  };
  slots.unshift(slot);
  return slot;
}

async function startDownload() {
  const draft: string = el('url').value;
  const urls = [...new Set(draft.trim().split(/\s+/).filter(Boolean))];
  if (urls.length === 0) return;
  const button = el('btn-dl-start');
  if (button.disabled) return;
  const savedId = cselectGet('dl-saved-preset');
  const preset = savedPresetsCache.find((entry) => entry.id === savedId);
  const baseFields = preset?.fields ? { ...preset.fields } : collectDlFields();
  const kind = el('dl-kind').value;
  if (kind === 'audio' && !baseFields.audio_only) {
    baseFields.audio_only = true;
    baseFields.audio_format = cselectGet('dl-audio-format') || settingsCache?.audio_format || 'mp3';
    baseFields.audio_quality = cselectGet('dl-audio-quality') || '0';
    baseFields.embed_subs = false;
  }
  const downloadOptions = {
    is_playlist: el('dl-playlist').checked,
    out_dir: el('dl-output-dir').value.trim(),
    thumbnail: ['png', 'jpg', 'webp'].includes(kind) ? kind : '',
  };

  button.disabled = true;
  try {
    const overrideText = el('dl-overrides').value.trim();
    const overrides = overrideText ? JSON.parse(overrideText) : {};
    if (!overrides || Array.isArray(overrides) || typeof overrides !== 'object') {
      throw new Error(T('invalidOverrides'));
    }
    const fields = { ...baseFields, ...overrides };
    for (const url of urls) {
      const parsed = new URL(url);
      if (!['http:', 'https:'].includes(parsed.protocol)) {
        throw new Error(`${T('invalidDownloadLink')} ${url}`);
      }
      await backend.validateDownload({ url, fields, ...downloadOptions });
    }
    if (el('url').value === draft) el('url').value = '';
    el('download-filter').value = 'all';
    urls.forEach((url) => createDownloadSlot(url, { ...fields }, downloadOptions));
    renderSlots();
    persistUI();
    pumpQueue();
  } catch (error) {
    toast(error instanceof TypeError ? T('invalidDownloadLink') : error.message, true);
  } finally {
    button.disabled = false;
  }
}

/* ---------- Рендер слотов ---------- */
const logTimers: Record<string, any> = {};

function stopAllLogPolls() {
  Object.keys(logTimers).forEach((k) => { clearInterval(logTimers[k]); delete logTimers[k]; });
}

async function fetchSlotLogs(slot) {
  const div = el(`slot-${slot.key}`);
  const pre = div && div.querySelector('.slot-log');
  if (!pre) return;
  if (slot.status === 'waiting' || !slot.taskId) {
    pre.textContent = T('logWaiting');
    return;
  }
  try {
    const snap = await backend.task(slot.taskId);
    const lines = snap.log_tail || [];
    pre.textContent = lines.length ? lines.join('\n') : T('logEmpty');
    pre.scrollTop = pre.scrollHeight;
  } catch (e) {
    pre.textContent = `${T('tErr')}: ${e.message}`;
  }
}

function syncLogPolls() {
  stopAllLogPolls();
  slots.forEach((s) => {
    if (!s.open) return;
    void fetchSlotLogs(s);
    if (s.status === 'active' && s.taskId) {
      logTimers[s.key] = setInterval(() => { void fetchSlotLogs(s); }, 1000);
    }
  });
}

/* ---------- Логи на весь экран (двойной клик/тап) ---------- */
let logViewerSlot = null;
let logViewerTimer = null;

async function refreshLogViewer() {
  const body = el('logviewer-body');
  const s = logViewerSlot;
  if (!s || !slots.includes(s)) return;
  el('logviewer-title').textContent = s.title || s.url;
  const live = s.status === 'active';
  el('logviewer-dot').classList.toggle('hidden', !live);
  if (s.status === 'waiting' || !s.taskId) {
    body.textContent = T('logWaiting');
    return;
  }
  try {
    const snap = await backend.task(s.taskId);
    if (logViewerSlot !== s) return;
    const lines = snap.log_tail || [];
    body.textContent = lines.length ? lines.join('\n') : T('logEmpty');
    body.scrollTop = body.scrollHeight;
  } catch (e) {
    body.textContent = `${T('tErr')}: ${e.message}`;
  }
}

function openLogViewer(slot) {
  closeLogViewer();
  logViewerSlot = slot;
  el('logviewer').classList.remove('hidden');
  void refreshLogViewer();
  if (slot.status === 'active' && slot.taskId) {
    logViewerTimer = setInterval(() => {
      if (!logViewerSlot || !slots.includes(logViewerSlot)) {
        closeLogViewer();
        return;
      }
      void refreshLogViewer();
      if (logViewerSlot.status !== 'active') {
        clearInterval(logViewerTimer);
        logViewerTimer = null;
      }
    }, 1000);
  }
}

function closeLogViewer() {
  if (logViewerTimer) {
    clearInterval(logViewerTimer);
    logViewerTimer = null;
  }
  logViewerSlot = null;
  el('logviewer').classList.add('hidden');
}

// Одинарный клик — инлайн-разворот, двойной (два клика <260мс) — весь экран.
let slotClickTimer = null;
function handleSlotMainClick(slot, div) {
  if (slotClickTimer) {
    clearTimeout(slotClickTimer);
    slotClickTimer = null;
    openLogViewer(slot);
    return;
  }
  slotClickTimer = setTimeout(() => {
    slotClickTimer = null;
    slot.open = !slot.open;
    div.classList.toggle('open', slot.open);
    if (slot.open) {
      void fetchSlotLogs(slot);
      if (slot.status === 'active' && slot.taskId && !logTimers[slot.key]) {
        logTimers[slot.key] = setInterval(() => { void fetchSlotLogs(slot); }, 1000);
      }
    } else if (logTimers[slot.key]) {
      clearInterval(logTimers[slot.key]);
      delete logTimers[slot.key];
    }
  }, 260);
}

function slotCard(slot, idx) {
  const div = document.createElement('div');
  div.className = 'dl-card slot' + (slot.status === 'active' ? ' active' : '') +
    (slot.status === 'failed' ? ' failed' : '') + (slot.status === 'waiting' ? ' waiting' : '') +
    (slot.open ? ' open' : '');
  div.id = `slot-${slot.key}`;
  div.style.setProperty('--i', idx);

  const main = document.createElement('button');
  main.type = 'button';
  main.className = 'slot-main';
  main.setAttribute('aria-expanded', String(!!slot.open));
  main.title = slot.url;
  main.onclick = () => handleSlotMainClick(slot, div);

  const title = document.createElement('span');
  title.className = 'dl-title';
  title.textContent = slot.title || slot.url;
  title.title = slot.url;
  main.appendChild(title);

  const stage = document.createElement('span');
  stage.className = 'dl-stage';
  main.appendChild(stage);
  div.appendChild(main);

  const bar = document.createElement('progress');
  bar.max = 100;
  bar.value = slot.progress || 0;
  div.appendChild(bar);

  const meta = document.createElement('div');
  meta.className = 'dl-meta';
  meta.innerHTML = '<span class="st"></span><span class="pc"></span>';
  div.appendChild(meta);

  const foot = document.createElement('div');
  foot.className = 'slot-foot';
  const act = document.createElement('button');
  act.className = 'btn small slot-action';
  act.onclick = async () => {
    if (slot.status === 'active') {
      act.disabled = true;
      try { await backend.cancel(slot.taskId); } catch (error) { toast(error.message, true); }
      if (act.isConnected) act.disabled = false;
      return;
    }
    stopSlotLive(slot);
    slots = slots.filter((entry) => entry !== slot);
    selected.delete(slot.key);
    renderSlots();
    persistUI();
    pumpQueue();
  };
  foot.appendChild(act);
  if (['failed', 'cancelled', 'interrupted'].includes(slot.status)) {
    foot.appendChild(taskButton(T('retryTask'), () => {
      slot.taskId = null;
      slot.status = 'waiting';
      slot.stage = T('queued');
      slot.progress = 0;
      el('download-filter').value = 'all';
      renderSlots();
      persistUI();
      pumpQueue();
    }));
  }
  const sp = document.createElement('span');
  sp.className = 'spacer';
  foot.appendChild(sp);
  const g = groupOf(slot);
  if (g) {
    const tag = document.createElement('span');
    tag.className = 'gtag';
    tag.textContent = groupName(g);
    tag.title = groupName(g);
    foot.appendChild(tag);
  }
  if (!isTerminalSlot(slot)) {
    const sel = document.createElement('button');
    sel.type = 'button';
    sel.className = 'selbox' + (selected.has(slot.key) ? ' on' : '');
    sel.title = T('groupBtn');
    sel.onclick = () => {
      if (selected.has(slot.key)) selected.delete(slot.key);
      else selected.add(slot.key);
      renderSlots();
    };
    foot.appendChild(sel);
  }
  div.appendChild(foot);
  const logwrap = document.createElement('div');
  logwrap.className = 'slot-logwrap';
  const logpre = document.createElement('pre');
  logpre.className = 'slot-log';
  logwrap.appendChild(logpre);
  div.appendChild(logwrap);
  paintSlotInto(slot, div);
  return div;
}

function paintSlotInto(slot, div) {
  div.classList.toggle('waiting', slot.status === 'waiting');
  div.classList.toggle('active', slot.status === 'active');
  div.querySelector('.dl-title').textContent = slot.title || slot.url;
  const stageEl = div.querySelector('.dl-stage');
  stageEl.innerHTML = '';
  if (slot.status === 'active') {
    const dot = document.createElement('span');
    dot.className = 'livedot';
    stageEl.appendChild(dot);
  }
  stageEl.appendChild(document.createTextNode(slot.stage || slot.status));
  div.querySelector('progress').value = slot.progress || 0;
  const st = div.querySelector('.st');
  if (st) st.textContent = taskStatus(slot.status);
  const action: HTMLButtonElement = div.querySelector('.slot-action');
  action.textContent = slot.status === 'active' ? T('cancel') : T('removeSlot');
  action.disabled = slot.status === 'active' && slot.taskId == null;
  div.querySelector('.pc').textContent = `${(slot.progress || 0).toFixed(1)}%`;
}

function paintSlot(slot) {
  const div = el(`slot-${slot.key}`);
  if (div) paintSlotInto(slot, div);
}

function updateHomeLogo() {
  const show = !settingsCache || settingsCache.show_home_logo !== false;
  el('home-empty').classList.toggle('no-logo', !show);
}

function renderSlots() {
  const empty = el('home-empty');
  const wrap = el('slots-wrap');
  const box = el('slots');
  const gbox = el('groups');
  stopAllLogPolls();
  updateHomeLogo();
  if (!slots.length) {
    empty.classList.remove('hidden');
    wrap.classList.add('hidden');
    return;
  }
  empty.classList.add('hidden');
  wrap.classList.remove('hidden');

  const filter = el('download-filter').value;
  const visible = slots.filter((slot) => matchesTaskFilter(slot.status, filter));
  el('download-count').textContent = `${visible.length} / ${slots.length}`;
  el('downloads-no-matches').classList.toggle('hidden', visible.length > 0);

  // Кнопка группировки.
  const gb = el('btn-group');
  if (selected.size >= 2) {
    gb.classList.remove('hidden');
    gb.textContent = `${T('groupBtn')} (${selected.size})`;
  } else {
    gb.classList.add('hidden');
  }

  // Группы — в порядке создания.
  gbox.innerHTML = '';
  const ordered = [...groups].sort((a, b) => a.createdAt - b.createdAt);
  ordered.forEach((g) => {
    const members = visible.filter((s) => s.groupId === g.id);
    if (!members.length) return;
    const gd = document.createElement('div');
    gd.className = 'group';
    const head = document.createElement('div');
    head.className = 'group-head';
    const b = document.createElement('b');
    b.textContent = groupName(g);
    const cnt = document.createElement('span');
    cnt.className = 'cnt';
    cnt.textContent = `• ${members.length}`;
    const sp = document.createElement('span');
    sp.className = 'spacer';
    const un = document.createElement('button');
    un.className = 'btn small';
    un.textContent = T('ungroup');
    un.onclick = () => {
      slots.filter((slot) => slot.groupId === g.id).forEach((slot) => { slot.groupId = null; });
      renderSlots();
      persistUI();
      pumpQueue();
    };
    head.appendChild(b);
    head.appendChild(cnt);
    head.appendChild(sp);
    head.appendChild(un);
    gd.appendChild(head);
    const grid = document.createElement('div');
    grid.className = 'cards';
    members.forEach((m, i) => grid.appendChild(slotCard(m, i)));
    gd.appendChild(grid);
    gbox.appendChild(gd);
  });

  // Вне групп.
  box.innerHTML = '';
  visible.filter((s) => !s.groupId).forEach((s, i) => box.appendChild(slotCard(s, i)));
  syncLogPolls();
}

/* ================= Главная ================= */
function fmtSize(n) {
  if (n == null) return '';
  if (n < 1024) return `${n} B`;
  if (n < 1048576) return `${(n / 1024).toFixed(1)} KB`;
  if (n < 1073741824) return `${(n / 1048576).toFixed(1)} MB`;
  return `${(n / 1073741824).toFixed(2)} GB`;
}

/* ================= Библиотека (превьюшки) ================= */
function isVideo(name) { return /\.(mp4|mkv|mov|webm|avi|m4v)$/i.test(name); }
function isAudio(name) { return /\.(mp3|flac|wav|m4a|opus|ogg)$/i.test(name); }

function thumbPlaceholder(wrap, name) {
  wrap.innerHTML = `<div class="ph">${isAudio(name) ? '♪' : '▣'}</div>`;
}

let libraryFolder = '';
let libraryRequest = 0;

async function loadLibrary(folder = libraryFolder) {
  const request = ++libraryRequest;
  const box = el('library');
  box.innerHTML = `<div class="muted small">${T('loading')}</div>`;
  try {
    const { dir, dirs = [], files } = await backend.library(folder);
    if (request !== libraryRequest) return;
    libraryFolder = folder;
    el('btn-library-up').classList.toggle('hidden', !folder);
    el('lib-dir').textContent = dir || '';
    el('lib-dir').title = dir || '';
    const folders = el('library-folders');
    folders.replaceChildren();
    for (const name of dirs) {
      const path = folder ? `${folder}/${name}` : name;
      const button = taskButton(name, () => loadLibrary(path));
      button.classList.add('library-folder');
      button.prepend(interfaceIcon('folder'));
      button.dataset.filename = name;
      folders.appendChild(button);
    }
    el('library-no-matches').classList.add('hidden');
    if (!files.length && !dirs.length) { box.innerHTML = `<div class="muted small">${T('libEmpty')}</div>`; return; }
    box.innerHTML = '';
    files.forEach((f, i) => {
      const relativeName = folder ? `${folder}/${f.name}` : f.name;
      const card = document.createElement('div');
      card.className = 'dl-card';
      card.dataset.filename = f.name;
      card.style.setProperty('--i', i);
      const title = document.createElement('div');
      title.className = 'dl-title';
      title.textContent = f.name;
      title.title = f.name;
      card.appendChild(title);
      if (isVideo(f.name)) {
        const wrap = document.createElement('div');
        wrap.className = 'thumbwrap';
        wrap.title = f.name;
        const spin = document.createElement('div');
        spin.className = 'spin';
        wrap.appendChild(spin);
        const thumb = backend.thumbUrl ? backend.thumbUrl(relativeName) : null;
        if (thumb) {
          const img = document.createElement('img');
          img.loading = 'lazy';
          img.alt = f.name;
          img.onload = () => spin.remove();
          img.onerror = () => thumbPlaceholder(wrap, f.name);
          img.src = thumb;
          wrap.appendChild(img);
        } else {
          thumbPlaceholder(wrap, f.name);
          spin.remove();
        }
        const play = document.createElement('div');
        play.className = 'play';
        play.appendChild(interfaceIcon('play'));
        wrap.appendChild(play);
        wrap.onclick = () => openLightbox(f.name, 'video', backend.fileUrl(relativeName));
        card.appendChild(wrap);
      } else if (isAudio(f.name)) {
        const wrap = document.createElement('div');
        wrap.className = 'thumbwrap';
        wrap.style.cursor = 'pointer';
        thumbPlaceholder(wrap, f.name);
        const play = document.createElement('div');
        play.className = 'play';
        play.appendChild(interfaceIcon('play'));
        wrap.appendChild(play);
        wrap.onclick = () => openLightbox(f.name, 'audio', backend.fileUrl(relativeName));
        card.appendChild(wrap);
      } else {
        const wrap = document.createElement('div');
        wrap.className = 'thumbwrap';
        wrap.style.cursor = 'default';
        thumbPlaceholder(wrap, f.name);
        card.appendChild(wrap);
      }
      const meta = document.createElement('div');
      meta.className = 'dl-meta';
      meta.innerHTML = '<span></span><span></span>';
      meta.children[0].textContent = f.mtime || '';
      meta.children[1].textContent = fmtSize(f.size);
      card.appendChild(meta);
      if (isVideo(f.name) || isAudio(f.name)) {
        card.appendChild(taskButton(T('editMedia'), () => openUniversalWithFile(fileInDirectory(dir, f.name))));
      }
      box.appendChild(card);
    });
    filterLibrary();
  } catch (error) {
    if (request === libraryRequest) box.textContent = error.message;
  }
}

/* ================= Lightbox ================= */
function openLightbox(name, kind, url) {
  el('lightbox-title').textContent = name;
  const body = el('lightbox-body');
  body.innerHTML = '';
  body.className = '';
  let m;
  if (kind === 'video') {
    m = document.createElement('video');
    m.controls = true;
    m.autoplay = true;
    m.src = url;
  } else {
    body.className = 'modal-body';
    m = document.createElement('audio');
    m.controls = true;
    m.autoplay = true;
    m.src = url;
    body.appendChild(m);
    el('lightbox').classList.remove('hidden');
    return;
  }
  body.appendChild(m);
  el('lightbox').classList.remove('hidden');
}
function closeLightbox() {
  el('lightbox-body').innerHTML = '';
  el('lightbox').classList.add('hidden');
}

/* ================= Конвертация ================= */
let currentBrowsePath = '';
let convertPresetsCache = [];
let videoPresetsCache = [];
let savedPresetsCache = [];

async function loadConvertPresets() {
  try {
    const data = await backend.convertPresets();
    convertPresetsCache = data.convert_presets || [];
    cselectSet('conv-preset', convertPresetsCache.map((p) => ({ value: p.id, label: convPresetLabel(p) })), cselectGet('conv-preset'));
    updateConvertDesc();
  } catch (e) {
    el('conv-preset-desc').textContent = `${T('tErr')}: ${e.message}`;
  }
}

function updateConvertDesc() {
  const p = convertPresetsCache.find((x) => x.id === cselectGet('conv-preset'));
  el('conv-preset-desc').textContent = p
    ? `${p.desc_ru && state.lang === 'ru' ? p.desc_ru : (p.desc_en || p.desc_ru || '')} → .${p.ext}`.trim()
    : '';
}

async function loadVideoPresets() {
  try {
    const data = await backend.presets();
    videoPresetsCache = data.video_presets || [];
    savedPresetsCache = data.download_presets || [];
    const vOpts = dlVideoPresetOptions();
    const plain = videoPresetsCache.map((p) => ({ value: p.id, label: presetLabel(p) }));
    cselectSet('preset', vOpts, cselectGet('preset') || 'default');
    cselectSet('set-video-preset', plain, settingsCache ? (settingsCache.video_preset || 'default') : 'default');
    if (cselects['preset-video-preset']) {
      const cur = cselectGet('preset-video-preset');
      cselectSet('preset-video-preset', plain.length ? plain : [{ value: 'default', label: 'default' }], cur || 'default');
    }
    // refresh audio/video extra selects if they exist and meta ready
    if (cselects['dl-vcodec']) cselectSet('dl-vcodec', presetVcodecOptions(), cselectGet('dl-vcodec') || 'auto');
    if (cselects['dl-fps']) cselectSet('dl-fps', presetFpsOptions(), cselectGet('dl-fps') || '');
    if (cselects['dl-audio-format']) cselectSet('dl-audio-format', metaCache.audio_formats.map((v) => ({ value: v, label: v })), cselectGet('dl-audio-format') || 'mp3');
    if (cselects['dl-audio-quality']) cselectSet('dl-audio-quality', presetAudioQualityOptions(), cselectGet('dl-audio-quality') || '0');
    refreshSavedPresetSelect();
    renderPresetsList();
  } catch {
    cselectSet('preset', [{ value: '', label: 'daemon…' }], '');
  }
}

function refreshSavedPresetSelect() {
  const cur = cselectGet('dl-saved-preset');
  const opts = [{ value: '', label: T('dlManual') }];
  if (savedPresetsCache.length) {
    savedPresetsCache.forEach((p) => opts.push({ value: p.id, label: p.name }));
  } else {
    opts[0].label = T('dlManual') + ' — ' + T('dlNoPresets');
  }
  const keep = opts.some((o) => o.value === cur) ? cur : '';
  cselectSet('dl-saved-preset', opts, keep);
  updateDlPresetDesc();
}

function updateDlPresetDesc() {
  const id = cselectGet('dl-saved-preset');
  const box = el('dl-saved-desc');
  if (!box) return;
  const manualIds = ['preset','quality','dl-vcodec','dl-fps','dl-audio-format','dl-audio-quality','dl-video-group','dl-audio-group'];
  const setDim = (v) => {
    manualIds.forEach((mid) => {
      const n = el(mid);
      if (n) n.style.opacity = v ? '0.55' : '';
    });
    const chk = el('dl-audio-only');
    if (chk) chk.disabled = !!v;
  };
  if (!id) {
    box.textContent = '';
    setDim(false);
    syncDlAudioMode();
    return;
  }
  const p = savedPresetsCache.find((x) => x.id === id);
  if (!p) { box.textContent = ''; return; }
  const f = p.fields || {};
  const parts = [];
  if (f.audio_only) {
    parts.push(T('dlAudioOnly') + ': ' + (f.audio_format || 'mp3') + ' q' + (f.audio_quality || '0'));
  } else {
    if (f.video_preset) {
      const vp = videoPresetsCache.find((x) => x.id === f.video_preset);
      parts.push(vp ? presetLabel(vp) : f.video_preset);
    }
    if (f.quality) parts.push(f.quality + 'p');
    if (f.vcodec && f.vcodec !== 'auto') parts.push(f.vcodec);
    if (f.fps_limit) parts.push(f.fps_limit + 'fps');
    if (f.audio_only) parts.push('audio:' + (f.audio_format || 'mp3'));
  }
  if (f.download_section) parts.push(f.download_section);
  if (f.subs_enabled) parts.push('subs:' + (f.sub_langs || ''));
  if (f.sponsorblock && f.sponsorblock !== 'off') parts.push('SponsorBlock:' + f.sponsorblock);
  box.textContent = parts.length ? parts.join(' • ') : p.name;
  setDim(true);
}

async function loadBrowse(path) {
  const dirsBox = el('browse-dirs');
  const filesBox = el('browse-files');
  try {
    const data = await backend.browse(path || '');
    currentBrowsePath = data.path || '';
    el('browse-path').textContent = currentBrowsePath;
    dirsBox.innerHTML = '';
    filesBox.innerHTML = '';
    (data.dirs || []).forEach((d, i) => {
      const row = document.createElement('div');
      row.className = 'brow';
      row.style.setProperty('--i', String(i));
      row.appendChild(browseLabel(d, 'folder'));
      row.onclick = () => loadBrowse(currentBrowsePath + '/' + d);
      dirsBox.appendChild(row);
    });
    (data.files || []).forEach((f, i) => {
      const row = document.createElement('div');
      row.className = 'brow';
      row.style.setProperty('--i', String(i));
      if (el('conv-input').value.endsWith(f.name)) row.classList.add('selected');
      const left = browseLabel(f.name, f.is_media ? 'film' : 'file');
      const right = document.createElement('span');
      right.className = 'sz';
      right.textContent = fmtSize(f.size);
      row.appendChild(left);
      row.appendChild(right);
      row.title = `${f.name} • ${f.mtime || ''} • ${fmtSize(f.size)}`;
      row.onclick = () => selectBrowseFile(f, row);
      row.ondblclick = () => selectBrowseFile(f, row);
      filesBox.appendChild(row);
    });
    if (!(data.dirs || []).length && !(data.files || []).length) {
      filesBox.innerHTML = `<div class="muted small">${T('dirEmpty')}</div>`;
    }
  } catch (e) {
    filesBox.textContent = `${T('tErr')}: ${e.message}`;
  }
}

function selectBrowseFile(f, row) {
  const full = (currentBrowsePath ? currentBrowsePath + '/' : '') + f.name;
  el('conv-input').value = full;
  el('conv-fileinfo').textContent = `${T('selected')}: ${f.name} • ${fmtSize(f.size)} • ${f.mtime || ''}`;
  if (row && row.parentNode) {
    row.parentNode.querySelectorAll('.brow').forEach((b) => b.classList.remove('selected'));
    row.classList.add('selected');
  }
}

function setConvertInput(path: string, meta = null) {
  el('conv-input').value = path;
  el('conv-fileinfo').textContent = meta || `${T('selected')}: ${path.split('/').pop()}`;
}

function paintConvertTask(id, snap) {
  let div = el(`conv-task-${id}`);
  const box = el('convert-tasks');
  if (!div) {
    div = document.createElement('div');
    div.className = 'hrow';
    div.id = `conv-task-${id}`;
    div.innerHTML = '<div style="flex:1;min-width:0"><b></b><div class="muted small"></div><progress max="100" value="0" style="width:100%"></progress></div>';
    box.prepend(div);
  }
  div.querySelector('b').textContent = snap.title || `Task #${id}`;
  div.querySelector('.small').textContent = `${snap.stage || snap.status} • ${(snap.progress || 0).toFixed(1)}%`;
  div.querySelector('progress').value = snap.progress || 0;
}

/* ================= Drag & Drop ================= */
function dropFileOf(e) {
  const dt = e.dataTransfer;
  if (!dt) return null;
  if (dt.files && dt.files.length) {
    const f = dt.files[0];
    const path = window.mediacliShell?.pathForFile(f);
    if (path) return path;
  }
  const uri = (dt.getData && (dt.getData('text/uri-list') || dt.getData('text/plain'))) || '';
  if (uri) {
    const first = uri.trim().split('\n')[0].trim();
    if (first) {
      try {
        const url = new URL(first);
        if (url.protocol === 'file:') return decodeURIComponent(url.pathname);
      } catch {}
      if (first.includes('/') || first.includes('\\') || first.includes(':')) return first;
    }
  }
  if (dt.files && dt.files[0] && dt.files[0].name) return dt.files[0].name;
  return null;
}

function setupDrop(zone, onFile, hoverEl = null) {
  const hov = hoverEl || zone;
  zone.addEventListener('dragenter', (e) => { e.preventDefault(); hov.classList.add('dragover'); });
  zone.addEventListener('dragover', (e) => { e.preventDefault(); hov.classList.add('dragover'); });
  zone.addEventListener('dragleave', (e) => {
    if (!zone.contains(e.relatedTarget)) hov.classList.remove('dragover');
  });
  zone.addEventListener('drop', (e) => {
    e.preventDefault();
    hov.classList.remove('dragover');
    const p = dropFileOf(e);
    if (!p) { toast(T('tDropNoPath'), true); return; }
    onFile(p);
  });
}
window.addEventListener('dragover', (e) => e.preventDefault());
window.addEventListener('drop', (e) => e.preventDefault());

function dropToConvert(path) {
  setConvertInput(path);
  showView('convert');
}
function openUniversalWithFile(path) {
  showView('workspace');
  void wsOpenFile(path);
}
/* ================= История (drawer) ================= */
function openHistory() {
  el('history-drawer').classList.remove('hidden');
  el('drawer-scrim').classList.remove('hidden');
  el('history-drawer').setAttribute('aria-hidden', 'false');
  loadHistory();
}
function closeHistory() {
  el('history-drawer').classList.add('hidden');
  el('drawer-scrim').classList.add('hidden');
  el('history-drawer').setAttribute('aria-hidden', 'true');
}

async function loadHistory() {
  const box = el('history');
  box.innerHTML = `<div class="muted small">${T('loading')}</div>`;
  try {
    const { history } = await backend.history();
    if (!history.length) { box.innerHTML = `<div class="muted small">${T('histEmpty')}</div>`; return; }
    box.innerHTML = '';
    history.forEach((h, i) => {
      const row = document.createElement('div');
      row.className = 'hrow';
      row.style.setProperty('--i', String(i));
      const info = document.createElement('div');
      info.style.minWidth = '0';
      const b = document.createElement('b');
      b.textContent = h.target || h.source;
      const sub = document.createElement('div');
      sub.className = 'muted small';
      sub.textContent = `${h.time} • ${h.type} • ${h.status}`;
      info.appendChild(b);
      info.appendChild(sub);
      const btns = document.createElement('div');
      btns.className = 'row';
      const btnRm = document.createElement('button');
      btnRm.className = 'btn small';
      btnRm.textContent = T('remove');
      btnRm.onclick = async () => { await backend.historyDelete(h, false); loadHistory(); };
      const btnDel = document.createElement('button');
      btnDel.className = 'btn small danger';
      btnDel.textContent = T('delFile');
      btnDel.onclick = async () => {
        if (!confirm(`${T('confirmDelFile')}\n${h.target || h.source}`)) return;
        await backend.historyDelete(h, true);
        loadHistory();
      };
      if (Array.isArray(h.commands) && h.commands.length) {
        btns.appendChild(taskButton(T('retryTask'), async () => {
          await backend.retryHistory(i, h);
          closeHistory();
          showView('queue');
        }));
      }
      btns.appendChild(btnRm);
      btns.appendChild(btnDel);
      row.appendChild(info);
      row.appendChild(btns);
      box.appendChild(row);
    });
  } catch (e) { box.textContent = `${T('tErr')}: ${e.message}`; }
}

/* ================= Настройки ================= */
let settingsCache = null;

/* ================= Настройки: вкладки слева ================= */
function showSetPane(name) {
  document.querySelectorAll<HTMLElement>('#settabs .settab').forEach((b) => b.classList.toggle('active', b.dataset.spane === name));
  document.querySelectorAll<HTMLElement>('#view-settings .setpane').forEach((p) => {
    const show = p.id === `sp-${name}`;
    p.classList.toggle('hidden', !show);
    if (show) {
      p.classList.remove('page-enter');
      void p.offsetWidth;
      p.classList.add('page-enter');
    }
  });
}

function cookiesModeOptions() {
  return [
    { value: 'none', label: T('ckNone') },
    { value: 'file', label: T('ckFile') },
    { value: 'browser', label: T('ckBrowser') },
  ];
}

function transcodeOptions() {
  return [
    { value: 'embedded', label: T('transcEmbedded') },
    { value: 'external', label: T('transcExternal') },
  ];
}

function goalOptions() {
  return (metaCache.user_goals || ['editing']).map((v) => ({ value: v, label: goalLabel(v) }));
}

function rebuildSettingsSelects(cfg = settingsCache) {
  cfg = cfg || settingsCache || {};
  cselectSet('set-language', [
    { value: 'ru', label: 'Русский' },
    { value: 'en', label: 'English' },
    { value: 'en-US', label: 'English (US)' },
  ], cfg.language || 'ru');
  cselectSet('set-user-goal', goalOptions(), cfg.user_goal || 'editing');
  cselectSet('set-cookies-mode', cookiesModeOptions(), cfg.cookies_mode || 'none');
  cselectSet('set-cookies-browser',
    (metaCache.browsers || ['chrome']).map((v) => ({ value: v, label: v })),
    cfg.cookies_browser || 'chrome');
  cselectSet('set-proxy-mode',
    ['system', 'custom', 'none'].map((v) => ({ value: v, label: v })),
    cfg.proxy_mode || 'system');
  cselectSet('set-video-preset',
    videoPresetsCache.map((p) => ({ value: p.id, label: presetLabel(p) })),
    cfg.video_preset || 'default');
  cselectSet('set-transcode-mode', transcodeOptions(), cfg.transcode_mode || 'embedded');
  cselectSet('set-audio-format',
    (metaCache.audio_formats || ['mp3']).map((v) => ({ value: v, label: v })),
    cfg.audio_format || 'mp3');
  cselectSet('set-thumb-format',
    (metaCache.thumbnail_format || ['png']).map((v) => ({ value: v, label: v.toUpperCase() })),
    cfg.thumbnail_format || 'png');
  cselectSet('set-fragments',
    ['2', '4', '8', '16'].map((v) => ({ value: v, label: v })),
    String(cfg.concurrent_fragments || 4));
  cselectSet('set-queue-max',
    ['1', '2', '3', '4'].map((v) => ({ value: v, label: v })),
    String(cfg.bg_queue_max || 3));
  syncConditionalRows();
}

function syncConditionalRows() {
  const cm = cselectGet('set-cookies-mode');
  el('row-cookies-file').classList.toggle('hidden', cm !== 'file');
  el('row-cookies-browser').classList.toggle('hidden', cm !== 'browser');
}

async function checkFfmpeg() {
  const box = el('ffmpeg-status');
  const path = el('set-ffmpeg-path').value.trim();
  box.className = 'muted small';
  box.textContent = T('checking');
  try {
    const r = await backend.ffmpegCheck(path);
    if (r.found) {
      box.className = 'small ff-ok';
      box.textContent = `✓ ${r.version || 'ffmpeg'} (${r.resolved})`;
    } else {
      box.className = 'small ff-bad';
      box.textContent = `✗ ${r.error || '?'} (${r.resolved})`;
    }
  } catch (e) {
    box.className = 'small ff-bad';
    box.textContent = `✗ ${e.message}`;
  }
}

async function loadSettings() {
  try {
    await loadMeta();
    const cfg = await backend.config();
    settingsCache = cfg;
    if (cfg.accent_color && hexToRgb(cfg.accent_color)) applyAccent(cfg.accent_color);
    if (cfg.language && I18N[cfg.language]) {
      if (state.lang !== cfg.language) { state.lang = cfg.language; applyI18n(); }
    }
    if (!videoPresetsCache.length) {
      try {
        const { video_presets } = await backend.presets();
        videoPresetsCache = video_presets || [];
      } catch { /* ignore */ }
    }
    el('set-download-dir').value = cfg.download_dir || '';
    el('set-sub-langs').value = cfg.sub_langs || '';
    el('set-proxy-url').value = cfg.proxy_url || '';
    el('set-cookies-file').value = cfg.cookies_file || '';
    el('set-archive-file').value = cfg.archive_file || '';
    el('set-ffmpeg-path').value = cfg.ffmpeg_path || '';
    el('set-ffprobe-path').value = cfg.ffprobe_path || '';
    el('set-no-mtime').checked = !!cfg.no_mtime;
    el('set-win-names').checked = !!cfg.windows_filenames;
    el('set-archive').checked = !!cfg.use_archive;
    el('set-ffmpeg-suffix').checked = cfg.use_ffmpeg_suffix !== false;
    el('set-overwrite').checked = !!cfg.overwrite_original;
    el('set-show-logo').checked = cfg.show_home_logo !== false;
    rebuildSettingsSelects(cfg);
    void checkFfmpeg();
  } catch (e) { toast(`${T('tLoadFail')} ${e.message}`, true); }
}

/* ================= System ================= */
async function loadDoctor() {
  const box = el('doctor');
  box.innerHTML = `<div class="muted small">${T('checking')}</div>`;
  try {
    const st = await backend.status();
    const version = document.createElement('div');
    version.className = 'muted small';
    version.textContent = `MediaCLI ${st.version}`;
    box.replaceChildren(version);
    if (st.queue_error) {
      const warning = document.createElement('div');
      warning.className = 'ff-bad';
      warning.textContent = st.queue_error;
      box.appendChild(warning);
    }
    st.dependencies.forEach((d, i) => {
      const row = document.createElement('div');
      row.className = 'hrow' + ((!d.available && d.required) ? ' failed' : '');
      row.style.setProperty('--i', String(i));
      const left = document.createElement('div');
      const b = document.createElement('b');
      b.textContent = d.name;
      const tag = document.createElement('span');
      tag.className = 'muted small';
      tag.textContent = ' · ' + T(d.required ? 'requiredTool' : 'optionalTool');
      left.appendChild(b);
      left.appendChild(tag);
      const right = document.createElement('div');
      right.className = 'muted small';
      right.textContent = T(d.available ? 'toolFound' : 'toolMissing') + (d.path ? ` (${d.path})` : '');
      row.appendChild(left);
      row.appendChild(right);
      box.appendChild(row);
    });
  } catch (e) { box.textContent = `${T('tErr')}: ${e.message}`; }
}

/* ================= Горячие клавиши ================= */
document.addEventListener('keydown', (e) => {
  const target = e.target as HTMLElement | null;
  const tag = target?.tagName || '';
  const typing = tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target?.isContentEditable;
  if (e.key === 'Escape') {
    if (!el('ws-tag-modal').classList.contains('hidden')) { wsCloseTagModal(); return; }
    if (!el('palette').classList.contains('hidden')) { closePalette(); return; }
    if (!el('console').classList.contains('hidden')) { closeConsole(); return; }
    if (!el('preset-editor').classList.contains('hidden')) { closePresetEditor(); return; }
    if (!el('logviewer').classList.contains('hidden')) { closeLogViewer(); return; }
    if (!el('lightbox').classList.contains('hidden')) { closeLightbox(); return; }
    if (document.querySelector<HTMLElement>('.cselect.open')) { closeAllSelects(); return; }
    if (!el('history-drawer').classList.contains('hidden')) { closeHistory(); return; }
    const current = document.querySelector<HTMLElement>('.view:not(.hidden)');
    if (current && current.id !== 'view-home') { showView('home'); return; }
    return;
  }
  if (e.altKey && !e.ctrlKey && !e.shiftKey && !e.metaKey && !typing) {
     if (e.code === 'Digit1') { e.preventDefault(); showView('home'); return; }
     if (e.code === 'Digit2') { e.preventDefault(); showView('library'); return; }
     if (e.code === 'Digit3') { e.preventDefault(); showView('workspace'); return; }
     if (e.code === 'Digit4') { e.preventDefault(); showView('doctor'); return; }
   }
   // Ctrl+Shift+I — настройки пресета (требование: перехват DevTools)
   if (e.ctrlKey && e.shiftKey && !e.altKey && !e.metaKey && !typing && e.code === 'KeyI') {
     e.preventDefault();
     showView('presets');
     return;
   }
   if (e.shiftKey && !e.ctrlKey && !e.altKey && !e.metaKey && !typing) {
     if (e.code === 'KeyH') {
       e.preventDefault();
       if (el('history-drawer').classList.contains('hidden')) openHistory();
       else closeHistory();
      } else if (e.code === 'KeyI') {
        e.preventDefault();
        showView('settings');
      } else if (e.code === 'KeyT') {
        e.preventDefault();
        if (el('console').classList.contains('hidden')) openConsole();
        else closeConsole();
      } else if (e.code === 'KeyP') {
        e.preventDefault();
        if (el('palette').classList.contains('hidden')) openPalette();
        else closePalette();
      }
   }
 });

/* ================= Консоль (Shift+T) и палитра команд (Shift+P) ================= */
const L2 = (ru, en) => (state.lang === 'ru' ? ru : en);
const cmdTitle = (c) => L2(c.ru, c.en);

/* ---------- общие помощники ---------- */
async function persistConfigPatch(patch) {
  const cfg = await backend.config();
  Object.assign(cfg, patch);
  settingsCache = await backend.saveConfig(cfg);
  return settingsCache;
}

async function refreshConfigUI() {
  if (settingsCache.language && I18N[settingsCache.language]) state.lang = settingsCache.language;
  if (settingsCache.accent_color && hexToRgb(settingsCache.accent_color)) applyAccent(settingsCache.accent_color);
  applyI18n();
  if (!el('view-settings').classList.contains('hidden')) await loadSettings();
}

function parseConsoleBool(v) {
  const s = String(v).toLowerCase();
  if (['on', 'true', '1', 'yes', 'y', 'да', 'вкл'].includes(s)) return true;
  if (['off', 'false', '0', 'no', 'n', 'нет', 'выкл'].includes(s)) return false;
  return null;
}

/* config set <k> <v>: типы и допустимые значения */
const CONFIG_SCHEMA = {
  download_dir: { type: 'str' },
  language: { type: 'enum', values: ['ru', 'en', 'en-US'] },
  user_goal: { type: 'str' },
  cookies_mode: { type: 'enum', values: ['none', 'file', 'browser'] },
  cookies_file: { type: 'str' },
  cookies_browser: { type: 'str' },
  proxy_mode: { type: 'enum', values: ['system', 'custom', 'none'] },
  proxy_url: { type: 'str' },
  use_archive: { type: 'bool' },
  archive_file: { type: 'str' },
  video_preset: { type: 'str' },
  transcode_mode: { type: 'enum', values: ['embedded', 'external'] },
  audio_format: { type: 'str' },
  sub_langs: { type: 'str' },
  thumbnail_format: { type: 'str' },
  use_ffmpeg_suffix: { type: 'bool' },
  overwrite_original: { type: 'bool' },
  concurrent_fragments: { type: 'int', min: 1 },
  bg_queue_max: { type: 'int', min: 1, max: 8 },
  no_mtime: { type: 'bool' },
  windows_filenames: { type: 'bool' },
  ffmpeg_path: { type: 'str' },
  accent_color: { type: 'str' },
  show_home_logo: { type: 'bool' },
};

function coerceConfigValue(key, raw) {
  const spec = CONFIG_SCHEMA[key];
  if (!spec) return { ok: false, err: L2(`Неизвестный ключ: ${key}`, `Unknown key: ${key}`) };
  if (spec.type === 'bool') {
    const b = parseConsoleBool(raw);
    if (b === null) return { ok: false, err: L2('Нужно on/off', 'Expected on/off') };
    return { ok: true, value: b };
  }
  if (spec.type === 'int') {
    const n = parseInt(raw, 10);
    if (!Number.isFinite(n) || (spec.min && n < spec.min) || (spec.max && n > spec.max)) {
      return { ok: false, err: L2(`Нужно число${spec.min ? ' >= ' + spec.min : ''}${spec.max ? ' <= ' + spec.max : ''}`, `Expected a number${spec.min ? ' >= ' + spec.min : ''}${spec.max ? ' <= ' + spec.max : ''}`) };
    }
    return { ok: true, value: n };
  }
  if (spec.type === 'enum') {
    if (!spec.values.includes(raw)) return { ok: false, err: L2(`Нужно одно из: ${spec.values.join(', ')}`, `Expected one of: ${spec.values.join(', ')}`) };
    return { ok: true, value: raw };
  }
  if (key === 'accent_color' && !hexToRgb(raw)) {
    return { ok: false, err: L2('Нужен hex-цвет, например #bfff00', 'Expected a hex color, e.g. #bfff00') };
  }
  return { ok: true, value: raw };
}

/* ---------- консоль ---------- */
const consoleHist = [];
let consoleHistIdx = 0;
let consoleBooted = false;

function consolePrint(text: string, cls = '') {
  const box = el('console-out');
  const div = document.createElement('div');
  if (cls) div.className = cls;
  div.textContent = text;
  box.appendChild(div);
  while (box.children.length > 400) box.removeChild(box.firstChild);
  box.scrollTop = box.scrollHeight;
}

function openConsole(prefill = '', autorun = false) {
  closePalette();
  if (!consoleBooted) {
    consoleBooted = true;
    consolePrint(L2('Консоль MediaGUI. Введите help для списка команд.', 'MediaGUI console. Type help for the command list.'), 'cout-dim');
  }
  el('console').classList.remove('hidden');
  const inp = el('console-in');
  if (typeof prefill === 'string') inp.value = prefill;
  setTimeout(() => { inp.focus(); try { inp.setSelectionRange(inp.value.length, inp.value.length); } catch { /* ignore */ } }, 0);
  if (autorun && typeof prefill === 'string' && prefill.trim()) {
    inp.value = '';
    void runConsoleCommand(prefill);
  }
}

function closeConsole() {
  el('console').classList.add('hidden');
  if (document.activeElement === el('console-in')) el('console-in').blur();
}

function consoleEnsureSettings() {
  return settingsCache ? Promise.resolve(settingsCache) : backend.config().then((c) => { settingsCache = c; return c; });
}

async function runConsoleCommand(raw) {
  const line = raw.trim();
  if (!line) return;
  consolePrint('mediagui> ' + line, 'cout-cmd');
  const parts = line.split(/\s+/);
  const cmd = parts[0].toLowerCase();
  const args = parts.slice(1);
  try {
    switch (cmd) {
      case 'help':
      case '?': {
        consolePrint(L2('Команды:', 'Commands:'));
        [
          'help — ' + L2('этот список', 'this list'),
          'dl <url> — ' + L2('скачать', 'download'),
          'open <home|library|convert|settings|doctor|presets>',
          'config [list|get <k>|set <k> <v>]',
          'preset [list|use <id>|delete <id>|new <name>]',
          'queue [list|cancel <id>|cancel-all]',
          'slots [list|clear]',
          'history [list|clear]',
          'accent <#hex> — ' + L2('цвет интерфейса', 'UI accent color'),
          'lang <ru|en|en-US>',
          'logo <on|off>',
          'doctor — ' + L2('проверка системы', 'system check'),
          'ffmpeg [path] — ' + L2('проверка ffmpeg', 'ffmpeg check'),
          'version, clear, exit',
        ].forEach((s) => consolePrint('  ' + s, 'cout-dim'));
        break;
      }
      case 'dl': {
        if (!args.length) { consolePrint('Usage: dl <url>', 'cout-err'); break; }
        el('url').value = args[0];
        await startDownload();
        consolePrint(L2('Задача поставлена в очередь.', 'Download queued.'), 'cout-ok');
        break;
      }
      case 'open':
      case 'go': {
        const views = {
          home: ['home', 'главная'], library: ['library', 'video', 'видео'],
          convert: ['convert', 'конвертация'], settings: ['settings', 'настройки'],
          doctor: ['doctor', 'system', 'система'], presets: ['presets', 'пресеты'],
        };
        const want = (args[0] || '').toLowerCase();
        const found = Object.keys(views).find((v) => views[v].includes(want));
        if (!found) { consolePrint('Usage: open <home|library|convert|settings|doctor|presets>', 'cout-err'); break; }
        showView(found);
        consolePrint(L2('Открыто: ', 'Opened: ') + found, 'cout-ok');
        break;
      }
      case 'config': {
        await consoleEnsureSettings();
        const sub = (args[0] || 'list').toLowerCase();
        if (sub === 'list') {
          Object.keys(CONFIG_SCHEMA).forEach((k) => consolePrint(`  ${k} = ${settingsCache[k]}`));
        } else if (sub === 'get') {
          if (!CONFIG_SCHEMA[args[1]]) { consolePrint(L2('Неизвестный ключ. config list — все ключи.', 'Unknown key. config list shows all keys.'), 'cout-err'); break; }
          consolePrint(`  ${args[1]} = ${settingsCache[args[1]]}`);
        } else if (sub === 'set') {
          if (args.length < 3) { consolePrint('Usage: config set <k> <v>', 'cout-err'); break; }
          const r = coerceConfigValue(args[1], args.slice(2).join(' '));
          if (!r.ok) { consolePrint(r.err, 'cout-err'); break; }
          await persistConfigPatch({ [args[1]]: r.value });
          await refreshConfigUI();
          consolePrint(`[ok] ${args[1]} = ${r.value}`, 'cout-ok');
        } else {
          consolePrint('Usage: config [list|get <k>|set <k> <v>]', 'cout-err');
        }
        break;
      }
      case 'preset': {
        await loadVideoPresets();
        const sub = (args[0] || 'list').toLowerCase();
        if (sub === 'list') {
          if (!savedPresetsCache.length) consolePrint(L2('Нет сохранённых пресетов.', 'No saved presets.'), 'cout-dim');
          savedPresetsCache.forEach((p) => consolePrint(`  ${p.id} — ${p.name}`));
        } else if (sub === 'use') {
          const p = savedPresetsCache.find((x) => x.id === args[1]);
          if (!p) { consolePrint(L2('Пресет не найден.', 'Preset not found.'), 'cout-err'); break; }
          cselectSet('dl-saved-preset', [{ value: '', label: T('dlManual') }].concat(savedPresetsCache.map((x) => ({ value: x.id, label: x.name }))), p.id);
          updateDlPresetDesc();
          showView('home');
          el('dlpanel').classList.remove('hidden');
          consolePrint(`[ok] ${p.name}`, 'cout-ok');
        } else if (sub === 'delete') {
          if (!savedPresetsCache.some((x) => x.id === args[1])) { consolePrint(L2('Пресет не найден.', 'Preset not found.'), 'cout-err'); break; }
          const cfg = await backend.config();
          cfg.download_presets = (cfg.download_presets || []).filter((x) => x.id !== args[1]);
          await backend.saveConfig(cfg);
          savedPresetsCache = cfg.download_presets || [];
          refreshSavedPresetSelect();
          renderPresetsList();
          consolePrint(L2('Пресет удалён.', 'Preset deleted.'), 'cout-ok');
        } else if (sub === 'new') {
          const name = args.slice(1).join(' ').trim() || `Preset ${savedPresetsCache.length + 1}`;
          const cfg = await backend.config();
          cfg.download_presets = cfg.download_presets || [];
          const preset = { id: `preset_${Date.now()}`, name, fields: collectDlFields() };
          cfg.download_presets.push(preset);
          await backend.saveConfig(cfg);
          savedPresetsCache = cfg.download_presets;
          refreshSavedPresetSelect();
          renderPresetsList();
          consolePrint(`[ok] ${name}`, 'cout-ok');
        } else {
          consolePrint('Usage: preset [list|use <id>|delete <id>|new <name>]', 'cout-err');
        }
        break;
      }
      case 'queue':
      case 'bg': {
        const sub = (args[0] || 'list').toLowerCase();
        if (sub === 'cancel' || sub === 'kill') {
          const id = parseInt(args[1], 10);
          if (!Number.isFinite(id)) { consolePrint('Usage: queue cancel <id>', 'cout-err'); break; }
          try { await backend.cancel(id); consolePrint(L2(`Задача #${id} отменена.`, `Task #${id} cancelled.`), 'cout-ok'); }
          catch (e) { consolePrint(L2(`Задача #${id} не найдена.`, `Task #${id} not found.`), 'cout-err'); }
        } else if (sub === 'cancel-all') {
          const { tasks } = await backend.tasks();
          const live = (tasks || []).filter((t) => t.status === 'running' || t.status === 'queued');
          for (const t of live) { try { await backend.cancel(t.id); } catch { /* ignore */ } }
          consolePrint(L2(`Отменено: ${live.length}.`, `Cancelled: ${live.length}.`), 'cout-ok');
        } else if (sub === 'list') {
          const { tasks } = await backend.tasks();
          if (!(tasks || []).length) consolePrint(L2('Очередь пуста.', 'Queue is empty.'), 'cout-dim');
          (tasks || []).forEach((t) => consolePrint(`  #${t.id} | ${t.title || t.source} | ${t.status} | ${(t.progress || 0).toFixed(1)}%`));
        } else {
          consolePrint('Usage: queue [list|cancel <id>|cancel-all]', 'cout-err');
        }
        break;
      }
      case 'slots': {
        const sub = (args[0] || 'list').toLowerCase();
        if (sub === 'clear') {
          el('btn-clear-done').click();
          consolePrint(L2('Завершённые слоты убраны.', 'Finished slots cleared.'), 'cout-ok');
        } else if (sub === 'list') {
          if (!slots.length) consolePrint(L2('Слотов нет.', 'No slots.'), 'cout-dim');
          slots.forEach((s) => consolePrint(`  ${s.key} | ${s.title || s.url} | ${s.status} | ${(s.progress || 0).toFixed(1)}%`));
        } else {
          consolePrint('Usage: slots [list|clear]', 'cout-err');
        }
        break;
      }
      case 'history': {
        const sub = (args[0] || 'list').toLowerCase();
        if (sub === 'clear') {
          await backend.historyClear();
          consolePrint(L2('История очищена.', 'History cleared.'), 'cout-ok');
        } else if (sub === 'list') {
          const { history } = await backend.history();
          if (!(history || []).length) consolePrint(T('histEmpty'), 'cout-dim');
          (history || []).slice(0, 10).forEach((h) => consolePrint(`  ${h.time} | ${h.type} | ${h.target || h.source} | ${h.status}`));
        } else {
          consolePrint('Usage: history [list|clear]', 'cout-err');
        }
        break;
      }
      case 'accent': {
        if (!args.length) {
          consolePrint('  ' + ACCENT_SWATCHES.join('  '), 'cout-dim');
          break;
        }
        if (!hexToRgb(args[0])) { consolePrint(T('tBadAccent'), 'cout-err'); break; }
        applyAccent(args[0]);
        await persistConfigPatch({ accent_color: state.accent });
        consolePrint(`[ok] ${state.accent}`, 'cout-ok');
        break;
      }
      case 'lang':
      case 'language': {
        if (!I18N[args[0]]) { consolePrint('Usage: lang <ru|en|en-US>', 'cout-err'); break; }
        await persistConfigPatch({ language: args[0] });
        await refreshConfigUI();
        consolePrint('[ok] ' + args[0], 'cout-ok');
        break;
      }
      case 'logo': {
        const b = parseConsoleBool(args[0] || '');
        if (b === null) { consolePrint('Usage: logo <on|off>', 'cout-err'); break; }
        await persistConfigPatch({ show_home_logo: b });
        await refreshConfigUI();
        consolePrint('[ok] logo ' + (b ? 'on' : 'off'), 'cout-ok');
        break;
      }
      case 'doctor': {
        showView('doctor');
        await loadDoctor();
        consolePrint(L2('Проверка выполнена, см. вкладку Система.', 'Check done, see the System view.'), 'cout-ok');
        break;
      }
      case 'ffmpeg': {
        const r = await backend.ffmpegCheck((args[0] || '').trim());
        consolePrint(r.found ? `[ok] ${r.version || 'ffmpeg'} (${r.resolved})` : `[err] ${r.error || '?'} (${r.resolved})`, r.found ? 'cout-ok' : 'cout-err');
        break;
      }
      case 'version': {
        const shell = (window.mediacliShell && window.mediacliShell.version) || '?';
        let daemon = '?';
        try { daemon = (await backend.status()).version || '?'; } catch { /* ignore */ }
        consolePrint(`shell ${shell} / daemon ${daemon}`);
        break;
      }
      case 'clear':
      case 'cls': {
        el('console-out').innerHTML = '';
        break;
      }
      case 'exit':
      case 'quit': {
        closeConsole();
        break;
      }
      default: {
        consolePrint(L2(`Неизвестная команда: '${cmd}'. Введите help.`, `Unknown command: '${cmd}'. Type help.`), 'cout-err');
      }
    }
  } catch (e) {
    consolePrint(`${T('tErr')}: ${e.message}`, 'cout-err');
  }
}

/* ---------- палитра команд ---------- */
const PALETTE = [
  { id: 'go-home', ru: 'Главная', en: 'Home', keys: 'home главная view', run: () => showView('home') },
  { id: 'go-library', ru: 'Видео', en: 'Library', keys: 'library video видео файлы', run: () => showView('library') },
  { id: 'go-convert', ru: 'Конвертация', en: 'Convert', keys: 'convert конвертация ffmpeg', run: () => showView('convert') },
  { id: 'go-settings', ru: 'Настройки', en: 'Settings', keys: 'settings настройки config', run: () => showView('settings') },
  { id: 'go-queue', ru: 'Очередь задач', en: 'Task queue', keys: 'queue задачи очередь', run: () => showView('queue') },
  { id: 'go-workspace', ru: 'Редактор', en: 'Editor', keys: 'editor workspace обработка alt 3', run: () => showView('workspace') },
  { id: 'go-doctor', ru: 'Система', en: 'System', keys: 'doctor system система зависимости', run: () => showView('doctor') },
  { id: 'go-presets', ru: 'Пресеты загрузок', en: 'Download presets', keys: 'presets пресеты ctrl shift i', run: () => showView('presets') },
  { id: 'history', ru: 'История операций', en: 'Operation history', keys: 'history история shift h', run: () => { if (el('history-drawer').classList.contains('hidden')) openHistory(); else closeHistory(); } },
  { id: 'new-download', ru: 'Новая загрузка (фокус на ссылку)', en: 'New download (focus URL)', keys: 'download скачать url ссылка new', run: () => { showView('home'); el('url').focus(); } },
  { id: 'dl-settings', ru: 'Настройки загрузки (шестерёнка)', en: 'Download settings (gear)', keys: 'gear шестерёнка пресет panel', run: () => { showView('home'); if (el('dlpanel').classList.contains('hidden')) el('btn-dl-settings').click(); } },
  { id: 'preset-new', ru: 'Новый пресет…', en: 'New preset…', keys: 'preset пресет create новый editor', run: () => { void saveCurrentDlAsPreset(); } },
  { id: 'preset-refresh', ru: 'Обновить пресеты', en: 'Refresh presets', keys: 'preset пресеты refresh обновить', run: () => { void loadVideoPresets(); } },
  { id: 'settings-save', ru: 'Сохранить настройки', en: 'Save settings', keys: 'save сохранить settings настройки', run: () => { el('btn-settings-save').click(); } },
  { id: 'settings-reset', ru: 'Сбросить настройки к заводским', en: 'Reset settings to defaults', keys: 'reset сбросить заводские defaults', run: () => { el('btn-settings-reset').click(); } },
  { id: 'slots-clear', ru: 'Очистить завершённые слоты', en: 'Clear finished slots', keys: 'slots clear слоты очистить завершённые', run: () => { el('btn-clear-done').click(); } },
  { id: 'doctor-recheck', ru: 'Проверить систему заново', en: 'Re-check system', keys: 'doctor recheck система проверить зависимости', run: () => { showView('doctor'); loadDoctor(); } },
  { id: 'accent', ru: 'Акцентный цвет…', en: 'Accent color…', keys: 'accent цвет color оформление appearance', run: () => { showView('settings'); showSetPane('iface'); } },
  { id: 'lang-ru', ru: 'Язык: Русский', en: 'Language: Russian', keys: 'lang language русский russian', run: async () => { await persistConfigPatch({ language: 'ru' }); await refreshConfigUI(); toast(T('tSaved')); } },
  { id: 'lang-en', ru: 'Язык: English', en: 'Language: English', keys: 'lang language english английский', run: async () => { await persistConfigPatch({ language: 'en' }); await refreshConfigUI(); toast(T('tSaved')); } },
  { id: 'logo-toggle', ru: 'Логотип на главной: вкл/выкл', en: 'Home logo: on/off', keys: 'logo логотип home главный', run: async () => { await consoleEnsureSettings(); await persistConfigPatch({ show_home_logo: settingsCache.show_home_logo === false }); await refreshConfigUI(); } },
  { id: 'queue-cancel-all', ru: 'Отменить все активные задачи', en: 'Cancel all active tasks', keys: 'queue cancel задачи отменить все queue', run: () => openConsole('queue cancel-all', true) },
  { id: 'cmd-dl', ru: 'Скачать по ссылке… (консоль)', en: 'Download URL… (console)', keys: 'dl download скачать url console консоль', run: () => openConsole('dl ') },
  { id: 'cmd-config', ru: 'Настройка config… (консоль)', en: 'Edit config… (console)', keys: 'config конфиг console консоль set get', run: () => openConsole('config ') },
  { id: 'cmd-preset', ru: 'Пресеты… (консоль)', en: 'Presets… (console)', keys: 'preset пресет console консоль', run: () => openConsole('preset ') },
  { id: 'cmd-queue', ru: 'Очередь задач (консоль)', en: 'Task queue (console)', keys: 'queue bg очередь задачи console консоль', run: () => openConsole('queue list', true) },
  { id: 'cmd-history', ru: 'История (консоль)', en: 'History (console)', keys: 'history история console консоль', run: () => openConsole('history list', true) },
  { id: 'cmd-ffmpeg', ru: 'Проверить ffmpeg (консоль)', en: 'Check ffmpeg (console)', keys: 'ffmpeg console консоль проверить', run: () => openConsole('ffmpeg', true) },
];

let paletteSel = 0;
let paletteItems = [];

function paletteFiltered(q) {
  const tokens = q.toLowerCase().split(/\s+/).filter(Boolean);
  return PALETTE.filter((c) => {
    const hay = `${c.id} ${c.ru} ${c.en} ${c.keys}`.toLowerCase();
    return tokens.every((t) => hay.includes(t));
  });
}

function renderPalette() {
  const q = el('palette-search').value;
  paletteItems = paletteFiltered(q);
  if (paletteSel >= paletteItems.length) paletteSel = Math.max(0, paletteItems.length - 1);
  const box = el('palette-list');
  box.innerHTML = '';
  if (!paletteItems.length) {
    box.innerHTML = `<div class="muted small">${T('paletteEmpty')}</div>`;
    return;
  }
  paletteItems.forEach((c, i) => {
    const row = document.createElement('div');
    row.className = 'cmd-item' + (i === paletteSel ? ' sel' : '');
    const b = document.createElement('b');
    b.textContent = cmdTitle(c);
    const tag = document.createElement('span');
    tag.className = 'cid';
    tag.textContent = c.id;
    const go = document.createElement('span');
    go.className = 'go';
    go.textContent = '↵';
    row.appendChild(b);
    row.appendChild(tag);
    row.appendChild(go);
    row.onmouseenter = () => { paletteSel = i; paintPaletteSel(); };
    row.onclick = () => { void runPaletteItem(i); };
    box.appendChild(row);
  });
}

function paintPaletteSel() {
  el('palette-list').querySelectorAll('.cmd-item').forEach((n, i) => {
    n.classList.toggle('sel', i === paletteSel);
    if (i === paletteSel) n.scrollIntoView({ block: 'nearest' });
  });
}

async function runPaletteItem(i) {
  const c = paletteItems[i];
  if (!c) return;
  closePalette();
  try { await c.run(); } catch (e) { toast(`${T('tErr')}: ${e.message}`, true); }
}

function openPalette() {
  closeConsole();
  el('palette').classList.remove('hidden');
  el('palette-search').value = '';
  paletteSel = 0;
  renderPalette();
  setTimeout(() => el('palette-search').focus(), 0);
}

function closePalette() {
  el('palette').classList.add('hidden');
  if (document.activeElement === el('palette-search')) el('palette-search').blur();
}

/* ================= Guard закрытия окна ================= */
// Считает активные работы: слоты + задачи демона вне слотов (конвертации).
// main-процесс спрашивает это перед закрытием и показывает «Вы уверены?».
async function countActiveWork() {
  const ids = new Set();
  let n = 0;
  slots.forEach((s) => {
    if (s.status === 'active') {
      n += 1;
      if (s.taskId) ids.add(s.taskId);
    }
  });
  try {
    const { tasks } = await backend.tasks();
    (tasks || []).forEach((t) => {
      if ((t.status === 'running' || t.status === 'queued') && !ids.has(t.id)) n += 1;
    });
  } catch { /* daemon недоступен — считаем только слоты */ }
  return n;
}

if (window.mediacliGuard) {
  window.mediacliGuard.onQueryActive(async () => {
    let n = -1;
    try {
      n = await countActiveWork();
    } catch {
      n = -1;
    }
    window.mediacliGuard.reportActive({ count: n, lang: state.lang });
  });
}

if (window.mediacliPreset) {
  window.mediacliPreset.onOpenPresetSettings(() => {
    showView('presets');
  });
}

/* ================= Размер слотов: Ctrl + колесо ================= */
function getSlotMin() {
  try {
    const v = parseInt(getComputedStyle(document.documentElement).getPropertyValue('--slotmin'), 10);
    return Number.isFinite(v) && v > 0 ? v : 190;
  } catch { return 190; }
}

/* ================= Init ================= */
async function init() {
  initDesktop();
  buildSwatches();
  cselectInit('preset');
  cselectInit('quality');
  cselectInit('dl-saved-preset', () => updateDlPresetDesc());
  cselectInit('dl-vcodec');
  cselectInit('dl-fps');
  cselectInit('dl-audio-format');
  cselectInit('dl-audio-quality');
  cselectInit('conv-preset');
  cselectInit('set-language');
  cselectInit('set-user-goal');
  cselectInit('set-cookies-mode', () => syncConditionalRows());
  cselectInit('set-cookies-browser');
  cselectInit('set-video-preset');
  cselectInit('set-transcode-mode');
  cselectInit('set-audio-format');
  cselectInit('set-thumb-format');
  cselectInit('set-proxy-mode');
  cselectInit('set-fragments');
  cselectInit('set-queue-max');
  // Пресет-редактор: все поля скачивания как в консоли
  cselectInit('preset-quality');
  cselectInit('preset-video-preset');
  cselectInit('preset-vcodec');
  cselectInit('preset-fps');
  cselectInit('preset-audio-format');
  cselectInit('preset-audio-quality');
  cselectInit('preset-sponsorblock');
  cselectInit('preset-frags');
  cselectInit('preset-retries');
  cselectInit('preset-cookies-mode', () => syncPresetEditorConditionalRows());
  cselectInit('preset-cookies-browser');
  cselectInit('preset-proxy-mode', () => syncPresetEditorConditionalRows());
  cselectSet('quality', qualityOptions(), '');
  cselectSet('dl-vcodec', presetVcodecOptions(), 'auto');
  cselectSet('dl-fps', presetFpsOptions(), '');
  cselectSet('dl-audio-format', metaCache.audio_formats.map((v) => ({ value: v, label: v })), 'mp3');
  cselectSet('dl-audio-quality', presetAudioQualityOptions(), '0');
  cselectSet('preset-quality', qualityOptions(), '');
  cselectSet('preset-vcodec', presetVcodecOptions(), 'auto');
  cselectSet('preset-fps', presetFpsOptions(), '');
  cselectSet('preset-audio-format', metaCache.audio_formats.map((v) => ({ value: v, label: v })), 'mp3');
  cselectSet('preset-audio-quality', presetAudioQualityOptions(), '0');
  cselectSet('preset-sponsorblock', presetSponsorOptions(), 'off');
  cselectSet('preset-frags', ['2','4','8','16'].map((v) => ({ value: v, label: v })), '4');
  cselectSet('preset-retries', ['5','10','20','infinite'].map((v) => ({ value: v, label: v })), '10');
  cselectSet('preset-cookies-mode', presetCookiesModeOptions(), 'default');
  cselectSet('preset-cookies-browser', (metaCache.browsers || ['chrome']).map((v) => ({ value: v, label: v })), 'chrome');
  cselectSet('preset-proxy-mode', presetProxyModeOptions(), 'default');
  document.querySelectorAll<HTMLElement>('.settab').forEach((b) => {
    b.onclick = () => showSetPane(b.dataset.spane);
  });
  document.querySelectorAll<HTMLElement>('#preset-tabs .settab').forEach((b) => {
    b.onclick = () => showPresetPane(b.dataset.presetPane);
  });

  try {
    const slotmin = localStorage.getItem('mc_slotmin_v1');
    if (slotmin && parseInt(slotmin, 10) > 0) {
      document.documentElement.style.setProperty('--slotmin', `${parseInt(slotmin, 10)}px`);
    }
  } catch { /* ignore */ }
  restoreUI();

  try {
    const cfg = await backend.config();
    settingsCache = cfg;
    if (cfg.language && I18N[cfg.language]) state.lang = cfg.language;
    if (cfg.accent_color && hexToRgb(cfg.accent_color)) state.accent = cfg.accent_color.toLowerCase();
  } catch { /* defaults */ }
  try { await loadLocales(); } catch { /* fallback to built-in */ }
  applyI18n();
  applyAccent(state.accent);

  await loadVideoPresets();
  await loadConvertPresets();
  await loadMeta();
  cselectSet('quality', qualityOptions(cselectGet('quality')), cselectGet('quality'));
  cselectSet('dl-audio-format', metaCache.audio_formats.map((v) => ({ value: v, label: v })), settingsCache?.audio_format || 'mp3');
  renderSlots();
  pumpQueue();
  syncDlAudioMode();
  // Главная: топбар.
  el('btn-dl-start').onclick = () => { void startDownload(); };
  el('url').addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
      e.preventDefault();
      void startDownload();
    }
  });
  el('btn-dl-settings').onclick = () => {
    const p = el('dlpanel');
    const willShow = p.classList.contains('hidden');
    p.classList.toggle('hidden');
    el('btn-dl-settings').setAttribute('aria-expanded', String(willShow));
    if (willShow) void loadVideoPresets();
  };
  el('btn-dl-save-preset').onclick = () => { void saveCurrentDlAsPreset(); };
  const dlAudioChk = el('dl-audio-only');
  if (dlAudioChk) dlAudioChk.addEventListener('change', () => { syncDlAudioMode(); });

  setupDrop(el('view-home'), (source) => {
    if (/^https?:\/\//i.test(source)) {
      const input = el('url');
      input.value = [input.value.trim(), source].filter(Boolean).join('\n');
      input.focus();
    } else {
      openUniversalWithFile(source);
    }
  }, el('home-empty'));
  setupDrop(el('conv-drop'), (p) => setConvertInput(p));
  wsInit();

  // Ctrl + колесо — размер слотов.
  el('view-home').addEventListener('wheel', (e) => {
    if (!e.ctrlKey) return;
    e.preventDefault();
    const next = Math.min(320, Math.max(140, getSlotMin() + (e.deltaY < 0 ? 15 : -15)));
    document.documentElement.style.setProperty('--slotmin', `${next}px`);
    try { localStorage.setItem('mc_slotmin_v1', String(next)); } catch { /* ignore */ }
  }, { passive: false });

  // Группировка и очистка.
  el('btn-group').onclick = () => {
    const keys = slots.filter((s) => selected.has(s.key))
      .sort((a, b) => a.createdAt - b.createdAt).map((s) => s.key);
    if (keys.length < 2) return;
    groupSeq += 1;
    const g = { id: `g${Date.now()}_${groupSeq}`, name: `${T('groupName')} ${groupSeq}`, createdAt: Date.now() };
    groups.push(g);
    slots.forEach((s) => { if (keys.includes(s.key)) s.groupId = g.id; });
    selected.clear();
    renderSlots();
    persistUI();
    pumpQueue();
  };
  el('btn-clear-done').onclick = () => {
    const drop = new Set(slots.filter(isTerminalSlot).map((s) => s.key));
    slots = slots.filter((s) => !drop.has(s.key));
    renderSlots();
    persistUI();
  };

  // Библиотека.
  el('btn-library-refresh').onclick = () => loadLibrary();
  el('btn-library-up').onclick = () => loadLibrary(libraryFolder.split('/').slice(0, -1).join('/'));

  // Конвертация.
  el('btn-browse-up').onclick = async () => {
    try {
      const data = await backend.browse(currentBrowsePath);
      if (data.parent) loadBrowse(data.parent);
    } catch { /* ignore */ }
  };
  el('btn-browse-refresh').onclick = () => loadBrowse(currentBrowsePath);
  el('btn-convert-start').onclick = async () => {
    const input = el('conv-input').value.trim();
    const preset_id = cselectGet('conv-preset');
    const output = el('conv-output').value.trim();
    if (!input) { toast(T('pickFileFirst'), true); return; }
    if (!preset_id) { toast(T('pickPreset'), true); return; }
    el('btn-convert-start').disabled = true;
    try {
      const { task_id } = await backend.convert({ input, preset_id, output });
      paintConvertTask(task_id, { id: task_id, title: `Convert: ${input}`, status: 'running', stage: T('queued'), progress: 0 });
      subscribeConvert(task_id);
      toast(T('tConvStarted'));
    } catch (e) {
      toast(`${T('tConvFail')}\n${e.message}`, true);
    } finally {
      el('btn-convert-start').disabled = false;
    }
  };

  // История.
  el('btn-history-close').onclick = closeHistory;
  el('drawer-scrim').onclick = closeHistory;
  el('btn-history-clear').onclick = async () => {
    if (!confirm(T('confirmClear'))) return;
    await backend.historyClear();
    loadHistory();
  };

  // Lightbox.
  el('btn-lightbox-close').onclick = closeLightbox;
  // Логи на весь экран.
  el('btn-logviewer-close').onclick = closeLogViewer;
  el('lightbox').addEventListener('click', (e) => {
    if (e.target === el('lightbox')) closeLightbox();
  });

  // Система.
  el('btn-doctor-refresh').onclick = loadDoctor;

  // Пресеты (Ctrl+Shift+I).
  el('btn-presets-refresh').onclick = () => { void loadVideoPresets(); };
  el('btn-presets-create').onclick = () => { void saveCurrentDlAsPreset(); };

  // Пресет-редактор (полноценный как в консоли)
  el('btn-preset-editor-close').onclick = closePresetEditor;
  el('btn-preset-editor-cancel').onclick = closePresetEditor;
  el('btn-preset-editor-save').onclick = () => { void savePresetEditor(); };
  el('preset-editor').addEventListener('click', (e) => {
    if (e.target === el('preset-editor')) closePresetEditor();
  });

  // Палитра команд (Shift+P).
  el('btn-palette-close').onclick = closePalette;
  el('palette').addEventListener('click', (e) => {
    if (e.target === el('palette')) closePalette();
  });
  el('palette-search').addEventListener('input', () => { paletteSel = 0; renderPalette(); });
  el('palette-search').addEventListener('keydown', (e) => {
    if (e.code === 'ArrowDown') { e.preventDefault(); if (paletteSel < paletteItems.length - 1) { paletteSel++; paintPaletteSel(); } }
    else if (e.code === 'ArrowUp') { e.preventDefault(); if (paletteSel > 0) { paletteSel--; paintPaletteSel(); } }
    else if (e.code === 'Enter') { e.preventDefault(); void runPaletteItem(paletteSel); }
  });

  // Консоль (Shift+T).
  el('btn-console-close').onclick = closeConsole;
  el('console').addEventListener('click', (e) => {
    if (e.target === el('console')) closeConsole();
  });
  el('console-in').addEventListener('keydown', (e) => {
    if (e.code === 'Enter') {
      e.preventDefault();
      const v = el('console-in').value;
      el('console-in').value = '';
      consoleHist.push(v);
      consoleHistIdx = consoleHist.length;
      void runConsoleCommand(v);
    } else if (e.code === 'ArrowUp') {
      e.preventDefault();
      if (consoleHistIdx > 0) { consoleHistIdx--; el('console-in').value = consoleHist[consoleHistIdx] || ''; }
    } else if (e.code === 'ArrowDown') {
      e.preventDefault();
      if (consoleHistIdx < consoleHist.length) {
        consoleHistIdx++;
        el('console-in').value = consoleHistIdx < consoleHist.length ? consoleHist[consoleHistIdx] : '';
      }
    }
  });

  // Настройки.
  el('set-accent').addEventListener('input', (e) => {
    const v = e.target.value.trim();
    if (hexToRgb(v)) applyAccent(v);
    else el('accent-prev').style.background = 'transparent';
  });
  el('btn-ffmpeg-check').onclick = () => { void checkFfmpeg(); };
  el('btn-settings-reset').onclick = async () => {
    if (!confirm(T('confirmReset'))) return;
    try {
      settingsCache = await backend.resetConfig();
      setSquareCorners(false);
      if (settingsCache.language && I18N[settingsCache.language]) state.lang = settingsCache.language;
      if (settingsCache.accent_color && hexToRgb(settingsCache.accent_color)) state.accent = settingsCache.accent_color;
      applyI18n();
      applyAccent(state.accent);
      await loadSettings();
      toast(T('tSaved'));
    } catch (e) { toast(`${T('tSaveFail')} ${e.message}`, true); }
  };
  el('btn-settings-save').onclick = async () => {
    if (!settingsCache) return;
    const accentRaw = el('set-accent').value.trim();
    const accent = accentRaw === '' ? state.accent : accentRaw;
    if (!hexToRgb(accent)) { toast(T('tBadAccent'), true); return; }
    applyAccent(accent);
    const cookiesMode = cselectGet('set-cookies-mode');
    const proxyModeRaw = cselectGet('set-proxy-mode');
    const proxyMode = (proxyModeRaw === 'system' || proxyModeRaw === 'custom' || proxyModeRaw === 'none')
      ? proxyModeRaw : (settingsCache.proxy_mode || 'system');
    const cfg = {
      ...settingsCache,
      download_dir: el('set-download-dir').value.trim(),
      language: cselectGet('set-language'),
      user_goal: cselectGet('set-user-goal') || 'editing',
      cookies_mode: cookiesMode || 'none',
      cookies_file: cookiesMode === 'file' ? el('set-cookies-file').value.trim() : (settingsCache.cookies_file || ''),
      cookies_browser: cookiesMode === 'browser' ? (cselectGet('set-cookies-browser') || 'chrome') : (settingsCache.cookies_browser || 'chrome'),
      proxy_mode: proxyMode,
      proxy_url: el('set-proxy-url').value.trim(),
      use_archive: el('set-archive').checked,
      archive_file: el('set-archive-file').value.trim(),
      video_preset: cselectGet('set-video-preset'),
      transcode_mode: cselectGet('set-transcode-mode') || 'embedded',
      audio_format: cselectGet('set-audio-format'),
      sub_langs: el('set-sub-langs').value.trim(),
      thumbnail_format: cselectGet('set-thumb-format') || 'png',
      use_ffmpeg_suffix: el('set-ffmpeg-suffix').checked,
      overwrite_original: el('set-overwrite').checked,
      concurrent_fragments: parseInt(cselectGet('set-fragments'), 10),
      bg_queue_max: parseInt(cselectGet('set-queue-max'), 10),
      no_mtime: el('set-no-mtime').checked,
      windows_filenames: el('set-win-names').checked,
      ffmpeg_path: el('set-ffmpeg-path').value.trim(),
      ffprobe_path: el('set-ffprobe-path').value.trim(),
      show_home_logo: el('set-show-logo').checked,
      accent_color: state.accent,
    };
    try {
      settingsCache = await backend.saveConfig(cfg);
      if (settingsCache.language && I18N[settingsCache.language] && settingsCache.language !== state.lang) {
        state.lang = settingsCache.language;
      }
      applyI18n();
      void checkFfmpeg();
      toast(T('tSaved'));
    } catch (e) { toast(`${T('tSaveFail')} ${e.message}`, true); }
  };
}

// ================= Workspace — Pipeline Builder =================
let wsInput = '';
let wsOpenRequest = 0;
let wsOutput = '';
let wsOps = [];
let wsInspectData = null;
let wsDuration = 0;
const wsTaskIds = new Set();

async function wsRefreshQueue() {
  const box = el('ws-queue');
  if (!box) return;
  try {
    const {tasks} = await backend.tasks();
    box.replaceChildren();
    const relevant = (tasks || []).filter(task => wsTaskIds.has(task.id));
    if (!relevant.length) { box.textContent = '—'; return; }
    for (const task of relevant) {
      const row = document.createElement('div'); row.className='ws-ops-item';
      row.textContent = `#${task.id} · ${task.status} · ${Math.round(task.progress || 0)}% · ${task.target || ''}`;
      box.appendChild(row);
    }
  } catch (e) { box.textContent = e.message; }
}

function wsSeconds(value) {
  const parts = String(value).trim().split(':');
  if (parts.length > 3 || !parts.every(p => /^\d+(?:\.\d+)?$/.test(p))) return NaN;
  return parts.reduce((n, p) => n * 60 + Number(p), 0);
}
function wsTime(seconds) {
  const s = Math.max(0, Number(seconds) || 0);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  return `${String(h).padStart(2,'0')}:${String(m).padStart(2,'0')}:${(s % 60).toFixed(2).padStart(5,'0')}`;
}
async function wsOpenFile(path, project?: MediaPipeline) {
  const candidate = String(path || '').trim();
  if (!candidate) { toast(T('pickFileFirst'), true); return; }
  const request = ++wsOpenRequest;
  try {
    const info = await backend.probe(candidate);
    if (request !== wsOpenRequest) return false;
    if (!(info.streams || []).some(s => s.codec_type === 'video' || s.codec_type === 'audio')) throw new Error('Нет видео или аудио дорожки');
    if (wsInput !== candidate || project) {
      if (wsInput || project) wsOps = project?.operations ?? [];
      wsExtraInputs = project?.inputs.slice(1) ?? [];
      wsProjectOutput = project?.output ?? null;
      wsProjectIdentity = { id: project?.id, name: project?.name };
      el('ws-overwrite').checked = !!project?.output.overwrite;
      el('ws-output').value = project?.output.path || '';
      el('ws-size').value = project?.output.target_megabytes || '';
      el('ws-two-pass').checked = project ? !!project.output.two_pass : true;
      el('ws-cmd-preview').classList.add('hidden');
      el('waveform-plot').replaceChildren();
      el('waveform-plot').classList.add('hidden');
    }
    wsInput = candidate;
    wsInspectData = info;
    wsDuration = Number(info.format?.duration_sec || info.format?.duration || 0);
    el('ws-cut-start').value = '00:00:00';
    el('ws-cut-end').value = wsDuration > 0 ? wsTime(wsDuration) : '';
    el('ws-cut-start-range').value = '0';
    el('ws-cut-end-range').value = '1000';
    el('ws-change-path').value = candidate;
    wsRenderOps();
    void wsProbeSelected(info);
    return true;
  } catch (e) { toast(`${T('cannotOpenFile')} ${e.message}`, true); return false; }
}

const wsOpTypes = [
  { value: 'transcode', label: 'Transcode / Remux' },
  { value: 'aspect', label: 'Aspect & Geometry (16:9 → 9:16)' },
  { value: 'trim', label: 'Trim / Cut' },
  { value: 'mux', label: 'Mux (add audio)' },
  { value: 'audio', label: 'Audio (volume/loudnorm)' },
  { value: 'filter', label: 'Video Filter (eq, blur…)' },
  { value: 'subtitle', label: 'Subtitle burn-in' },
  { value: 'metadata', label: 'Metadata' },
  { value: 'scale', label: 'Scale' },
  { value: 'fps', label: 'FPS' },
];

const wsTagCatalog = [
  {type:'trim', icon:'scissors', ru:'Обрезка', en:'Trim', descRu:'Оставить нужный отрезок видео или аудио', descEn:'Keep a segment of video or audio'},
  {type:'aspect', icon:'frame', ru:'Формат кадра', en:'Aspect ratio', descRu:'Обрезать края или добавить поля', descEn:'Crop edges or add bars'},
  {type:'audio', icon:'volume', ru:'Громкость', en:'Volume', descRu:'Изменить или нормализовать звук', descEn:'Adjust or normalize audio'},
  {type:'transcode', icon:'codecs', ru:'Кодеки', en:'Codecs', descRu:'Выбрать формат файла и кодеки', descEn:'Choose file format and codecs'},
  {type:'filter', icon:'filter', ru:'Фильтры', en:'Filters', descRu:'Видео и аудио фильтры FFmpeg', descEn:'FFmpeg video and audio filters'},
  {type:'mux', icon:'music', ru:'Добавить аудио', en:'Add audio', descRu:'Добавить внешнюю звуковую дорожку', descEn:'Add an external audio track'},
  {type:'subtitle', icon:'subtitles', ru:'Субтитры', en:'Subtitles', descRu:'Встроить или наложить субтитры', descEn:'Embed or burn subtitles'},
  {type:'metadata', icon:'tag', ru:'Данные файла', en:'Metadata', descRu:'Заголовок и исполнитель', descEn:'Title and artist'},
  {type:'scale', icon:'resize', ru:'Размер', en:'Resize', descRu:'Изменить разрешение', descEn:'Change resolution'},
  {type:'concat', icon:'join', ru:'Склейка', en:'Join files', descRu:'Объединить несколько файлов по порядку', descEn:'Join several files in order'},
  {type:'demux', icon:'extract', ru:'Извлечь дорожку', en:'Extract stream', descRu:'Сохранить дорожку в отдельный файл', descEn:'Save one stream as a separate file'},
  {type:'stabilize', icon:'stabilize', ru:'Стабилизация', en:'Stabilise', descRu:'Уменьшить дрожание камеры', descEn:'Reduce camera shake'},
  {type:'fps', icon:'clock', ru:'Частота кадров', en:'Frame rate', descRu:'Изменить FPS', descEn:'Change FPS'},
];
const wsTagLabel = tag => state.lang === 'ru' ? tag.ru : tag.en;
let wsModalType = '';
let wsModalEditing = -1;

function wsTagFields(type, config: Record<string, any> = {}) {
  const field = (key: string, ru: string, en: string, kind='text', value: string | number | boolean = '', options: string[][] = []) => ({key, label:L2(ru,en), kind, value:config[key] ?? value, options});
  switch(type) {
    case 'trim': return [field('start','Начало','Start','text','00:00:00'),field('end','Конец','End','text',wsDuration ? wsTime(wsDuration) : ''),field('mode','Точность','Accuracy','select','reencode',[['reencode',L2('Точно: перекодировать','Accurate: re-encode')],['copy',L2('Быстро: по ключевым кадрам','Fast: keyframes')]])];
    case 'aspect': return [field('ratio','Соотношение W:H','Ratio W:H','text','9:16'),field('mode','Заполнение кадра','Frame fit','select','crop',[['crop',L2('Без полей: обрезать края','Fill: crop edges')],['letterbox',L2('Без потерь: добавить поля','Fit: add bars')],['blur',L2('Размытые поля','Blurred bars')],['stretch',L2('Растянуть','Stretch')]]),field('size_preset','Разрешение','Resolution','select','1080p',[['720p','720p'],['1080p','1080p'],['4k','4K']])];
    case 'audio': return [field('volume','Громкость (1 = исходная)','Volume (1 = original)','number',1),field('normalize','Нормализовать громкость','Normalize loudness','check',false)];
    case 'transcode': return [field('container','Формат файла','File format','select','mp4',[['mp4','MP4'],['mkv','MKV'],['mov','MOV'],['webm','WebM']]),field('vcodec','Видеокодек','Video codec','select','libx264',[['libx264','H.264 (совместимый)'],['libx265','H.265 (меньше файл)'],['libsvtav1','AV1'],['copy',L2('Оставить исходный','Keep original')]]),field('acodec','Аудиокодек','Audio codec','select','aac',[['aac','AAC'],['libopus','Opus'],['copy',L2('Оставить исходный','Keep original')]]),field('crf','Качество (CRF, меньше = лучше)','Quality (CRF, lower = better)','number',20)];
    case 'filter': return [field('vf','Видеофильтр FFmpeg','FFmpeg video filter','text',''),field('af','Аудиофильтр FFmpeg','FFmpeg audio filter','text','')];
    case 'mux': return [field('extra','Путь к аудиофайлу','Audio file path','text',''),field('shortest','Завершить по короткой дорожке','Stop at shortest track','check',true)];
    case 'subtitle': return [field('input','Путь к субтитрам','Subtitle file path','text',''),field('mode','Режим','Mode','select','burn',[['burn',L2('Наложить на видео','Burn into video')],['embed',L2('Встроить дорожкой','Embed as track')]])];
    case 'metadata': return [field('title','Название','Title'),field('artist','Исполнитель','Artist')];
    case 'scale': return [field('width','Ширина','Width','number',1280),field('height','Высота','Height','number',720)];
    case 'concat': return [
      field('inputs', 'Пути по порядку, один на строку', 'Paths in order, one per line', 'textarea', (config.inputs ?? [wsInput, ...wsExtraInputs]).filter(Boolean).join('\n')),
      field('mode', 'Режим', 'Mode', 'select', 'filter', [['filter', L2('С перекодированием', 'Re-encode')], ['demuxer', L2('Без перекодирования', 'Stream copy')]]),
    ].map((item) => item.key === 'inputs' ? { ...item, value: Array.isArray(item.value) ? item.value.join('\n') : item.value } : item);
    case 'demux': return [
      field('stream_type', 'Тип дорожки', 'Stream type', 'select', 'audio', [['audio', L2('Аудио', 'Audio')], ['video', L2('Видео', 'Video')], ['subtitle', L2('Субтитры', 'Subtitles')]]),
      field('stream_index', 'Номер среди дорожек этого типа (с нуля)', 'Index within stream type (zero based)', 'number', 0),
      field('codec', 'Кодек FFmpeg', 'FFmpeg codec', 'text', 'copy'),
      field('output_ext', 'Расширение файла (по желанию)', 'File extension (optional)'),
    ];
    case 'stabilize': return [
      field('shakiness', 'Сила дрожания (1–10)', 'Shakiness (1–10)', 'number', 5),
      field('accuracy', 'Точность (1–15)', 'Accuracy (1–15)', 'number', 15),
    ];
    case 'fps': return [field('fps','Кадров в секунду','Frames per second','number',30)];
    default: return [];
  }
}

function wsOpenTagModal(type, editing = -1) {
  const tag = wsTagCatalog.find(x => x.type === type);
  if (!tag) return;
  if (type === 'aspect' && wsInspectData && !wsInspectData.streams?.some(s=>s.codec_type==='video')) { toast(L2('Нужна видеодорожка','Video track required'),true); return; }
  wsModalType = type; wsModalEditing = editing;
  el('ws-tag-modal-title').textContent = `${tag.icon} ${wsTagLabel(tag)}`;
  el('ws-tag-modal-desc').textContent = state.lang === 'ru' ? tag.descRu : tag.descEn;
  const box = el('ws-tag-modal-fields'); box.replaceChildren();
  const saved = editing >= 0 ? wsOps[editing].config : {};
  const values = {...saved};
  if (type === 'aspect' && saved.ratio_w && saved.ratio_h) values.ratio = `${saved.ratio_w}:${saved.ratio_h}`;
  if (type === 'mux') values.extra = saved.extra_inputs?.[0] || '';
  for (const f of wsTagFields(type, values)) {
    const label=document.createElement('label');
    const caption=document.createElement('span'); caption.textContent=f.label;
    const elementName = f.kind === 'select' || f.kind === 'textarea' ? f.kind : 'input';
    const input: any = document.createElement(elementName);
    input.id=`ws-modal-${f.key}`;
    if (f.kind==='select') {
      f.options.forEach(([value,text])=>{ const option=document.createElement('option'); option.value=value; option.textContent=text; input.appendChild(option); });
      input.value=String(f.value);
    } else if (f.kind==='check') { input.type='checkbox'; input.checked=!!f.value; label.className='ws-check'; }
    else if (f.kind === 'textarea') { input.rows = 5; input.value = String(f.value); }
    else { input.type=f.kind; input.value=String(f.value); if (f.kind==='number') input.step='any'; }
    label.append(caption,input); box.appendChild(label);
  }
  el('btn-ws-tag-add').textContent = editing >= 0 ? L2('Сохранить','Save') : T('wsAdd');
  el('ws-tag-modal').classList.remove('hidden');
  box.querySelector('input, select, textarea')?.focus();
}
function wsCloseTagModal() { el('ws-tag-modal').classList.add('hidden'); wsModalType=''; wsModalEditing=-1; }
function wsSaveTagModal() {
  const type=wsModalType;
  const get=key=>el(`ws-modal-${key}`);
  const cfg: Record<string, any> = { ...wsOps[wsModalEditing]?.config };
  for (const field of wsTagFields(type)) cfg[field.key]=field.kind==='check' ? get(field.key).checked : get(field.key).value.trim();
  if (type==='trim') {
    const start=cfg.start ? wsSeconds(cfg.start) : 0, end=cfg.end ? wsSeconds(cfg.end) : wsDuration;
    if ((!cfg.start && !cfg.end) || !Number.isFinite(start) || start<0 || (cfg.end && (!Number.isFinite(end) || end<=start)) || (wsDuration>0 && (start>=wsDuration || end>wsDuration+0.1))) { toast(L2('Проверьте начало и конец','Check start and end'),true); return; }
  }
  if (type==='aspect') {
    if (!/^\d+:\d+$/.test(cfg.ratio)) { toast(L2('Введите W:H, например 9:16','Enter W:H, e.g. 9:16'),true); return; }
    const [w,h]=cfg.ratio.split(':').map(Number);
    if (w<1 || h<1 || w>100 || h>100) { toast(L2('Некорректное соотношение','Invalid ratio'),true); return; }
    cfg.ratio_w=w; cfg.ratio_h=h; delete cfg.ratio;
  }
  if (type==='audio') { cfg.volume=Number(cfg.volume); if (!Number.isFinite(cfg.volume) || cfg.volume<0 || cfg.volume>10) { toast(L2('Громкость: от 0 до 10','Volume: 0 to 10'),true); return; } }
  if (type==='transcode') {
    cfg.crf=Number(cfg.crf);
    if (!Number.isInteger(cfg.crf) || cfg.crf<0 || cfg.crf>51) { toast('CRF: 0–51',true); return; }
    cfg.crf=String(cfg.crf);
    if (cfg.vcodec==='copy') { delete cfg.crf; cfg.acodec='copy'; }
    else cfg.preset='medium';
  }
  if (type==='mux') { if (!cfg.extra) { toast(L2('Укажите аудиофайл','Choose audio file'),true); return; } cfg.extra_inputs=[cfg.extra]; cfg.acodec='aac'; delete cfg.extra; }
  if (type==='subtitle' && !cfg.input) { toast(L2('Укажите файл субтитров','Choose subtitle file'),true); return; }
  if (type==='filter' && !cfg.vf && !cfg.af) { toast(L2('Укажите фильтр','Enter a filter'),true); return; }
  if (type==='scale') { cfg.width=Number(cfg.width); cfg.height=Number(cfg.height); cfg.algo='lanczos'; if (!Number.isInteger(cfg.width) || !Number.isInteger(cfg.height) || cfg.width<2 || cfg.height<2) { toast(L2('Неверный размер','Invalid size'),true); return; } }
  if (type==='fps') { if (!Number.isFinite(Number(cfg.fps)) || Number(cfg.fps)<=0 || Number(cfg.fps)>240) { toast('FPS: 1–240',true); return; } }
  if (type === 'concat') {
    cfg.inputs = linesOf(cfg.inputs);
    if (cfg.inputs.length < 2) { toast(L2('Выберите хотя бы два файла', 'Choose at least two files'), true); return; }
  }
  if (type === 'demux') {
    cfg.stream_index = Number(cfg.stream_index);
    if (!Number.isInteger(cfg.stream_index) || cfg.stream_index < 0) { toast(L2('Неверный номер дорожки', 'Invalid stream index'), true); return; }
  }
  if (type === 'stabilize') {
    cfg.shakiness = Number(cfg.shakiness);
    cfg.accuracy = Number(cfg.accuracy);
    if (!Number.isInteger(cfg.shakiness) || cfg.shakiness < 1 || cfg.shakiness > 10 ||
        !Number.isInteger(cfg.accuracy) || cfg.accuracy < 1 || cfg.accuracy > 15) {
      toast(L2('Проверьте силу дрожания и точность', 'Check shakiness and accuracy'), true);
      return;
    }
  }
  const op={type,config:cfg};
  if (wsModalEditing>=0) wsOps[wsModalEditing]=op;
  else if (type==='trim' || type==='aspect') { wsOps=wsOps.filter(x=>x.type!==type); if (type==='trim') wsOps.unshift(op); else wsOps.push(op); }
  else wsOps.push(op);
  wsCloseTagModal(); wsRenderOps();
}
function wsRenderTagPalette() {
  const box=el('ws-tag-palette'); if (!box) return;
  box.replaceChildren();
  wsTagCatalog.forEach(tag=>{
    const button=document.createElement('button'); button.className='ws-tag'; button.type='button'; button.draggable=true;
    button.title=state.lang==='ru' ? tag.descRu : tag.descEn;
    const icon = interfaceIcon(tag.icon);
    const label=document.createElement('span'); label.className='ws-tag-name'; label.textContent=wsTagLabel(tag);
    button.append(icon,label);
    button.onclick=()=>wsOpenTagModal(tag.type);
    button.ondragstart=e=>{ e.dataTransfer.setData('application/x-mediacli-tag',tag.type); e.dataTransfer.effectAllowed='copy'; };
    box.appendChild(button);
  });
}

function wsRenderOps() {
  const box = el('ws-ops');
  if (!box) return;
  box.replaceChildren();
  if (!wsOps.length) {
    const hint=document.createElement('span'); hint.className='muted'; hint.textContent=T('wsDropHint'); box.appendChild(hint);
  }
  wsOps.forEach((op, idx) => {
    const tag=wsTagCatalog.find(x=>x.type===op.type);
    const chip=document.createElement('button'); chip.type='button'; chip.className='ws-selected-tag';
    const icon = interfaceIcon(tag?.icon ?? 'gear');
    const name=document.createElement('strong'); name.textContent=tag ? wsTagLabel(tag) : op.type;
    const summary=document.createElement('span'); summary.className='ws-tag-summary';
    if (op.type==='trim') summary.textContent=`${op.config.start || '0'} → ${op.config.end || '∞'}`;
    else if (op.type==='aspect') summary.textContent=`${op.config.ratio_w}:${op.config.ratio_h} · ${op.config.mode}`;
    else if (op.type==='transcode') summary.textContent=`${op.config.container?.toUpperCase() || ''} · ${op.config.vcodec || ''}`;
    else summary.textContent=Object.values(op.config).filter(x=>typeof x==='string').join(' · ').slice(0,48);
    chip.append(icon,name,summary);
    chip.title=L2('Нажмите для настройки · правая кнопка удаляет','Click to edit · right-click removes');
    chip.onclick=()=>tag ? wsOpenTagModal(op.type,idx) : el('btn-editor-json').click();
    chip.oncontextmenu=e=>{ e.preventDefault(); wsOps.splice(idx,1); wsRenderOps(); };
    box.appendChild(chip);
  });
  const inp = el('ws-pipeline-input');
  if (inp) {
    const full = [wsInput, ...wsExtraInputs].filter(Boolean).join('\n');
    inp.textContent = full || T('wsNoFile');
    inp.title = full;
    // also show full path in tooltip to avoid basename-only confusion
    inp.style.wordBreak = 'break-all';
  }
  const out = el('ws-output');
  if (out && !out.value) wsOutput = '';
  // toggle empty vs full editor (Alt+3 universal)
  const empty = el('ws-empty');
  const layout = document.querySelector<HTMLElement>('#view-workspace .ws-layout');
  const showFull = !!wsInput;
  if (empty) empty.classList.toggle('hidden', showFull);
  if (layout) layout.classList.remove('hidden');
}

async function wsLoadBrowse(path) {
  try {
    const data = await backend.browse(path || '');
    if (el('ws-path')) el('ws-path').textContent = data.path;
    const dirsEl = el('ws-dirs');
    const filesEl = el('ws-files');
    if (!dirsEl || !filesEl) return;
    dirsEl.innerHTML = ''; filesEl.innerHTML = '';
    (data.dirs||[]).forEach((d,i)=>{
      const div=document.createElement('div'); div.className='brow'; div.style.setProperty('--i',i);
      div.appendChild(browseLabel(d, 'folder')); div.onclick=()=>wsLoadBrowse(data.path.replace(/\/$/,'')+'/'+d);
      dirsEl.appendChild(div);
    });
    (data.files||[]).forEach((f,i)=>{
      const div=document.createElement('div'); div.className='brow'+(f.is_media?' is_media':''); div.style.setProperty('--i',i);
      const name = browseLabel(f.name, f.is_media ? 'film' : 'file');
      const size=document.createElement('span'); size.className='sz'; size.textContent=`${(f.size/1024/1024).toFixed(1)} MB`;
      div.append(name,size);
      div.onclick=()=>{ void wsOpenFile(data.path.replace(/\/$/,'')+'/'+f.name); };
      filesEl.appendChild(div);
    });
  } catch(e){ toast(e.message,true); }
}

async function wsProbeSelected(initialInfo = null) {
  const input = wsInput;
  if (!input) return;
  try {
    const info = initialInfo || await backend.probe(input);
    if (input !== wsInput) return;
    wsInspectData = info;
    wsRenderInspector('streams');
    // preview info + video/audio preview (right independent)
    const pi = el('ws-preview-info');
    if (pi) pi.textContent = `${info.format.format_name||''} ${info.format.duration||''}s — ${info.streams.length} streams — ${wsInput}`;
    // update preview player on right (independent of menu)
    const isVideo = info.streams.some(s=>s.codec_type==='video');
    const isAudio = !isVideo && info.streams.some(s=>s.codec_type==='audio');
    const vEl = el('ws-video'), aEl = el('ws-audio'), wrap = el('ws-preview-wrap');
    const fileUrl = backend.mediaUrl(wsInput);
    // Try to load original file for instant preview
    if (isVideo && vEl) {
      vEl.src = fileUrl;
      vEl.classList.remove('hidden');
      if (aEl) aEl.classList.add('hidden');
      if (wrap) wrap.classList.add('hidden');
      vEl.load();
    } else if (isAudio && aEl) {
      aEl.src = fileUrl;
      aEl.classList.remove('hidden');
      if (vEl) vEl.classList.add('hidden');
      if (wrap) wrap.classList.add('hidden');
      aEl.load();
    }
    // also update full inspector in center
    const full = el('ws-inspector-full');
    if (full) full.textContent = JSON.stringify(info,null,2);
  } catch(e){
    const pre = el('ws-inspector');
    if (pre) pre.textContent = 'Probe failed: '+e.message;
  }
}

function wsRenderInspector(tab) {
  const pre = el('ws-inspector');
  const full = el('ws-inspector-full');
  if (!wsInspectData) {
    if(pre) pre.textContent='No file selected';
    if(full) full.textContent='No file';
    return;
  }
  document.querySelectorAll<HTMLElement>('.ws-ins-tab').forEach(b=>b.classList.toggle('active', b.dataset.tab===tab));
  let txt='';
  if (tab==='streams') {
    txt = wsInspectData.streams.map(s=>`[${s.index} ${s.codec_type}] ${s.codec_name} ${s.width? s.width+'x'+s.height:''} ${s.language||''} ${s.pix_fmt||''}`).join('\n');
  } else if (tab==='format') {
    const f=wsInspectData.format;
    txt = `Format: ${f.format_name} (${f.format_long_name})\nDuration: ${f.duration} (${f.duration_sec})\nSize: ${f.size}\nBitrate: ${f.bit_rate}\nTags: ${JSON.stringify(f.tags||{},null,2)}`;
  } else {
    txt = JSON.stringify(wsInspectData,null,2);
  }
  if (pre) pre.textContent = txt;
  if (full) full.textContent = txt;
}

function wsBuildPayload(input = wsInput, includeAdditionalInputs = true): MediaPipeline | null {
  if (!input) { toast(T('pickFileFirst'), true); return null; }
  if (!wsOps.length && !Number(el('ws-size').value)) { toast(T('chooseEditorAction'), true); return null; }
  const sizeControl: HTMLInputElement = el('ws-size');
  if (!sizeControl.validity.valid) { sizeControl.reportValidity(); return null; }
  return {
    inputs: includeAdditionalInputs ? [input, ...wsExtraInputs] : [input],
    operations: wsOps.map((op) => ({ type: op.type, config: op.config })),
    output: {
      ...wsProjectOutput,
      path: el('ws-output').value.trim(),
      overwrite: el('ws-overwrite').checked,
      target_megabytes: Number(sizeControl.value),
      two_pass: el('ws-two-pass').checked,
    },
    id: wsProjectIdentity.id,
    name: wsProjectIdentity.name || 'workspace-pipeline',
  };
}

async function wsShowCommand() {
  const payload = wsBuildPayload(); if (!payload) return;
  try {
    const res = await backend.pipelineDryRun(payload);
    const pre = el('ws-cmd-preview');
    pre.classList.remove('hidden');
    pre.textContent = (res.commands||[]).join('\n');
  } catch(e){ toast(e.message,true); }
}

async function wsRun() {
  const payload = wsBuildPayload(); if (!payload) return;
  try {
    const res = await backend.pipelineRun(payload);
    (res.task_ids || []).forEach(id => wsTaskIds.add(id));
    toast(T('exportStarted'));
    void wsRefreshQueue();
  } catch(e){ toast(e.message,true); }
}

function wsInit() {
  if (!el('ws-add-op')) return;
  wsRenderTagPalette();
  const drop=el('ws-ops');
  drop.addEventListener('dragover',e=>{ e.preventDefault(); e.stopPropagation(); drop.classList.add('drag-over'); });
  drop.addEventListener('dragleave',()=>drop.classList.remove('drag-over'));
  drop.addEventListener('drop',e=>{
    e.preventDefault(); e.stopPropagation(); drop.classList.remove('drag-over');
    const type=e.dataTransfer.getData('application/x-mediacli-tag');
    if (type) wsOpenTagModal(type);
  });
  el('btn-ws-tag-cancel').onclick=wsCloseTagModal;
  el('btn-ws-tag-add').onclick=wsSaveTagModal;
  el('ws-tag-modal').addEventListener('click',e=>{ if (e.target.id==='ws-tag-modal') wsCloseTagModal(); });
  cselectInit('ws-add-op');
  cselectSet('ws-add-op', wsOpTypes.map(o=>({value:o.value,label:o.label})), 'transcode');
  // new form selects
  if (el('ws-v-container')) { cselectInit('ws-v-container'); cselectSet('ws-v-container', [{value:'mp4',label:'mp4'},{value:'mkv',label:'mkv'},{value:'mov',label:'mov'},{value:'webm',label:'webm'}], 'mp4'); }
  if (el('ws-v-codec')) { cselectInit('ws-v-codec'); cselectSet('ws-v-codec', [{value:'libx264',label:'libx264'},{value:'libx265',label:'libx265'},{value:'libsvtav1',label:'libsvtav1'},{value:'copy',label:'copy (remux)'}], 'libx264'); }
  if (el('ws-aspect-mode')) { cselectInit('ws-aspect-mode'); cselectSet('ws-aspect-mode', [{value:'crop',label:'crop'},{value:'letterbox',label:'letterbox'},{value:'blur',label:'blur'},{value:'stretch',label:'stretch'}], 'crop'); }
  if (el('ws-subs-mode')) { cselectInit('ws-subs-mode'); cselectSet('ws-subs-mode', [{value:'burn',label:'burn-in'},{value:'embed',label:'embed'},{value:'extract',label:'extract'}], 'burn'); }
  el('btn-ws-open').onclick = () => { void wsOpenFile(el('ws-open-path').value); };
  el('ws-open-path').addEventListener('keydown', e => { if (e.key === 'Enter') void wsOpenFile(e.target.value); });
  el('btn-ws-change').onclick = () => { void wsOpenFile(el('ws-change-path').value); };
  el('ws-change-path').addEventListener('keydown', e => { if (e.key === 'Enter') void wsOpenFile(e.target.value); });
  el('ws-aspect-preset').onchange = e => {
    const custom = e.target.value === 'custom';
    el('ws-aspect-ratio').classList.toggle('hidden', !custom);
    if (!custom) el('ws-aspect-ratio').value = e.target.value;
  };
  const setFromPlayer = id => {
    const player = el('ws-video').classList.contains('hidden') ? el('ws-audio') : el('ws-video');
    el(id).value = wsTime(player.currentTime || 0);
  };
  el('btn-ws-set-start').onclick = () => setFromPlayer('ws-cut-start');
  el('btn-ws-set-end').onclick = () => setFromPlayer('ws-cut-end');
  for (const [rangeId, fieldId] of [['ws-cut-start-range','ws-cut-start'], ['ws-cut-end-range','ws-cut-end']]) {
    el(rangeId).oninput = e => { if (wsDuration > 0) el(fieldId).value = wsTime(wsDuration * Number(e.target.value) / 1000); };
    el(fieldId).onchange = e => { const n=wsSeconds(e.target.value); if (wsDuration > 0 && Number.isFinite(n)) el(rangeId).value = String(Math.max(0,Math.min(1000,Math.round(n/wsDuration*1000)))); };
  }
  el('btn-ws-add').onclick = () => wsOpenTagModal(cselectGet('ws-add-op'));
  el('btn-ws-show-cmd').onclick = wsShowCommand;
  el('btn-ws-run').onclick = wsRun;
  el('btn-ws-preview').onclick = async ()=>{
    const payload = wsBuildPayload(); if (!payload) return;
    try {
      const res = await backend.pipelinePreview({ ...payload, duration: 5 });
      const isVideo = wsInspectData?.streams?.some(s=>s.codec_type==='video');
      const player = el(isVideo ? 'ws-video' : 'ws-audio');
      const other = el(isVideo ? 'ws-audio' : 'ws-video');
      if (player && res.preview_path) {
        player.src = backend.mediaUrl(res.preview_path); player.classList.remove('hidden');
        other.classList.add('hidden'); el('ws-preview-wrap').classList.add('hidden');
        player.load(); player.play().catch(()=>{});
      }
      toast('Preview generated');
    } catch(e){ toast(e.message,true); }
  };
  el('btn-ws-original').onclick = () => { void wsProbeSelected(); };
  el('btn-ws-queue-refresh').onclick = () => { void wsRefreshQueue(); };
  setInterval(() => {
    if (!el('view-workspace').classList.contains('hidden') && wsTaskIds.size) void wsRefreshQueue();
  }, 3000);
  el('btn-ws-probe').onclick = () => { void wsProbeSelected(); };
  el('btn-ws-refresh').onclick = ()=>wsLoadBrowse('');
  document.querySelectorAll<HTMLElement>('.ws-ins-tab').forEach(b=>b.onclick=()=>wsRenderInspector(b.dataset.tab));
  el('btn-ws-copy-ffprobe').onclick = ()=>{
    if(!wsInput) return; const cmd = `ffprobe -v quiet -print_format json -show_format -show_streams -show_chapters "${wsInput}"`;
    navigator.clipboard.writeText(cmd).then(()=>toast('Copied')).catch(()=>toast(cmd));
  };
  const btnCopy2 = el('btn-ws-copy-ffprobe2');
  if (btnCopy2) btnCopy2.onclick = ()=> el('btn-ws-copy-ffprobe').click();
  // per-section Add buttons with own menus (forms)
  const addVideo = el('btn-ws-add-video');
  if (addVideo) addVideo.onclick = ()=>{
    const container = cselectGet('ws-v-container')||'mp4';
    const vcodec = cselectGet('ws-v-codec')||'libx264';
    const crf = (el('ws-v-crf')?.value.trim()||'18');
    const preset = (el('ws-v-preset')?.value.trim()||'medium');
    wsOps.push({type:'transcode', config:{ container, vcodec, acodec:'aac', crf, preset, pix_fmt:'yuv420p' }});
    wsRenderOps(); toast('Видео добавлено в Pipeline');
  };
  const addAudio = el('btn-ws-add-audio');
  if (addAudio) addAudio.onclick = ()=>{
    const volStr = el('ws-a-vol')?.value.trim()||'';
    let vol; if(volStr) vol=parseFloat(volStr);
    const norm = !!el('ws-a-norm')?.checked;
    wsOps.push({type:'audio', config:{ volume:vol, normalize:norm }});
    wsRenderOps(); toast('Аудио добавлено');
  };
  const addMux = el('btn-ws-add-mux');
  if (addMux) addMux.onclick = ()=>{
    const extra = el('ws-a-extra')?.value.trim()||''; if(!extra){ toast('Укажи путь к аудио',true); return; }
    const shortest = !!el('ws-a-shortest')?.checked;
    wsOps.push({type:'mux', config:{ extra_inputs:[extra], shortest }});
    wsRenderOps(); toast('Mux добавлен');
  };
  const addTrim = el('btn-ws-add-trim');
  if (addTrim) addTrim.onclick = ()=>{
    const s = el('ws-cut-start')?.value.trim()||''; const e = el('ws-cut-end')?.value.trim()||'';
    const start = s ? wsSeconds(s) : 0, end = e ? wsSeconds(e) : wsDuration;
    if (!Number.isFinite(start) || start < 0 || (e && (!Number.isFinite(end) || end <= start)) || (!s && !e)) {
      toast('Проверьте начало и конец обрезки', true); return;
    }
    if (wsDuration > 0 && (start >= wsDuration || (e && end > wsDuration + 0.1))) { toast('Время за пределами файла', true); return; }
    wsOps = wsOps.filter(op => op.type !== 'trim');
    wsOps.unshift({type:'trim', config:{ start:s, end:e, mode:el('ws-cut-copy').checked ? 'copy' : 'reencode' }});
    wsRenderOps(); toast('Обрезка добавлена');
  };
  const addAspect = el('btn-ws-add-aspect');
  if (addAspect) addAspect.onclick = ()=>{
    if (!wsInspectData?.streams?.some(s=>s.codec_type==='video')) { toast('Для аудио соотношение сторон недоступно',true); return; }
    const ratio = el('ws-aspect-preset').value === 'custom' ? el('ws-aspect-ratio').value.trim() : el('ws-aspect-preset').value;
    if (!/^\d+:\d+$/.test(ratio)) { toast('Формат: W:H, например 9:16',true); return; }
    const [w,h]=ratio.split(':').map(Number);
    if (w < 1 || h < 1 || w > 100 || h > 100) { toast('Укажите отношение от 1:1 до 100:100',true); return; }
    const mode = cselectGet('ws-aspect-mode')||'crop';
    wsOps = wsOps.filter(op => op.type !== 'aspect');
    wsOps.push({type:'aspect', config:{ ratio_w:w, ratio_h:h, mode, size_preset:el('ws-aspect-resolution').value }});
    wsRenderOps(); toast('Aspect добавлен');
  };
  const addFilter = el('btn-ws-add-filter');
  if (addFilter) addFilter.onclick = ()=>{
    const vf = el('ws-filter-vf')?.value.trim()||''; const af = el('ws-filter-af')?.value.trim()||'';
    if(!vf && !af){ toast('Укажи VF/AF',true); return; }
    wsOps.push({type:'filter', config:{ vf, af }});
    wsRenderOps(); toast('Filter добавлен');
  };
  const addSubs = el('btn-ws-add-subs');
  if (addSubs) addSubs.onclick = ()=>{
    const mode = cselectGet('ws-subs-mode')||'burn'; const file = el('ws-subs-file')?.value.trim()||'';
    if(!file){ toast('Укажи файл субтитров',true); return; }
    wsOps.push({type:'subtitle', config:{ mode, input:file }});
    wsRenderOps(); toast('Subtitle добавлен');
  };
  const addMeta = el('btn-ws-add-meta');
  if (addMeta) addMeta.onclick = ()=>{
    const title = el('ws-meta-title')?.value.trim()||''; const artist = el('ws-meta-artist')?.value.trim()||'';
    wsOps.push({type:'metadata', config:{ title, artist }});
    wsRenderOps(); toast('Metadata добавлен');
  };
  // drag into pipeline
  const wsCard = el('view-workspace');
  if (wsCard) setupDrop(wsCard, (p)=>{ void wsOpenFile(p); });
  wsLoadBrowse('');
  // sidebar navigation
  document.querySelectorAll<HTMLElement>('.ws-nav').forEach(btn=>{
    btn.onclick = ()=>{
      document.querySelectorAll<HTMLElement>('.ws-nav').forEach(b=>b.classList.remove('active'));
      btn.classList.add('active');
      const sec = btn.dataset.ws;
      document.querySelectorAll<HTMLElement>('[id^=ws-section-]').forEach(s=>s.classList.add('hidden'));
      const target = el('ws-section-'+sec);
      if (target) target.classList.remove('hidden');
      // file section is default composite, ensure grid visible
      if (sec==='file') {
        // show file grid already inside ws-section-file
      }
    };
  });
}
// helper for sidebar quick add
function wsQuickAdd(type){
  cselectSet('ws-add-op', wsOpTypes.map(o=>({value:o.value,label:o.label})), type);
  el('btn-ws-add').click();
}

function subscribeConvert(id) {
  const onSnap = (snap) => paintConvertTask(id, snap);
  if (MOCK) {
    mockApi.subscribe(id, onSnap);
    return;
  }
  const es = new EventSource(backend.eventsUrl(id));
  es.onmessage = (ev) => {
    try {
      const snap = JSON.parse(ev.data);
      onSnap(snap);
      if (TERMINAL.includes(snap.status)) es.close();
    } catch { /* keep-alive */ }
  };
  es.onerror = () => {
    es.close();
    pollTaskUntilTerminal(id, onSnap);
  };
}

init();
