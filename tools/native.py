"""Smoke-test the default native engine with a clean home and no browser."""
import json
import os
import sys
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory
import traceback


def report_failure(exc_type, exc, tb):
    # Surface the failing assertion and HRESULT even in the Actions summary.
    if os.environ.get("GITHUB_ACTIONS"):
        frame = traceback.extract_tb(tb)[-1]
        detail = f"{frame.line} — {exc_type.__name__}: {exc}"
        message = detail.encode("ascii", "backslashreplace").decode("ascii")
        message = message.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
        print(f"::error file=tools/native.py,line={frame.lineno}::{message}", flush=True)
    sys.__excepthook__(exc_type, exc, tb)


sys.excepthook = report_failure

root = Path(__file__).resolve().parents[1]
windows = sys.platform == 'win32'
exe = (Path(sys.argv[1]) if len(sys.argv) > 1 else
       root / "target/release" / ("qut.exe" if windows else "qut")).resolve()
backend = "mf" if windows else "apple"
with TemporaryDirectory(prefix="qut-native-") as tmp:
    home = Path(tmp)
    env = dict(os.environ, QUT_HOME=tmp, QUT_BROWSER="no-browser")
    env.pop("QUT_BACKEND", None)

    def q(*args, ok=True):
        p = subprocess.run([exe, *args], env=env, cwd=tmp, capture_output=True, timeout=90)
        if not p.stdout:
            raise RuntimeError(f"{args[0]} exited {p.returncode:#x} without JSON: {p.stderr[:500]!r}")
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
    edit = dict(width=320, height=180, fps=30, clips=[
        dict(id='open', src=src, frames=18),
        dict(id='end', src=src, start=9, take=15, frames=18, dissolve=6, mirror=True)
    ], layers=[
        dict(id='title', on='end', text='Qut · テスト', offset=2, frames=14,
             rect=[.1, .65, .8, .3], fade=2, size=24),
        dict(id='sfx', on='end', audio=src, offset=-2, frames=15, gain=.1)
    ])
    (home / 'cut.json').write_text(json.dumps(edit),encoding='utf-8')
    assert q('plan','cut.json')['clips'][1]['at'] == 12
    assert q('doctor','project','cut.json')['backend'] == backend
    assert q('preview','cut.json','end','preview.mp4')['frames'] == 30
    assert q('render','cut.json','final.mp4')['frames'] == 30
    info = q('probe','final.mp4')
    assert info['video_codec']=='h264' and info['audio_codec']=='aac', info
    assert abs(info['seconds']-1)<.07 and (info['width'],info['height'])==(320,180)
    assert q('roughcut','final.mp4')['frames']>0
    q('render','cut.json','final.mp4',ok=False)
    shutil.copy(home/'cut.json',home/'Café 01.json')
    q('review','review','Café 01.json')
    html=(home/'review/index.html').read_text(encoding='utf-8')
    assert '"name":"Café 01"' in html and '__LOCALES__' not in html
    assert not (home/'addons').exists()
    print('PASS',backend,'native audio, video, roughcut, sheet, plan, preview and export')
