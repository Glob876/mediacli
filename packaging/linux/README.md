# MediaGUI Linux packages

Portable native packages for MediaGUI 2.1.1 (Rust/egui). Each package contains:

- `mediacli` (CLI, TUI and MediaGUI)
- `ffmpeg`, `ffprobe`, `deno`
- `LICENSE` and `licenses/`

`yt-dlp` is not bundled. MediaCLI downloads the official standalone release into
the user data directory on first use.

## Artifacts

| File | Use |
| --- | --- |
| `MediaGUI-<version>-linux-x64.AppImage` | Portable GUI for Linux x86-64 |
| `MediaGUI-<version>-linux-arm64.AppImage` | Portable GUI for Linux ARM64 |
| `MediaGUI-<version>-linux-x64.tar.gz` | Extract-and-run archive for Linux x86-64 |
| `MediaGUI-<version>-linux-arm64.tar.gz` | Extract-and-run archive for Linux ARM64 |

Launch the GUI from an archive with `./mediacli gui`. The AppImage starts
MediaGUI directly.

The AppImage uses the host OpenGL, X11 or Wayland stack and a glibc at least as
new as the GitHub Actions runner that built `mediacli`. The x64 packages reuse
the `ubuntu-latest` binary from the existing binaries job. The ARM64 packages
are compiled natively on `ubuntu-24.04-arm`, because the cross-compiled
`ubuntu-latest` ARM64 binary can require a newer glibc than the ARM runner.

## Build locally

```bash
node scripts/build-npm.cjs x86_64-unknown-linux-gnu
python3 scripts/bundle-tools.py linux x64 npm/bin/linux-x64
python3 scripts/package-desktop.py linux x64 npm/bin/linux-x64 dist
```

GitHub Actions uploads `mediagui-linux-x64` and `mediagui-linux-arm64` artifacts
on pushes to `main`/`dev` and on pull requests targeting `main`.
