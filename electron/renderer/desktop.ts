const desktopLabels: Record<string, [string, string]> = {
  close: ['Закрыть', 'Close'],
  navigation: ['Разделы MediaGUI', 'MediaGUI sections'],
  slotsTitle: ['Загрузки', 'Downloads'],
  taskQueue: ['Очередь задач', 'Task queue'],
  libraryTitle: ['Библиотека', 'Library'],
  editorTitle: ['Редактор', 'Editor'],
  convertTitle: ['Конвертация', 'Convert'],
  presetsTitle: ['Пресеты загрузок', 'Download presets'],
  historyNav: ['История', 'History'],
  systemTitle: ['Система', 'System'],
  settingsTitle: ['Настройки', 'Settings'],
  downloadLinks: ['Ссылки для загрузки', 'Download links'],
  downloadLinksHint: ['Вставьте одну или несколько ссылок', 'Paste one or more links'],
  pasteLinks: ['Вставить', 'Paste'],
  invalidDownloadLink: ['Укажите ссылки, которые начинаются с http:// или https://.', 'Enter links that start with http:// or https://.'],
  downloadOverrides: ['Дополнительные параметры (JSON)', 'Extra options (JSON)'],
  downloadOverridesHint: ['Поля MediaCLI для текущей загрузки', 'MediaCLI fields for this download'],
  invalidOverrides: ['Введите параметры в виде JSON-объекта.', 'Enter the options as a JSON object.'],
  ffprobePath: ['Путь к ffprobe', 'Path to ffprobe'],
  updateDownloader: ['Установить или обновить yt-dlp', 'Install or update yt-dlp'],
  downloaderUpdated: ['yt-dlp готов к работе', 'yt-dlp is ready'],
  requiredTool: ['обязательный', 'required'],
  optionalTool: ['дополнительный', 'optional'],
  toolFound: ['Найден', 'Found'],
  toolMissing: ['Не найден', 'Missing'],
  wholePlaylist: ['Скачать плейлист целиком', 'Download entire playlist'],
  downloadMode: ['Скачать', 'Download'],
  downloadMedia: ['По пресету', 'Use preset'],
  downloadAudio: ['Только аудио', 'Audio only'],
  downloadCoverPng: ['Обложка PNG', 'PNG thumbnail'],
  downloadCoverJpg: ['Обложка JPG', 'JPG thumbnail'],
  downloadCoverWebp: ['Обложка WebP', 'WebP thumbnail'],
  destinationOverride: ['Папка для этой загрузки', 'Folder for this download'],
  defaultDestination: ['Папка из настроек', 'Folder from settings'],
  chooseFolder: ['Выбрать папку', 'Choose folder'],
  noDownloads: ['Загрузок пока нет', 'No downloads yet'],
  downloadEmptyHint: ['Добавьте ссылки выше или перетащите медиафайл в окно редактора.', 'Add links above, or drop a media file to open it in the editor.'],
  taskFilter: ['Фильтр по статусу', 'Filter by status'],
  allTasks: ['Все', 'All'],
  activeTasks: ['В работе', 'In progress'],
  finishedTasks: ['Готовые', 'Completed'],
  problemTasks: ['С ошибками и отменённые', 'Failed and cancelled'],
  emptyQueue: ['Очередь пуста', 'The queue is empty'],
  noMatches: ['Ничего не найдено', 'Nothing found'],
  retryTask: ['Повторить', 'Retry'],
  taskLog: ['Журнал задачи', 'Task log'],
  noLog: ['Журнал пока пуст', 'No log entries yet'],
  statusQueued: ['В очереди', 'Queued'],
  statusRunning: ['В работе', 'Running'],
  statusDone: ['Готово', 'Completed'],
  statusFailed: ['Ошибка', 'Failed'],
  statusCancelled: ['Отменено', 'Cancelled'],
  statusInterrupted: ['Прервано', 'Interrupted'],
  parentFolder: ['На уровень выше', 'Parent folder'],
  searchLibrary: ['Поиск по имени файла', 'Search by filename'],
  editMedia: ['Открыть в редакторе', 'Open in editor'],
  squareCorners: ['Прямые углы', 'Square corners'],
  openMedia: ['Выбрать медиафайлы', 'Choose media files'],
  importProject: ['Открыть проект', 'Open project'],
  saveProject: ['Сохранить проект', 'Save project'],
  invalidProject: ['Некорректный проект MediaCLI / MediaGUI', 'Invalid MediaCLI / MediaGUI project'],
  cannotOpenFile: ['Не удалось открыть файл.', 'Could not open file.'],
  chooseEditorAction: ['Добавьте действие или задайте размер результата.', 'Add an action or specify an output size.'],
  exportOptions: ['Параметры вывода', 'Output options'],
  targetSize: ['Целевой размер, МБ', 'Target size, MB'],
  twoPass: ['Два прохода', 'Two-pass encoding'],
  overwriteResult: ['Перезаписать существующий результат', 'Overwrite existing output'],
  exportStarted: ['Экспорт добавлен в очередь', 'Export added to the queue'],
  batchTitle: ['Пакетный экспорт', 'Batch export'],
  batchHint: ['Текущие действия редактора применятся к каждому файлу.', 'Apply the current editor actions to each file.'],
  batchFiles: ['Пути к входным файлам, по одному на строку', 'Input paths, one per line'],
  batchDestination: ['Папка экспорта', 'Export folder'],
  batchTemplate: ['Шаблон имени файла', 'Filename template'],
  skipInvalid: ['Пропускать файлы с ошибками', 'Skip invalid files'],
  checkBatch: ['Проверить', 'Validate'],
  rangesTitle: ['Экспорт фрагментов', 'Export ranges'],
  rangesHint: ['Начало..конец, один фрагмент на строку', 'Start..end, one range per line'],
  rangesJoin: ['Склеить в один файл', 'Join into one file'],
  waveformTitle: ['Звуковая волна', 'Audio waveform'],
  waveformStart: ['Начало, секунды', 'Start, seconds'],
  showWaveform: ['Показать 60 секунд', 'Show 60 seconds'],
  projectActions: ['Действия проекта (JSON)', 'Project operations (JSON)'],
  editJson: ['Править JSON', 'Edit JSON'],
  actionPresets: ['Наборы действий', 'Action presets'],
  actionPresetName: ['Название набора', 'Preset name'],
  nameRequired: ['Введите название.', 'Enter a name.'],
  saveNewPreset: ['Сохранить текущие действия', 'Save current actions'],
  applyPreset: ['Применить набор', 'Apply preset'],
};

function desktopText(key: string, language: string) {
  return desktopLabels[key]?.[language === 'ru' ? 0 : 1];
}

function updateAppNavigation() {
  document.querySelectorAll<HTMLButtonElement>('.app-nav [data-view]').forEach((button) => {
    if (button.dataset.view === currentView) {
      button.setAttribute('aria-current', 'page');
      el('page-title').textContent = button.textContent.trim();
    } else {
      button.removeAttribute('aria-current');
    }
  });
}

function setSquareCorners(enabled: boolean) {
  document.documentElement.classList.toggle('square-corners', enabled);
  el('set-square-corners').checked = enabled;
  try { localStorage.setItem('mediagui_square_corners', String(enabled)); } catch { /* volatile session */ }
}

function linesOf(value: string): string[] {
  return value.split(/\r?\n/).map((line) => line.trim()).filter(Boolean);
}

function fileInDirectory(directory: string, name: string) {
  const separator = directory.includes('\\') ? '\\' : '/';
  return directory.replace(/[\\/]+$/, '') + separator + name;
}

function filterLibrary() {
  const query = el('library-search').value.trim().toLocaleLowerCase();
  const cards = document.querySelectorAll<HTMLElement>('#library [data-filename], #library-folders [data-filename]');
  let visible = 0;
  cards.forEach((card) => {
    const matches = card.dataset.filename.toLocaleLowerCase().includes(query);
    card.classList.toggle('hidden', !matches);
    if (matches) visible += 1;
  });
  el('library-no-matches').classList.toggle('hidden', cards.length === 0 || visible > 0);
}

const statusTranslation = {
  waiting: 'statusQueued', queued: 'statusQueued',
  active: 'statusRunning', running: 'statusRunning',
  done: 'statusDone', failed: 'statusFailed',
  cancelled: 'statusCancelled', interrupted: 'statusInterrupted',
};

function taskStatus(status: string) {
  return statusTranslation[status] ? T(statusTranslation[status]) : status;
}

function matchesTaskFilter(status: string, filter: string) {
  if (filter === 'active') return !TERMINAL.includes(status);
  if (filter === 'done') return status === 'done';
  if (filter === 'issues') return TERMINAL.includes(status) && status !== 'done';
  return true;
}

async function runDesktopAction(button: HTMLButtonElement, run: () => unknown) {
  button.disabled = true;
  const dialogError = button.closest('dialog')?.querySelector<HTMLElement>('.dialog-error');
  if (dialogError) dialogError.hidden = true;
  try {
    await run();
  } catch (error) {
    if (dialogError) {
      dialogError.textContent = error.message;
      dialogError.hidden = false;
    } else {
      toast(error.message, true);
    }
  } finally {
    button.disabled = false;
  }
}

function taskButton(label: string, run: () => unknown) {
  const button = document.createElement('button');
  button.className = 'btn small';
  button.type = 'button';
  button.textContent = label;
  button.onclick = () => { void runDesktopAction(button, run); };
  return button;
}

let queueRefreshing = false;
let queueSignature = '';
let queueLogId: number | null = null;
let queueLogRefreshing = false;

async function refreshTaskQueue(force = false) {
  if (queueRefreshing) return;
  queueRefreshing = true;
  const box: HTMLElement = el('queue-list');
  try {
    const { tasks } = await backend.tasks();
    if (currentView !== 'queue') return;
    const filter = el('queue-filter').value;
    const visible: TaskSnapshot[] = tasks.filter((task) => matchesTaskFilter(task.status, filter));
    visible.sort((first, second) => second.id - first.id);
    const signature = JSON.stringify([filter, state.lang, tasks.length, visible.map(({ id, status, stage, progress, target, title, source }) =>
      [id, status, stage, progress, target, title, source])]);
    if (!force && signature === queueSignature) return;
    const focus = (document.activeElement as HTMLElement)?.dataset.queueAction;
    box.replaceChildren();
    queueSignature = signature;
    if (!visible.length) {
      const empty = document.createElement('p');
      empty.className = 'muted empty-panel';
      empty.textContent = T(tasks.length ? 'noMatches' : 'emptyQueue');
      box.appendChild(empty);
      return;
    }

    for (const task of visible) {
      const row = document.createElement('article');
      row.className = 'queue-row card';
      const copy = document.createElement('div');
      copy.className = 'queue-description';
      const title = document.createElement('strong');
      title.textContent = task.title === 'Download' ? task.source : (task.title || task.source || `#${task.id}`);
      const source = document.createElement('div');
      source.className = 'muted small';
      source.textContent = task.target || task.source;
      source.title = source.textContent;
      copy.append(title, source);

      const meter = document.createElement('div');
      meter.className = 'queue-progress';
      const status = document.createElement('span');
      status.textContent = `${taskStatus(task.status)} · ${Math.round(task.progress || 0)}%`;
      status.title = task.stage || '';
      const progress = document.createElement('progress');
      progress.max = 100;
      progress.value = task.progress || 0;
      progress.setAttribute('aria-label', status.textContent);
      meter.append(status, progress);

      const actions = document.createElement('div');
      actions.className = 'row queue-actions';
      const log = taskButton(T('taskLog'), () => {
        queueLogId = task.id;
        el('queue-log').textContent = T('loading');
        el('queue-log-dialog').showModal();
        return refreshQueueLog();
      });
      log.dataset.queueAction = `${task.id}:log`;
      actions.appendChild(log);
      if (!TERMINAL.includes(task.status)) {
        const cancel = taskButton(T('cancel'), async () => {
          await backend.cancel(task.id);
          await refreshTaskQueue(true);
        });
        cancel.dataset.queueAction = `${task.id}:cancel`;
        actions.appendChild(cancel);
      } else if (task.status !== 'done') {
        const retry = taskButton(T('retryTask'), async () => {
          await backend.retryTask(task.id);
          el('queue-filter').value = 'all';
          await refreshTaskQueue(true);
        });
        retry.dataset.queueAction = `${task.id}:retry`;
        actions.appendChild(retry);
      }
      row.append(copy, meter, actions);
      box.appendChild(row);
    }
    if (focus) box.querySelector<HTMLButtonElement>(`[data-queue-action="${focus}"]`)?.focus({ preventScroll: true });
  } catch (error) {
    if (currentView === 'queue') {
      queueSignature = '';
      box.textContent = error.message;
    }
  } finally {
    queueRefreshing = false;
  }
}

async function refreshQueueLog() {
  if (queueLogId === null || queueLogRefreshing) return;
  const id = queueLogId;
  queueLogRefreshing = true;
  try {
    const task = await backend.task(id);
    if (queueLogId === id) el('queue-log').textContent = task.log_tail?.join('\n') || T('noLog');
  } catch (error) {
    if (queueLogId === id) el('queue-log').textContent = error.message;
  } finally {
    queueLogRefreshing = false;
  }
}

let wsExtraInputs: string[] = [];
let wsProjectOutput: MediaPipeline['output'] | null = null;
let wsProjectIdentity: Pick<MediaPipeline, 'id' | 'name'> = {};

function parseOperations(operations: unknown): MediaPipeline['operations'] {
  if (!Array.isArray(operations) || operations.some((operation) =>
    !operation || typeof operation.type !== 'string' || !operation.type ||
    !operation.config || typeof operation.config !== 'object' || Array.isArray(operation.config))) {
    throw new Error(T('invalidProject'));
  }
  return operations;
}

function parseGuiProject(text: string): MediaPipeline {
  const project = JSON.parse(text);
  if (!project || !Array.isArray(project.inputs) || !project.inputs.length ||
      !project.inputs.every((input) => typeof input === 'string' && input.trim())) {
    throw new Error(T('invalidProject'));
  }
  const output = project.output ?? {};
  if (typeof output !== 'object' || Array.isArray(output) ||
      (output.path != null && typeof output.path !== 'string') ||
      (output.dir != null && typeof output.dir !== 'string') ||
      (output.overwrite != null && typeof output.overwrite !== 'boolean') ||
      (output.two_pass != null && typeof output.two_pass !== 'boolean') ||
      (output.target_megabytes != null && (typeof output.target_megabytes !== 'number' || output.target_megabytes < 0))) {
    throw new Error(T('invalidProject'));
  }
  return {
    id: typeof project.id === 'string' ? project.id : undefined,
    name: typeof project.name === 'string' ? project.name : undefined,
    inputs: project.inputs,
    operations: parseOperations(project.operations ?? []),
    output: { path: '', overwrite: false, ...output },
  };
}

async function fillFromPicker(id: string, kind: 'files' | 'folder') {
  const paths = await window.mediacliShell.pick(kind);
  if (paths.length) el(id).value = kind === 'files' ? paths.join('\n') : paths[0];
}

async function runBatch(dryRun: boolean) {
  const inputs = [...new Set(linesOf(el('batch-files').value))];
  if (!inputs.length) { toast(T('batchFiles'), true); return; }
  const pipeline = wsBuildPayload(inputs[0], false);
  if (!pipeline) return;
  const output_dir = el('batch-dir').value.trim();
  const output_template = el('batch-template').value.trim();
  const skip_invalid = el('batch-skip').checked;
  const payload = { inputs, pipeline, output_dir, output_template, skip_invalid, dry_run: true };
  const check: HTMLButtonElement = el('btn-batch-check');
  const run: HTMLButtonElement = el('btn-batch-run');
  if (check.disabled || run.disabled) return;
  check.disabled = run.disabled = true;
  const result = el('batch-report');
  result.textContent = T('loading');
  try {
    const report = await backend.batch(payload);
    result.replaceChildren();
    for (const item of report.items) {
      const line = document.createElement('div');
      line.className = item.valid ? '' : 'ff-bad';
      line.textContent = `${item.input} → ${item.valid ? item.output : item.error}`;
      result.appendChild(line);
    }
    if (dryRun || !report.valid_count || (report.invalid_count && !skip_invalid)) return;
    await backend.batch({ ...payload, dry_run: false });
    el('batch-dialog').close();
    showView('queue');
    toast(T('exportStarted'));
  } catch (error) {
    result.textContent = error.message;
  } finally {
    check.disabled = run.disabled = false;
  }
}

async function openActionPresets() {
  const select: HTMLSelectElement = el('action-preset-select');
  const { presets } = await backend.mediaPresets();
  select.replaceChildren();
  for (const preset of presets) {
    const option = document.createElement('option');
    option.value = preset.id;
    option.textContent = preset.name || preset.id;
    select.appendChild(option);
  }
  el('btn-apply-action-preset').onclick = () => {
    const preset = presets.find((entry) => entry.id === select.value);
    if (!preset) return;
    wsOps = structuredClone(preset.operations);
    wsRenderOps();
    el('action-presets-dialog').close();
  };
  el('btn-apply-action-preset').disabled = presets.length === 0;
  el('save-action-preset').disabled = wsOps.length === 0;
  el('action-presets-dialog').showModal();
}

function initDesktop() {
  document.querySelectorAll<HTMLButtonElement>('.app-nav [data-view]').forEach((button) => {
    button.onclick = () => showView(button.dataset.view);
  });
  document.querySelectorAll<HTMLButtonElement>('dialog').forEach((dialog) => {
    dialog.addEventListener('keydown', (event) => event.stopPropagation());
  });
  el('nav-history').onclick = openHistory;
  el('nav-commands').onclick = openPalette;
  el('download-filter').onchange = () => renderSlots();
  el('library-search').oninput = filterLibrary;
  el('btn-queue-refresh').onclick = () => refreshTaskQueue(true);
  el('queue-filter').onchange = () => refreshTaskQueue(true);
  el('queue-log-dialog').onclose = () => { queueLogId = null; };
  setInterval(() => {
    if (currentView === 'queue') void refreshTaskQueue();
    if (queueLogId !== null) void refreshQueueLog();
  }, 1700);

  let squareCorners = false;
  try { squareCorners = localStorage.getItem('mediagui_square_corners') === 'true'; } catch { /* default */ }
  setSquareCorners(squareCorners);
  el('set-square-corners').onchange = () => setSquareCorners(el('set-square-corners').checked);

  const bind = (id: string, run: () => unknown) => {
    const button = el(id);
    button.onclick = () => { void runDesktopAction(button, run); };
  };
  bind('btn-paste-links', async () => {
    const field: HTMLTextAreaElement = el('url');
    const text = (await window.mediacliShell.readClipboard()).trim();
    if (text) field.value = field.value.trim() ? `${field.value.trim()}\n${text}` : text;
    field.focus();
  });
  bind('btn-dl-folder', () => fillFromPicker('dl-output-dir', 'folder'));
  bind('btn-ytdlp-update', async () => {
    await backend.updateDownloader();
    await loadDoctor();
    toast(T('downloaderUpdated'));
  });
  bind('btn-ws-file-picker', async () => {
    const [first, ...rest] = await window.mediacliShell.pick('files');
    if (first && await wsOpenFile(first)) {
      wsExtraInputs = rest;
      wsRenderOps();
    }
  });
  el('btn-ws-import').onclick = () => el('ws-project-file').click();
  el('ws-project-file').onchange = async () => {
    const control: HTMLInputElement = el('ws-project-file');
    const file = control.files?.[0];
    control.value = '';
    if (!file) return;
    try {
      if (file.size > 2 * 1024 * 1024) throw new Error(T('invalidProject'));
      const project = parseGuiProject(await file.text());
      await wsOpenFile(project.inputs[0], project);
    } catch (error) { toast(error.message, true); }
  };
  bind('btn-ws-save-project', async () => {
    const project = wsBuildPayload();
    if (project && await window.mediacliShell.saveProject(JSON.stringify(project, null, 2) + '\n')) {
      toast(T('tSaved'));
    }
  });
  el('btn-ws-batch').onclick = () => el('batch-dialog').showModal();
  bind('btn-batch-files', () => fillFromPicker('batch-files', 'files'));
  bind('btn-batch-folder', () => fillFromPicker('batch-dir', 'folder'));
  el('btn-batch-check').onclick = () => runBatch(true);
  el('btn-batch-run').onclick = () => runBatch(false);
  ['batch-files', 'batch-dir', 'batch-template', 'batch-skip'].forEach((id) => {
    el(id).oninput = () => el('batch-report').replaceChildren();
  });
  bind('btn-ws-ranges', async () => {
    if (!wsInput) { toast(T('pickFileFirst'), true); return; }
    const ranges = linesOf(el('ws-ranges').value);
    if (!ranges.length) { toast(T('rangesHint'), true); return; }
    const join = el('ws-ranges-join').checked;
    const output = join || ranges.length === 1 ? el('ws-output').value.trim() : '';
    const result = await backend.ranges({ input: wsInput, ranges, join, output });
    result.task_ids.forEach((id: number) => wsTaskIds.add(id));
    showView('queue');
    toast(T('exportStarted'));
  });
  bind('btn-waveform', async () => {
    const control: HTMLInputElement = el('waveform-start');
    if (!wsInput) { toast(T('pickFileFirst'), true); return; }
    if (!control.reportValidity()) return;
    const input = wsInput;
    const peaks: number[] = await backend.waveform(input, Number(control.value));
    if (input !== wsInput) return;
    const plot = el('waveform-plot');
    plot.replaceChildren();
    for (const peak of peaks) {
      const bar = document.createElement('span');
      bar.style.height = `${Math.max(2, Math.min(100, peak * 100))}%`;
      plot.appendChild(bar);
    }
    plot.classList.remove('hidden');
  });

  el('btn-editor-json').onclick = () => {
    el('editor-json').value = JSON.stringify(wsOps, null, 2);
    el('editor-json-dialog').showModal();
  };
  bind('btn-save-editor-json', () => {
    wsOps = parseOperations(JSON.parse(el('editor-json').value));
    wsRenderOps();
    el('editor-json-dialog').close();
  });
  bind('btn-ws-save-preset', openActionPresets);
  bind('save-action-preset', async () => {
    const name = el('action-preset-name').value.trim();
    if (!name) throw new Error(T('nameRequired'));
    await backend.saveMediaPreset({ name, operations: wsOps });
    el('action-presets-dialog').close();
    toast(T('tSaved'));
  });
}
