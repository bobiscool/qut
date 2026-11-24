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
report={}
for backend in ['apple','web']:
    def q(*args):
        env=dict(os.environ,PATH='/usr/bin:/bin',QUT_BACKEND=backend)
        r=sp.run([binary,*args],capture_output=True,timeout=90,env=env)
        res=json.loads(r.stdout)
        if not res['ok']:raise RuntimeError(res['error'])
        return res['data']
    for name in [*videos,*audio,'hevc-out','4k-hevc-out']:
        hevc=name.endswith('-out')
        src=('4k.mp4' if name.startswith('4k') else 'h264.mp4') if name in audio or hevc else name
        clip=dict(src=src,id='a',frames=18,gain=0 if name in audio else 1,to=[1.1,.52,.5])
        w,h=(3840,2160) if src=='4k.mp4' else (640,360)
        layers=[dict(id='b',on='a',audio=name,frames=18)] if name in audio else []
        Path('edit.json').write_text(json.dumps(dict(width=w,height=h,fps=30,clips=[clip],layers=layers)))
        out=backend+'-'+name+'-result.mp4'
        row=report[backend+'/'+name]={'metadata':False,'plan':False,'render':False}
        try:
            info=q('probe',name if name in audio else src)
            row.update(metadata=True,video_codec=info.get('video_codec'),audio_codec=info.get('audio_codec'))
            q('plan','edit.json')
            row.update(plan=True)
            data=q('render','edit.json',out,'--codec','hevc' if hevc else 'h264')
            v=json.loads(run('ffprobe','-v','error','-show_streams','-of','json',out))['streams']
            video=next(i for i in v if i['codec_type']=='video')
            sound=next(i for i in v if i['codec_type']=='audio')
            assert (video['width'],video['height'],int(video['nb_frames']))==(w,h,18)
            assert video['codec_name']==('hevc' if hevc else 'h264') and sound['codec_name']=='aac'
            pixels=run('ffmpeg','-v','error','-i',out,'-vf','scale=16:9','-pix_fmt','rgb24','-f','rawvideo','-')
            assert len(pixels)==18*16*9*3 and all(max(pixels[i:i+432])>100 for i in range(0,len(pixels),432))
            samples=array.array('f');samples.frombytes(run('ffmpeg','-v','error','-i',out,'-vn','-ac','1','-ar','48000','-f','f32le','-'))
            assert .58<len(samples)/48000<.65 and math.sqrt(sum(x*x for x in samples)/len(samples))>.01
            row.update(render=True,output=video['codec_name']+'+'+sound['codec_name'])
        except Exception as e:
            row['error']=str(e).replace(str(work),'[fixture]')[:185]
        print(backend,name,row,flush=True)
        Path('report.json').write_text(json.dumps(report,indent=2)+'\n')
