"""End-to-end verification. Only the test harness needs Python, ffmpeg and ffprobe."""
import array, hashlib, json, math, os, random, statistics, subprocess, sys, tempfile, time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
BIN=(ROOT/'target/release/qut').resolve()
OUT=ROOT/'qa'
OUT.mkdir(exist_ok=True)
work=Path(tempfile.mkdtemp(prefix="run-",dir=OUT))
os.chdir(work)
report={'bytes':BIN.stat().st_size,'renders':{},'checks':{},'failures':[]}
def save():
    (work/'results.json').write_text(json.dumps(report,ensure_ascii=False,indent=2))
def expect(name,ok,value=None):
    report['checks'][name]={'pass':bool(ok),'value':value}
    if not ok:
        print('FAIL',name,value,flush=True)
        report['failures'].append(name)
