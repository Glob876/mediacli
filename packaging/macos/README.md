# MediaGUI macOS packages

Unsigned native `.app` bundles for MediaGUI 2.1.1 (Rust/egui), distributed as a
zip and a `.dmg`. Each bundle contains:

- `MediaGUI.app/Contents/MacOS/mediacli` plus `ffmpeg`, `ffprobe` and `deno`
- a `MediaGUI` launcher that runs `mediacli gui`
- licenses under `Contents/Resources/licenses`

`yt-dlp` is not bundled.

## Artifacts

| File | Use |
| --- | --- |
| `MediaGUI-<version>-macos-arm64.dmg` | Disk image for Apple Silicon |
| `MediaGUI-<version>-macos-x64.dmg` | Disk image for Intel Macs |
| `MediaGUI-<version>-macos-arm64.app.zip` | Zip of `MediaGUI.app` for Apple Silicon |
| `MediaGUI-<version>-macos-x64.app.zip` | Zip of `MediaGUI.app` for Intel Macs |

## Signing and notarization

These builds are **not** signed with an Apple Developer ID and are **not**
notarized. The packaging script applies an ad-hoc signature (`codesign --sign -`)
so Apple Silicon can start the bundle. Gatekeeper still blocks the first launch
of a downloaded copy. Users can open the app with right-click → Open, or clear
quarantine:

```bash
xattr -dr com.apple.quarantine MediaGUI.app
```

A future signed/notarized release needs an Apple Developer certificate and
notarization credentials in GitHub Actions secrets. That is outside this
packaging work.

## Build locally (macOS)

```bash
cargo build --release --locked --target aarch64-apple-darwin
mkdir -p stage
cp target/aarch64-apple-darwin/release/mediacli stage/
cp LICENSE stage/
python3 scripts/bundle-tools.py darwin arm64 stage
python3 scripts/package-desktop.py macos arm64 stage dist
```
