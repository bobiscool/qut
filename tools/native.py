"""Smoke-test the default native engine with a clean home and no browser."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

root = Path(__file__).resolve().parents[1]
windows = sys.platform == 'win32'
exe = root / "target/release" / ("qut.exe" if windows else "qut")
backend = "mf" if windows else "apple"
with TemporaryDirectory(prefix="qut-native-") as tmp:
    home = Path(tmp)
    env = dict(os.environ, QUT_HOME=tmp, QUT_BROWSER="no-browser")
    env.pop("QUT_BACKEND", None)

    def q(*args, ok=True):
        p = subprocess.run([exe, *args], env=env, cwd=tmp, capture_output=True, timeout=90)
        reply = json.loads(p.stdout)
        assert reply['ok'] == ok == (p.returncode == 0), (args, reply)
        return reply.get('data')

    src = '音声 sample.mp4'
    shutil.copy(root / 'tools/fixtures/tone.mp4', home / src)
    doctor = q('doctor')
    assert doctor['backend'] == backend and not doctor['web']['installed']
    assert q('--version')['license'] == 'GPL-3.0-only'
    assert q('probe', src)['video_codec'] == 'h264'
    assert q('roughcut', src, 'first.json')['frames'] == 30
    assert len(q('sheet', src, 'frames.jpg')['seconds']) == 9
    assert (home / 'frames.jpg').read_bytes().startswith(bytes([255,216]))
