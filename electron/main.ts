'use strict';
// MediaGUI Electron shell: spawns `mediacli daemon --port 0`, reads
// MEDIACLI_DAEMON_PORT from its stdout and opens the renderer against it.
// Dev/mock UI without Rust: `npm run dev` (=> --mock, no daemon spawned).
import { app, BrowserWindow, clipboard, dialog, Menu, ipcMain } from 'electron';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import crypto from 'node:crypto';
import { writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const MOCK = process.argv.includes('--mock');
let daemonProc: ChildProcessWithoutNullStreams | null = null;
const rendererPath = path.join(__dirname, '..', 'renderer', 'index.html');

function ownerWindow(event: Electron.IpcMainInvokeEvent): BrowserWindow {
  const owner = BrowserWindow.fromWebContents(event.sender);
  const frame = event.senderFrame;
  if (!owner || !frame || frame.parent || !frame.url.startsWith('file:') || fileURLToPath(frame.url) !== rendererPath) {
    throw new Error('Invalid MediaGUI window');
  }
  return owner;
}

ipcMain.handle('mediagui:pick', async (event, kind: string) => {
  const owner = ownerWindow(event);
  if (kind !== 'files' && kind !== 'folder') throw new Error('Invalid picker type');
  const properties: Electron.OpenDialogOptions['properties'] = kind === 'folder'
    ? ['openDirectory', 'createDirectory'] : ['openFile', 'multiSelections'];
  const { filePaths } = await dialog.showOpenDialog(owner, { properties });
  return filePaths;
});

ipcMain.handle('mediagui:clipboard', (event) => {
  ownerWindow(event);
  return clipboard.readText();
});

ipcMain.handle('mediagui:save-project', async (event, content: string) => {
  const owner = ownerWindow(event);
  if (typeof content !== 'string' || Buffer.byteLength(content) > 2 * 1024 * 1024) {
    throw new Error('Invalid project size');
  }
  const { filePath } = await dialog.showSaveDialog(owner, {
    defaultPath: 'mediagui-project.json',
    filters: [{ name: 'MediaCLI / MediaGUI', extensions: ['json'] }],
  });
  if (!filePath) return false;
  await writeFile(filePath, content, 'utf8');
  return true;
});

// Ответ renderer на вопрос об активных задачах (одноразовый).
interface ActiveReport { count: number; lang: string }
let activeReportResolver: ((report: ActiveReport) => void) | null = null;
ipcMain.on('mediacli:active-report', (_ev, payload) => {
  if (activeReportResolver) {
    const n = payload && Number.isFinite(payload.count) ? payload.count : -1;
    const lang = payload && typeof payload.lang === 'string' ? payload.lang : 'ru';
    activeReportResolver({ count: n, lang });
    activeReportResolver = null;
  }
});

// Спрашивает renderer: сколько активных загрузок/конвертаций.
// count: 0 — тихо закрываем; >0 — диалог; -1 — renderer молчит, тоже диалог.
function queryActiveWork(win: BrowserWindow, timeoutMs = 2000): Promise<ActiveReport> {
  return new Promise((resolve) => {
    activeReportResolver = resolve;
    try {
      win.webContents.send('mediacli:query-active');
    } catch {
      activeReportResolver = null;
      resolve({ count: -1, lang: 'ru' });
      return;
    }
    setTimeout(() => {
      if (activeReportResolver) {
        activeReportResolver = null;
        resolve({ count: -1, lang: 'ru' });
      }
    }, timeoutMs);
  });
}

function confirmCloseText(lang: string, count: number) {
  const en = lang !== 'ru';
  if (count > 0) {
    return {
      message: en ? 'Are you sure?' : 'Вы уверены?',
      detail: en
        ? `Active tasks: ${count}. Unfinished downloads and conversions will be interrupted.`
        : `Активных задач: ${count}. Незавершённые загрузки и конвертации будут прерваны.`,
      buttons: en ? ['Stay', 'Quit MediaGUI'] : ['Остаться', 'Закрыть программу'],
    };
  }
  return {
    message: en ? 'Are you sure?' : 'Вы уверены?',
    detail: en
      ? 'Could not check active tasks. Unfinished downloads and conversions may be interrupted.'
      : 'Не удалось проверить активные задачи. Незавершённые загрузки и конвертации могут быть прерваны.',
    buttons: en ? ['Stay', 'Quit MediaGUI'] : ['Остаться', 'Закрыть программу'],
  };
}

function daemonBinary() {
  if (process.env.MEDIACLI_BIN) return process.env.MEDIACLI_BIN;
  const exe = process.platform === 'win32' ? 'mediacli.exe' : 'mediacli';
  if (app.isPackaged) {
    return path.join(process.resourcesPath, 'bin', exe);
  }
  return path.join(__dirname, '..', '..', 'dist', exe);
}

function waitForPort(proc: ChildProcessWithoutNullStreams, timeoutMs = 15000): Promise<number> {
  return new Promise((resolve, reject) => {
    let buf = '';
    const timer = setTimeout(() => reject(new Error('daemon port timeout')), timeoutMs);
    proc.once('error', reject);
    proc.stdout.on('data', (chunk) => {
      buf += chunk.toString();
      const m = buf.match(/MEDIACLI_DAEMON_PORT=(\d+)/);
      if (m) {
        clearTimeout(timer);
        resolve(parseInt(m[1], 10));
      }
    });
    proc.stderr.on('data', (chunk) => process.stderr.write(`[daemon] ${chunk}`));
    proc.on('exit', (code) => {
      clearTimeout(timer);
      reject(new Error(`daemon exited early with code ${code}`));
    });
  });
}

async function createWindow(): Promise<void> {
  // Верхняя системная панель (Файл/Правка/Вид...) не нужна — убираем полностью.
  Menu.setApplicationMenu(null);
  const win = new BrowserWindow({
    width: 1140,
    height: 750,
    minWidth: 900,
    minHeight: 600,
    title: 'MediaGUI',
    backgroundColor: '#131619',
    autoHideMenuBar: true,
    webPreferences: {
      preload: path.join(__dirname, 'preload.js'),
      contextIsolation: true,
      nodeIntegration: false,
    },
  });
  win.setMenuBarVisibility(false);
  win.webContents.on('will-navigate', (event) => event.preventDefault());
  win.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));

  // Перехватываем Ctrl+Shift+I (обычно DevTools) — открываем настройки пресета.
  win.webContents.on('before-input-event', (event, input) => {
    const isI = (input.code === 'KeyI') || (typeof input.key === 'string' && input.key.toLowerCase() === 'i');
    if (input.control && input.shift && isI && !input.alt && !input.meta) {
      event.preventDefault();
      try { win.webContents.send('mediacli:open-preset-settings'); } catch { /* ignore */ }
    }
  });

  // Guard закрытия: пока есть активные загрузки/конвертации — не даём
  // закрыть окно молча, показываем «Вы уверены?».
  let quitting = false;
  win.on('close', async (e) => {
    if (quitting) return;
    e.preventDefault();
    let rep = { count: -1, lang: 'ru' };
    try {
      rep = await queryActiveWork(win);
    } catch {
      rep = { count: -1, lang: 'ru' };
    }
    if (rep.count === 0) {
      quitting = true;
      app.quit();
      return;
    }
    const txt = confirmCloseText(rep.lang, rep.count);
    const { response } = await dialog.showMessageBox(win, {
      type: 'question',
      title: 'MediaGUI',
      message: txt.message,
      detail: txt.detail,
      buttons: txt.buttons,
      defaultId: 0,
      cancelId: 0,
      noLink: true,
    });
    if (response === 1) {
      quitting = true;
      app.quit();
    }
  });

  if (MOCK) {
    await win.loadFile(rendererPath, { query: { mock: '1' } });
    return;
  }

  const token = crypto.randomBytes(24).toString('hex');
  const queueFile = path.join(app.getPath('userData'), 'queue.json');
  daemonProc = spawn(daemonBinary(), ['daemon', '--port', '0', '--queue-file', queueFile], {
    env: { ...process.env, MEDIACLI_TOKEN: token },
    stdio: ['pipe', 'pipe', 'pipe'],
  });
  daemonProc.on('error', (err) => {
    dialog.showErrorBox('MediaGUI', `Cannot start daemon binary:\n${err.message}`);
    app.quit();
  });

  try {
    const port = await waitForPort(daemonProc);
    await win.loadFile(rendererPath, {
      query: { port: String(port), token },
    });
  } catch (err) {
    dialog.showErrorBox('MediaGUI', `Daemon failed to start:\n${err.message}`);
    app.quit();
  }
}

if (app.requestSingleInstanceLock()) {
  app.on('second-instance', () => {
    const win = BrowserWindow.getAllWindows()[0];
    if (!win) return;
    if (win.isMinimized()) win.restore();
    win.focus();
  });
  void app.whenReady().then(createWindow);
} else {
  app.quit();
}

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit();
});

app.on('will-quit', () => {
  if (daemonProc && !daemonProc.killed) daemonProc.kill();
});
