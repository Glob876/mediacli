import importlib.util
import tarfile
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("package_desktop", Path(__file__).with_name("package-desktop.py"))
package = importlib.util.module_from_spec(spec)
spec.loader.exec_module(package)


class PackageDesktopTests(unittest.TestCase):
    def test_gui_version_matches_window_title(self):
        self.assertEqual(package.gui_version(), "2.1.1")

    def test_bundle_requires_media_tools_and_rejects_ytdlp(self):
        with tempfile.TemporaryDirectory() as temporary:
            bundle = Path(temporary)
            for name in package.REQUIRED_TOOLS:
                (bundle / name).write_bytes(b"tool")
            package.require_bundle(bundle)
            (bundle / "yt-dlp").write_bytes(b"nope")
            with self.assertRaises(SystemExit):
                package.require_bundle(bundle)

    def test_linux_tarball_layout(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            bundle = root / "bundle"
            bundle.mkdir()
            for name in package.REQUIRED_TOOLS:
                path = bundle / name
                path.write_bytes(b"tool")
                path.chmod(0o755)
            (bundle / "LICENSE").write_text("MIT\n", encoding="utf-8")
            output = root / "dist"
            version = package.gui_version()
            archive_root = f"MediaGUI-{version}-linux-x64"
            stage = root / archive_root
            package.copy_tree(bundle, stage)
            tarball = output / f"{archive_root}.tar.gz"
            output.mkdir()
            with tarfile.open(tarball, "w:gz") as archive:
                archive.add(stage, arcname=archive_root)
            with tarfile.open(tarball, "r:gz") as archive:
                names = set(archive.getnames())
            self.assertIn(f"{archive_root}/mediacli", names)
            self.assertIn(f"{archive_root}/ffmpeg", names)
            self.assertNotIn(f"{archive_root}/yt-dlp", names)


if __name__ == "__main__":
    unittest.main()
