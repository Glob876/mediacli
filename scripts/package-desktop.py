#!/usr/bin/env python3
"""Package MediaGUI desktop bundles for Linux (AppImage + tar.gz) and macOS (.app zip + dmg)."""
from __future__ import annotations

import argparse
import hashlib
import os
import platform
import re
import shutil
import stat
import subprocess
import tarfile
import tempfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ICON = ROOT / "packaging/icons/mediagui.png"
APPIMAGETOOL = {
    "x86_64": (
        "https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage",
        "ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0",
    ),
    "aarch64": (
        "https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-aarch64.AppImage",
        "f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158",
    ),
}
LINUX_ARCH = {"x64": "x86_64", "arm64": "aarch64"}
REQUIRED_TOOLS = ("mediacli", "ffmpeg", "ffprobe", "deno")


def gui_version() -> str:
    source = (ROOT / "src/gui/mod.rs").read_text(encoding="utf-8")
    match = re.search(r'with_title\("MediaGUI ([^"]+)"\)', source)
    return match.group(1) if match else "2.1.1"


def require_bundle(bundle: Path) -> None:
    missing = [name for name in REQUIRED_TOOLS if not (bundle / name).is_file()]
    if missing:
        raise SystemExit(f"Bundle is missing: {', '.join(missing)}")
    if any(path.name.startswith("yt-dlp") for path in bundle.iterdir()):
        raise SystemExit("yt-dlp must never be included in a MediaGUI package")


def copy_tree(source: Path, destination: Path) -> None:
    if destination.exists():
        shutil.rmtree(destination)
    shutil.copytree(source, destination, symlinks=True)


def make_executable(path: Path) -> None:
    path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


def download_checked(url: str, checksum: str, destination: Path) -> Path:
    destination.parent.mkdir(parents=True, exist_ok=True)
    if destination.is_file() and hashlib.sha256(destination.read_bytes()).hexdigest() == checksum:
        return destination
    request = urllib.request.Request(url, headers={"User-Agent": "MediaGUI-build"})
    with urllib.request.urlopen(request, timeout=180) as response:
        data = response.read()
    digest = hashlib.sha256(data).hexdigest()
    if digest != checksum:
        raise SystemExit(f"SHA-256 mismatch for {url}: {digest}")
    destination.write_bytes(data)
    return destination


def extract_appimagetool(appimage: Path, work: Path) -> Path:
    extracted = work / "appimagetool"
    if extracted.exists():
        shutil.rmtree(extracted)
    env = os.environ.copy()
    env["APPIMAGE_EXTRACT_AND_RUN"] = "1"
    subprocess.run(
        [str(appimage), "--appimage-extract"],
        cwd=work,
        check=True,
        env=env,
        stdout=subprocess.DEVNULL,
    )
    squash = work / "squashfs-root"
    squash.rename(extracted)
    tool = extracted / "AppRun"
    if not tool.exists():
        tool = extracted / "usr/bin/appimagetool"
    make_executable(tool)
    return tool


def write_linux_readme(destination: Path, version: str, arch: str) -> None:
    destination.write_text(
        "\n".join(
            [
                f"MediaGUI {version} for Linux {arch}",
                "",
                "Start the graphical interface:",
                "  ./mediacli gui",
                "",
                "Start the terminal interface:",
                "  ./mediacli",
                "",
                "FFmpeg, ffprobe and Deno are bundled next to mediacli.",
                "yt-dlp is downloaded from official GitHub releases on first use.",
                "",
            ]
        ),
        encoding="utf-8",
    )


def package_linux(arch: str, bundle: Path, output: Path) -> list[Path]:
    require_bundle(bundle)
    version = gui_version()
    output.mkdir(parents=True, exist_ok=True)
    archive_root_name = f"MediaGUI-{version}-linux-{arch}"
    artifacts: list[Path] = []

    with tempfile.TemporaryDirectory(prefix="mediagui-linux-") as temporary:
        work = Path(temporary)
        stage = work / archive_root_name
        copy_tree(bundle, stage)
        shutil.copy2(ICON, stage / "mediagui.png")
        shutil.copy2(ROOT / "packaging/linux/mediagui.desktop", stage / "mediagui.desktop")
        write_linux_readme(stage / "README.txt", version, arch)
        for name in REQUIRED_TOOLS:
            make_executable(stage / name)

        tarball = output / f"{archive_root_name}.tar.gz"
        with tarfile.open(tarball, "w:gz") as archive:
            archive.add(stage, arcname=archive_root_name)
        artifacts.append(tarball)

        appdir = work / "MediaGUI.AppDir"
        bindir = appdir / "usr/bin"
        sharedir = appdir / "usr/share/mediagui"
        applications = appdir / "usr/share/applications"
        icons = appdir / "usr/share/icons/hicolor/256x256/apps"
        bindir.mkdir(parents=True)
        sharedir.mkdir(parents=True)
        applications.mkdir(parents=True)
        icons.mkdir(parents=True)
        for item in stage.iterdir():
            if item.name in REQUIRED_TOOLS:
                shutil.copy2(item, bindir / item.name)
                make_executable(bindir / item.name)
            elif item.name in {"mediagui.png", "mediagui.desktop"}:
                continue
            elif item.is_dir():
                shutil.copytree(item, sharedir / item.name)
            else:
                shutil.copy2(item, sharedir / item.name)
        shutil.copy2(ROOT / "packaging/linux/AppRun", appdir / "AppRun")
        make_executable(appdir / "AppRun")
        shutil.copy2(ROOT / "packaging/linux/mediagui.desktop", appdir / "mediagui.desktop")
        shutil.copy2(ROOT / "packaging/linux/mediagui.desktop", applications / "mediagui.desktop")
        shutil.copy2(ICON, appdir / "mediagui.png")
        shutil.copy2(ICON, icons / "mediagui.png")
        shutil.copy2(ICON, appdir / ".DirIcon")

        machine = LINUX_ARCH[arch]
        url, checksum = APPIMAGETOOL[machine]
        cache = ROOT / ".cache/appimage" / f"appimagetool-{machine}"
        tool_image = download_checked(url, checksum, cache)
        make_executable(tool_image)
        appimagetool = extract_appimagetool(tool_image, work)
        appimage = output / f"{archive_root_name}.AppImage"
        env = os.environ.copy()
        env["ARCH"] = machine
        env["APPIMAGE_EXTRACT_AND_RUN"] = "1"
        subprocess.run(
            [str(appimagetool), "--no-appstream", str(appdir), str(appimage)],
            check=True,
            env=env,
        )
        make_executable(appimage)
        artifacts.append(appimage)

    for artifact in artifacts:
        print(f"{artifact.name} ({artifact.stat().st_size} bytes)")
    return artifacts


def build_icns(destination: Path) -> None:
    iconset = destination.with_suffix(".iconset")
    if iconset.exists():
        shutil.rmtree(iconset)
    iconset.mkdir(parents=True)
    sizes = [16, 32, 64, 128, 256, 512]
    for size in sizes:
        subprocess.run(
            ["sips", "-z", str(size), str(size), str(ICON), "--out", str(iconset / f"icon_{size}x{size}.png")],
            check=True,
            stdout=subprocess.DEVNULL,
        )
        if size <= 256:
            doubled = size * 2
            subprocess.run(
                [
                    "sips",
                    "-z",
                    str(doubled),
                    str(doubled),
                    str(ICON),
                    "--out",
                    str(iconset / f"icon_{size}x{size}@2x.png"),
                ],
                check=True,
                stdout=subprocess.DEVNULL,
            )
    subprocess.run(["iconutil", "-c", "icns", str(iconset), "-o", str(destination)], check=True)
    shutil.rmtree(iconset)


def package_macos(arch: str, bundle: Path, output: Path) -> list[Path]:
    if platform.system() != "Darwin":
        raise SystemExit("macOS packages must be built on macOS")
    require_bundle(bundle)
    version = gui_version()
    output.mkdir(parents=True, exist_ok=True)
    artifacts: list[Path] = []

    with tempfile.TemporaryDirectory(prefix="mediagui-macos-") as temporary:
        work = Path(temporary)
        app = work / "MediaGUI.app"
        macos_dir = app / "Contents/MacOS"
        resources = app / "Contents/Resources"
        macos_dir.mkdir(parents=True)
        resources.mkdir(parents=True)

        for name in REQUIRED_TOOLS:
            shutil.copy2(bundle / name, macos_dir / name)
            make_executable(macos_dir / name)
        shutil.copy2(ROOT / "packaging/macos/MediaGUI", macos_dir / "MediaGUI")
        make_executable(macos_dir / "MediaGUI")
        if (bundle / "LICENSE").is_file():
            shutil.copy2(bundle / "LICENSE", resources / "LICENSE")
        if (bundle / "licenses").is_dir():
            shutil.copytree(bundle / "licenses", resources / "licenses")
        if (bundle / "tools.json").is_file():
            shutil.copy2(bundle / "tools.json", resources / "tools.json")

        plist = (ROOT / "packaging/macos/Info.plist").read_text(encoding="utf-8")
        (app / "Contents/Info.plist").write_text(plist.replace("VERSION_PLACEHOLDER", version), encoding="utf-8")
        build_icns(resources / "mediagui.icns")

        subprocess.run(["codesign", "--force", "--deep", "--sign", "-", str(app)], check=True)

        zip_path = output / f"MediaGUI-{version}-macos-{arch}.app.zip"
        if zip_path.exists():
            zip_path.unlink()
        subprocess.run(["ditto", "-c", "-k", "--keepParent", str(app), str(zip_path)], check=True)
        artifacts.append(zip_path)

        dmg_path = output / f"MediaGUI-{version}-macos-{arch}.dmg"
        if dmg_path.exists():
            dmg_path.unlink()
        subprocess.run(
            [
                "hdiutil",
                "create",
                "-volname",
                f"MediaGUI {version}",
                "-srcfolder",
                str(app),
                "-ov",
                "-format",
                "UDZO",
                str(dmg_path),
            ],
            check=True,
        )
        artifacts.append(dmg_path)

    for artifact in artifacts:
        print(f"{artifact.name} ({artifact.stat().st_size} bytes)")
    return artifacts


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", nargs="?", choices=["linux", "macos"])
    parser.add_argument("arch", nargs="?", choices=["x64", "arm64"])
    parser.add_argument("bundle", nargs="?", type=Path)
    parser.add_argument("output", nargs="?", type=Path)
    parser.add_argument("--print-version", action="store_true")
    arguments = parser.parse_args()
    if arguments.print_version:
        print(gui_version())
        return
    if not all([arguments.platform, arguments.arch, arguments.bundle, arguments.output]):
        parser.error("platform, arch, bundle and output are required unless --print-version is used")
    bundle = arguments.bundle.resolve()
    output = arguments.output.resolve()
    if arguments.platform == "linux":
        package_linux(arguments.arch, bundle, output)
    else:
        package_macos(arguments.arch, bundle, output)


if __name__ == "__main__":
    main()
