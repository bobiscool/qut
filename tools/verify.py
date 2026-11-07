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
def run(*cmd):
    return subprocess.check_output(cmd,timeout=300)
def q(*args,ok=True):
    env=dict(os.environ,PATH='/usr/bin:/bin')
    p=subprocess.run([BIN,*args],capture_output=True,env=env,timeout=240)
    try: x=json.loads(p.stdout)
    except Exception: raise RuntimeError((args,p.returncode,p.stderr[:250]))
    if (p.returncode==0)!=ok or x['ok']!=ok: raise ValueError((args,str(x)[:350]))
    return x.get('data',x)
def dump(name,obj):
    Path(name).write_text(json.dumps(obj,ensure_ascii=False))
    return name
def ff(*args):return run('ffmpeg','-nostdin','-v','error',*args)
def make(clip='red.mp4',n=60,**extra):return dict(id='A',src=clip,frames=n,**extra)
def project(*clips,layers=None,w=640,h=360,fps=30):
    return dict(width=w,height=h,fps=fps,clips=list(clips or [make()]),layers=layers or [])
def render(name,p,repeat=1):
    req=dump(name+'.json',p)
    frames=sum(c['frames']-c.get('dissolve',0) for c in p['clips'])
    times=[]
    for i in range(repeat):
        fn=name+str(i)+'.mp4'
        t=time.monotonic()
        q('render',req,fn)
        times.append(round(time.monotonic()-t,4))
