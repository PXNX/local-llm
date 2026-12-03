import json, os, shutil, subprocess, sys, tempfile, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PY = ROOT / "ComfyUI_windows_portable" / "python_embeded" / "python.exe"
TOOLS = ROOT / "tools" / "target" / "debug" / "local-llm-tools.exe"
TOOLS_REL = ROOT / "tools" / "target" / "release" / "local-llm-tools.exe"


def have_tools():
    return TOOLS.exists() or TOOLS_REL.exists()

def tools_exe():
    return str(TOOLS_REL if TOOLS_REL.exists() else TOOLS)

def run(cmd, cwd=None):
    return subprocess.run(cmd, cwd=cwd or ROOT, capture_output=True, text=True)

@unittest.skipUnless(have_tools(), "rust tools binary not built")
class TestRustToolsE2E(unittest.TestCase):
    def test_asset_scan_json(self):
        with tempfile.TemporaryDirectory() as d:
            src = Path(d)/"src"; src.mkdir()
            (src/"a.txt").write_text("hi", encoding="utf-8")
            (src/"b.png").write_bytes(b"fake")
            out = Path(d)/"out"
            r = run([tools_exe(), "asset-scan", "--scan-dir", str(src), "--out", str(out)])
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            m = json.loads((out/"assets_manifest.json").read_text(encoding="utf-8"))
            self.assertEqual(m["count"], 2)

    def test_gallery_html(self):
        with tempfile.TemporaryDirectory() as d:
            src = Path(d)/"src"; src.mkdir()
            (src/"a.png").write_bytes(b"fake")
            out = Path(d)/"out"
            r = run([tools_exe(), "gallery", "--scan-dir", str(src), "--out", str(out), "--title", "Test"])
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertTrue((out/"gallery.html").exists())
            self.assertIn("Test", (out/"gallery.html").read_text(encoding="utf-8"))

    def test_media_qa_missing(self):
        with tempfile.TemporaryDirectory() as d:
            out = Path(d)/"out"
            r = run([tools_exe(), "media-qa", "--input", "Z:/nope.mp4", "--out", str(out)])
            self.assertNotEqual(r.returncode, 0)
            self.assertTrue((out/"qa_report.json").exists())

    def test_chapters_help(self):
        r = run([tools_exe(), "chapters", "--help"])
        self.assertEqual(r.returncode, 0)
        self.assertIn("--input", r.stdout)
