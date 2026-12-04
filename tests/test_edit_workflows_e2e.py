import json, os, shutil, subprocess, tempfile, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PY = ROOT / "ComfyUI_windows_portable" / "python_embeded" / "python.exe"
FFMPEG = shutil.which("ffmpeg")

def run(cmd, cwd=None):
    return subprocess.run(cmd, cwd=cwd or ROOT, capture_output=True, text=True)

def py_script(script, *args):
    return run([str(PY), "-s", str(ROOT/script), *args])

def make_test_video(path):
    from PIL import Image
    src = path.parent/"frames"; src.mkdir(exist_ok=True)
    for i in range(6):
        Image.new("RGB",(160,90),(i*30,80,160)).save(src/f"f{i:02d}.png")
    r = run(["ffmpeg","-y","-framerate","3","-i",str(src/"f%02d.png"),"-t","2","-pix_fmt","yuv420p",str(path)])
    return r.returncode == 0

@unittest.skipUnless(PY.exists() and FFMPEG, "embedded python/ffmpeg not found")
class TestEditWorkflows(unittest.TestCase):
    def _vid(self, d):
        v = Path(d)/"in.mp4"
        self.assertTrue(make_test_video(v))
        return v

    def test_trim(self):
        with tempfile.TemporaryDirectory() as d:
            v=self._vid(d); out=Path(d)/"out"
            r=py_script("workflows/trim/trim_video.py","--input",str(v),"--start","0","--duration","1","--out",str(out))
            self.assertEqual(r.returncode,0,r.stderr[-500:])
            self.assertTrue(any(out.glob("*_trim*.mp4")))

    def test_speed(self):
        with tempfile.TemporaryDirectory() as d:
            v=self._vid(d); out=Path(d)/"out"
            r=py_script("workflows/speed/speed_video.py","--input",str(v),"--speed","1.5","--mute","--out",str(out))
            self.assertEqual(r.returncode,0,r.stderr[-500:])

    def test_adjust(self):
        with tempfile.TemporaryDirectory() as d:
            v=self._vid(d); out=Path(d)/"out"
            r=py_script("workflows/adjust/adjust_video.py","--input",str(v),"--brightness","0.1","--fade-in","0.2","--out",str(out))
            self.assertEqual(r.returncode,0,r.stderr[-500:])

    def test_transform(self):
        with tempfile.TemporaryDirectory() as d:
            v=self._vid(d); out=Path(d)/"out"
            r=py_script("workflows/transform/transform_video.py","--input",str(v),"--width","128","--height","72","--out",str(out))
            self.assertEqual(r.returncode,0,r.stderr[-500:])

    def test_merge(self):
        with tempfile.TemporaryDirectory() as d:
            v1=Path(d)/"a.mp4"; v2=Path(d)/"b.mp4"
            self.assertTrue(make_test_video(v1)); self.assertTrue(make_test_video(v2))
            out=Path(d)/"out"
            r=py_script("workflows/merge/merge_videos.py","--input",str(v1),"--input",str(v2),"--reencode","--out",str(out))
            self.assertEqual(r.returncode,0,r.stderr[-500:])
            self.assertTrue((out/"merged.mp4").exists())

    def test_audio_extract(self):
        with tempfile.TemporaryDirectory() as d:
            # make video with audio
            v=self._vid(d)
            va=Path(d)/"va.mp4"
            run(["ffmpeg","-y","-i",str(v),"-f","lavfi","-i","anullsrc=r=48000:cl=stereo","-shortest","-c:v","copy","-c:a","aac",str(va)])
            out=Path(d)/"out"
            r=py_script("workflows/audioedit/audio_edit.py","--input",str(va),"--mode","extract","--out",str(out))
            self.assertEqual(r.returncode,0,r.stderr[-500:])

@unittest.skipUnless(PY.exists(), "embedded python not found")
class TestEditHelp(unittest.TestCase):
    def test_help(self):
        for s in ["workflows/trim/trim_video.py","workflows/merge/merge_videos.py","workflows/transform/transform_video.py","workflows/speed/speed_video.py","workflows/overlay/overlay_video.py","workflows/adjust/adjust_video.py","workflows/audioedit/audio_edit.py"]:
            with self.subTest(s=s):
                r=py_script(s,"--help")
                self.assertEqual(r.returncode,0,r.stderr[-300:])
