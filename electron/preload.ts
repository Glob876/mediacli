'use strict';
// Minimal preload: keeps contextIsolation on. The renderer talks to the
// loopback daemon via fetch/EventSource. Native dialogs and clipboard use IPC.
// mediacliGuard: main-процесс спрашивает renderer об активных задачах,
// чтобы при закрытии окна показать «Вы уверены?».
import { contextBridge, ipcRenderer, webUtils } from 'electron';
import type { ActiveReport } from './types';

contextBridge.exposeInMainWorld('mediacliShell', {
  version: '2.0.0',
  pick: (kind: 'files' | 'folder') => ipcRenderer.invoke('mediagui:pick', kind),
  readClipboard: () => ipcRenderer.invoke('mediagui:clipboard'),
  pathForFile: (file: File) => webUtils.getPathForFile(file),
  saveProject: (content: string) => ipcRenderer.invoke('mediagui:save-project', content),
});

contextBridge.exposeInMainWorld('mediacliGuard', {
  onQueryActive: (cb: () => void) => ipcRenderer.on('mediacli:query-active', () => cb()),
  reportActive: (payload: ActiveReport) => ipcRenderer.send('mediacli:active-report', payload),
});

contextBridge.exposeInMainWorld('mediacliPreset', {
  onOpenPresetSettings: (cb: () => void) => ipcRenderer.on('mediacli:open-preset-settings', () => cb()),
});
