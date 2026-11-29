interface Window {
  mediacliShell: {
    version: string;
    pick(kind: 'files' | 'folder'): Promise<string[]>;
    readClipboard(): Promise<string>;
    pathForFile(file: File): string;
    saveProject(content: string): Promise<boolean>;
  };
  mediacliGuard: {
    onQueryActive(callback: () => void): void;
    reportActive(payload: { count: number; lang: string }): void;
  };
  mediacliPreset: { onOpenPresetSettings(callback: () => void): void };
}

type TaskSnapshot = import("../types").TaskSnapshot;
type MediaPipeline = import("../types").Pipeline;
