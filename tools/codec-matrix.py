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
videos = {
'h264.mp4':('-c:v libx264','-c:a aac'),
'hevc.mp4':('-c:v libx265 -x265-params log-level=error:pools=2 -tag:v hvc1','-c:a aac'),
'hevc10.mp4':('-c:v libx265 -pix_fmt yuv420p10le -x265-params log-level=error:pools=2 -tag:v hvc1','-c:a aac'),
'prores.mov':('-c:v prores_ks -profile:v 2 -pix_fmt yuv422p10le','-c:a pcm_s16le'),
'vp9.webm':('-c:v libvpx-vp9 -speed 7 -deadline realtime','-c:a libopus'),
'av1.mp4':('-c:v libsvtav1 -preset 11 -svtav1-params lp=2','-c:a aac'),
'mkv.mkv':('-c:v libx264','-c:a aac'),
'4k.mp4':('-c:v libx264 -preset ultrafast','-c:a aac','3840x2160')}
audio = {'wav.wav':'pcm_s16le','aac.m4a':'aac','mp3.mp3':'libmp3lame','flac.flac':'flac','opus.ogg':'libopus'}
for name,params in videos.items(): make(name,*params)
for name,codec in audio.items(): make(name,'','-c:a '+codec)
if '--fixtures' in sys.argv:sys.exit(0)
