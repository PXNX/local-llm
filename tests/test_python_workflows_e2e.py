import json, os, subprocess, sys, tempfile, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PY = ROOT / "ComfyUI_windows_portable" / "python_embeded" / "python.exe"
FFMPEG = shutil.which("ffmpeg") if 'shutil' in dir() else None
import shutil
FFMPEG = shutil.which("ffmpeg")

def run(cmd, cwd=None):
    return subprocess.run(cmd, cwd=cwd or ROOT, capture_output=True, text=True)

def py_script(script, *args):
    return run([str(PY), "-s", str(ROOT/script), *args])

@unittest.skipUnless(PY.exists(), "embedded python not found")
class TestWorkflowSmoke(unittest.TestCase):
    def test_slideshow_creates_video(self):
        from PIL import Image
        with tempfile.TemporaryDirectory() as d:
            src = Path(d)/"src"; src.mkdir()
            out = Path(d)/"out"; out.mkdir()
            for i,c in enumerate([(200,50,50),(50,200,50),(50,50,200)]):
                Image.new("RGB",(320,180),c).save(src/f"img{i}.png")
            r = py_script("workflows/slideshow/make_slideshow.py", "--input", str(src), "--duration", "0.3", "--out", str(out))
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertTrue((out/"slideshow.mp4").exists())
            self.assertGreater((out/"slideshow.mp4").stat().st_size, 1000)

    @unittest.skipUnless(FFMPEG, "ffmpeg not found")
    def test_extract_frames(self):
        # create tiny video first
        from PIL import Image
        with tempfile.TemporaryDirectory() as d:
            src = Path(d)/"src"; src.mkdir()
            for i in range(5):
                Image.new("RGB",(160,90),(i*40,100,150)).save(src/f"f{i:02d}.png")
            vid = Path(d)/"in.mp4"
            r = run(["ffmpeg","-y","-framerate","5","-i",str(src/"f%02d.png"),"-c:v","libx264","-pix_fmt","yuv420p",str(vid)])
            self.assertEqual(r.returncode, 0, r.stderr[-500:])
            out = Path(d)/"out"
            r = py_script("workflows/extract/extract_frames.py", "--input", str(vid), "--mode", "fps", "--fps", "2", "--max-frames", "5", "--out", str(out))
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            frames = list((out/"frames").glob("*.jpg"))
            self.assertGreaterEqual(len(frames), 1)

    def test_gallery_script(self):
        with tempfile.TemporaryDirectory() as d:
            src = Path(d)/"src"; src.mkdir()
            (src/"a.txt").write_text("nope")
            # create an image
            from PIL import Image
            Image.new("RGB",(64,64),(255,0,0)).save(src/"img.png")
            out = Path(d)/"out"
            r = py_script("workflows/gallery/make_gallery.py", "--scan-dir", str(src), "--out", str(out))
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertTrue((out/"gallery_manifest.json").exists())

    def test_asset_scan_script(self):
        with tempfile.TemporaryDirectory() as d:
            src = Path(d)/"src"; src.mkdir()
            (src/"a.txt").write_text("hello", encoding="utf-8")
            out = Path(d)/"out"
            r = py_script("workflows/assets/scan_assets.py", "--scan-dir", str(src), "--out", str(out))
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            m = json.loads((out/"assets_manifest.json").read_text(encoding="utf-8"))
            self.assertGreaterEqual(m["count"], 1)

@unittest.skipUnless(PY.exists(), "embedded python not found")
class TestScriptHelp(unittest.TestCase):
    def test_help_flags(self):
        scripts = [
            "workflows/slideshow/make_slideshow.py",
            "workflows/extract/extract_frames.py",
            "workflows/gallery/make_gallery.py",
            "workflows/assets/scan_assets.py",
            "workflows/qa/check_media.py",
            "workflows/chapters/make_chapters.py",
        ]
        for s in scripts:
            with self.subTest(s=s):
                r = py_script(s, "--help")
                self.assertEqual(r.returncode, 0, f"{s}: {r.stderr[-300:]}")

class TestCommonHelpers(unittest.TestCase):
    def test_normalize_ext_logic(self):
        # mirror Rust behavior
        def norm(e):
            e=e.strip().lower()
            if not e: return ""
            return e if e.startswith(".") else "."+e
        self.assertEqual(norm("mp4"), ".mp4")
        self.assertEqual(norm(".JPG"), ".jpg")

    def test_chapter_format(self):
        def fmt_ts(s):
            s=max(0,int(s))
            return f"{s//3600:02d}:{(s%3600)//60:02d}:{s%60:02d}"
        self.assertEqual(fmt_ts(3661), "01:01:01")
