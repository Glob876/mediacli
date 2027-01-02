# MediaGUI Windows Installer

Standalone per-user NSIS installer (`MUI2`, English & Russian) for native Rust/egui **MediaGUI**.
It bundles:

- `mediacli.exe` (contains native MediaGUI + CLI + TUI)
- `ffmpeg.exe`
- `ffprobe.exe`
- `deno.exe`
- `LICENSE` and `licenses/`

`yt-dlp` is not bundled: MediaCLI downloads and updates the official standalone
release into the user's data directory.

## Build locally (Windows)

Requires the built binaries in `npm/bin/win32-<arch>` (via `node scripts/build-npm.cjs <target>`)
and [NSIS](https://nsis.sourceforge.io/) (`makensis` in `PATH`):

```powershell
mkdir dist -Force
makensis `
  /DVERSION=2.1.1 `
  /DARCH=x64 `
  /DBUNDLE_DIR="$PWD\npm\bin\win32-x64" `
  /DOUT_FILE="$PWD\dist\MediaGUI-Setup-2.1.1-x64.exe" `
  packaging\windows\mediagui.nsi
```

GitHub Actions automatically builds and uploads `mediagui-installer-x64` and
`mediagui-installer-arm64` artifacts on pushes to `main` and `dev` and on pull
requests targeting `main`. Linux AppImage/tar.gz and unsigned macOS packages are
produced by the same workflow; see `packaging/linux/README.md` and
`packaging/macos/README.md`.
