"""Short sample encode/decode matrix. Only the harness uses FFmpeg."""
import json, math, os, array, subprocess as sp, sys, tempfile
from pathlib import Path
root = Path(__file__).resolve().parents[1]
binary = root/'target/release/qut'
(root/'qa').mkdir(exist_ok=True)
work = Path(tempfile.mkdtemp(prefix='codecs-',dir=root/'qa')) if len(sys.argv)<2 else Path(sys.argv[1]).resolve()
print(work,flush=True)
os.chdir(work)
def run(*args):
    return sp.check_output(args,timeout=90)
def make(name,video,audio,dim='640x360'):
    if Path(name).exists(): return
    cmd=['ffmpeg','-nostdin','-v','error']
    if video: cmd+=['-f','lavfi','-i','testsrc2=d=1:s='+dim+':r=30']
    if audio: cmd+=['-f','lavfi','-i','sine=d=1:f=440:r=48000']
    run(*cmd,*video.split(),*audio.split(),name)
