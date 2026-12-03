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
    v=json.loads(run('ffprobe','-v','error','-of','json','-show_streams',fn))['streams']
    video=next(x for x in v if x['codec_type']=='video')
    expect(name+'/size',(video['width'],video['height'])==(p['width'],p['height']))
    expect(name+'/frames',int(video['nb_frames'])==frames,video['nb_frames'])
    expect(name+'/duration',abs(float(video['duration'])-frames/p['fps'])<.5/p['fps'])
    if any(a['codec_type']=='audio' for a in v):
        audio=next(a for a in v if a['codec_type']=='audio')
        expect(name+'/audio_secs',float(audio['duration'])<=frames/p['fps']+.05,audio['duration'])
    result=dict(t=times,frames=frames,fps=p['fps'],speed=round(frames/p['fps']/statistics.median(times),2),size=[p['width'],p['height']],bytes=Path(fn).stat().st_size)
    report['renders'][name]=result
    print(name,result,flush=True);save()
    return fn
def raw(fn,w=64,h=36):
    b=ff('-i',fn,'-vf',f'scale={w}:{h}:flags=area','-pix_fmt','rgb24','-fps_mode','passthrough','-f','rawvideo','-')
    return [b[i:i+w*h*3] for i in range(0,len(b),w*h*3)]
def pixel(pic,x=32,y=18,w=64):
    i=3*(x+w*y)
    return tuple(pic[i:i+3])
def red(p):return p[0]>200 and p[2]<35
def blue(p):return p[2]>200 and p[0]<35
def green(p):return p[1]>100 and max(p[0],p[2])<50
def audio(fn):
    a=array.array('f');a.frombytes(ff('-i',fn,'-vn','-ar','48000','-ac','1','-f','f32le','-'))
    return a
def rms(a):return math.sqrt(sum(x*x for x in a)/max(1,len(a)))
def case(f):
    try: f()
    except Exception as e: expect(f.__name__,False,str(e)[:500])
    save()
print(work,flush=True)
expect('budget',BIN.stat().st_size<1500000)
deps=run('otool','-L',BIN).decode().splitlines()[1:]
expect('system-only',all(line.strip().startswith(('/usr/lib/','/System/Library/')) for line in deps))
for name,freq in [('red',440),('blue',880)]:
    ff('-f','lavfi','-i',f'color={name}:s=640x360:r=30:d=4','-f','lavfi','-i',f'sine=f={freq}:r=48000:d=4','-c:v','libx264','-g','30','-c:a','aac',name+'.mp4')
ff('-f','lavfi','-i','color=red:s=640x360:r=30:d=4,drawbox=x=320:y=0:w=320:h=360:color=blue:t=fill','-c:v','libx264','双色 2.mp4')
ff('-f','lavfi','-i','testsrc2=s=640x360:r=30:d=4','-vf','scale=in_color_matrix=bt601:out_color_matrix=bt709','-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709','-c:v','libx264','motion.mp4')
ff('-f','lavfi','-i','color=lime:s=200x100','-frames:v','1','tile.png')
ff('-f','lavfi','-i','sine=f=550:r=48000:d=2','tone.wav')
ff('-display_rotation','90','-i','双色 2.mp4','-c','copy','rot.mp4')
Path('bad.mp4').write_bytes(b'broken')
@case
def roughcut():
    # 3 seconds with hard audio edges and opposite-phase channels. Mixing down
    # before measuring power would erase both tones.
    signal='0.3*sin(2*PI*440*t)*(between(t,0.6,1.2)+between(t,1.8,2.4))'
    ff('-i','motion.mp4','-f','lavfi','-i',f"aevalsrc='{signal}|-{signal}':s=48000:d=3",
       '-t','3','-c:v','libx264','-c:a','aac','pauses.mp4')
    src=Path('pauses.mp4')
    digest=hashlib.sha256(src.read_bytes()).digest()
    opts=['--min-ms','400','--pad-ms','100']
    scan=q('roughcut',src,*opts)
    info=q('roughcut',src,'tight.json',*opts)
    expect('roughcut/scan',scan['project'] is None and scan['clips']==info['clips'])
    expect('roughcut/ranges',[(x['start'],x['frames'],x['at']) for x in info['clips']]==[(15,24,0),(51,24,24)],info['clips'])
    expect('roughcut/frames',info['frames']==48 and info['removed_frames']==42)
    expect('roughcut/relative',json.loads(Path('tight.json').read_bytes())['clips'][0]['src']==src.name)
    q('roughcut',src,'tight.json',ok=False)
    q('roughcut','motion.mp4','no-track.json',ok=False)
    q('roughcut',src,'silent.json','--db','0',ok=False)
    expect('roughcut/no_output',not Path('no-track.json').exists() and not Path('silent.json').exists())
    expect('roughcut/unchanged',hashlib.sha256(src.read_bytes()).digest()==digest)
    q('render','tight.json','tight.mp4')
    ref=raw(src)
    actual=raw('tight.mp4')
    expected=ref[15:39]+ref[51:75]
    mae=[sum(abs(x-y) for x,y in zip(a,b))/len(a) for a,b in zip(expected,actual)]
    expect('roughcut/video',len(actual)==48 and max(mae)<5,round(max(mae),3))
    pcm=array.array('f')
    pcm.frombytes(ff('-i','tight.mp4','-vn','-af','pan=mono|c0=c0','-ar','48000','-f','f32le','-'))
    expect('roughcut/audio',len(pcm)>74000 and all(rms(pcm[i:i+1920])<.01 for i in [1000,37000,73500]) and
           all(rms(pcm[i:i+1920])>.08 for i in [16000,56000]))

@case
def cuts():
    p=project(make(n=48),dict(id='B',src='blue.mp4',frames=45))
    f=render('cut',p); frames=raw(f)
    expect('cut/every_frame',len(frames)==93 and all((red if i<48 else blue)(pixel(pic)) for i,pic in enumerate(frames)))
    a=audio(f)
    def freq(i):
        x=a[i:i+24000];return 2*sum(u<0<=v for u,v in zip(x,x[1:]))
    expect('cut/frequencies',abs(freq(12000)-440)<6 and abs(freq(95000)-880)<6,[freq(12000),freq(95000)])
    p['clips'][1]['dissolve']=12
    f=render('mix',p,3); frames=raw(f)
    errors=[]
    for i,pic in enumerate(frames):
        r,g,b=pixel(pic);goal=min(1,max(0,(i-36)/12))*255
        errors.append(max(abs(b-goal),abs(r-255+goal),g))
    expect('mix/linear_RGB',max(errors)<12,max(errors))
    expect('mix/no_dark_frames',min(sum(pixel(pic)) for pic in frames)>238)
    a=audio(f)
    expect('mix/no_audio_gap',min(rms(a[j:j+960]) for j in range(0,len(a)-960,960))>.03)
    sheet=q('sheet',f,'nine.jpg')
    expect('sheet/count',len(sheet['seconds'])==9 and Path('nine.jpg').stat().st_size>3000)
    jpg=raw('nine.jpg')[0]
    expect('sheet/order',red(pixel(jpg,10,6)) and blue(pixel(jpg,52,30)))
@case
def geometry():
    f=render('pan',project(make('双色 2.mp4',**{'from':[2,0,.5],'to':[2,1,.5]})))
    pics=raw(f)
    expect('pan/extremes',red(pixel(pics[0])) and blue(pixel(pics[-1])))
    f=render('mirror',project(make('双色 2.mp4',mirror=True)))
    p=raw(f)[0]
    expect('mirror/direction',red(pixel(p,50)) and blue(pixel(p,10)))
    f=render('rotate',project(make('rot.mp4'),w=360,h=640))
    p=raw(f)[0];expect('rotate/metadata',blue(pixel(p,32,6)) and red(pixel(p,32,30)),[pixel(p,32,6),pixel(p,32,30)])
    f=render('focus',project(make('双色 2.mp4',**{'from':[1,.9,.5]}),w=360,h=640))
    expect('portrait/focus',all(blue(pixel(pic)) for pic in raw(f)))
@case
def layers():
    t=dict(id='title',text='试剪 QUT\n第二行',rect=[.1,.5,.8,.45],size=46,on='A',offset=10,frames=30)
    solo=raw(render('solo_title',project(layers=[t])))
    expect('text/base_video',all(red(pixel(pic,3,3)) for pic in solo))
    v=dict(id='inset',video='blue.mp4',rect=[.05,.05,.35,.35],end_rect=[.6,.05,.35,.35],on='A',offset=6,frames=40)
    img=dict(id='sticker',image='tile.png',rect=[.05,.05,.18,.16],end_rect=[.78,.05,.18,.16],on='A',offset=2,frames=44)
    p=project(layers=[t,v,img])
    f=render('overlay',p); pics=raw(f)
    expect('pip/moves',blue(pixel(pics[7],16,10)) and blue(pixel(pics[44],46,10)))
    expect('png/moves',green(pixel(pics[3],10,4)) and green(pixel(pics[44],55,4)),[pixel(pics[3],10,4),pixel(pics[44],55,4)])
    expect('overlay/gone',all(red(pixel(pics[55],x,y)) for x in range(64) for y in range(36)))
    def white(pic,y1,y2):return sum(min(pixel(pic,x,y))>160 for x in range(64) for y in range(y1,y2))
    def glyphs(i):return white(pics[i],18,35)
    expect('text/both_lines',white(pics[20],18,26)>3 and white(pics[20],26,35)>3,[white(pics[20],18,26),white(pics[20],26,35)])
    visible=[i for i in range(len(pics)) if glyphs(i)>3]
    expect('text/window',visible==list(range(10,40)),visible)
@case
def clocks():
    for k,take in [('slow',30),('fast',90),('hold',0)]:
        c=make('motion.mp4',60,start=12,**({'take':take} if take else {'freeze':True}))
        f=render(k,project(c)); out=raw(f); src=raw('motion.mp4')
        mae=lambda p,q: sum(abs(u-v) for u,v in zip(p,q))/len(p)
        errors=[mae(pic,src[12+int(i*take/60)]) for i,pic in enumerate(out)]
        expect(k+'/mae',statistics.mean(errors)<4,round(statistics.mean(errors),3))
    f=render('sync',project(make(gain=0),layers=[dict(id='beep',audio='tone.wav',on='A',offset=15,frames=30,gain=.8,fade=3)]))
    a=audio(f); env=[rms(a[i:i+480]) for i in range(0,len(a),480)]
    audible=[i for i,x in enumerate(env) if x>.003]
    expect('audio/anchor',abs(audible[0]-50)<=2 and abs(audible[-1]-149)<=2,[audible[0],audible[-1]])
    expect('audio/fade',env[52]<env[57]<env[65] and env[145]<env[142]<env[120])
@case
def stress():
    for fps in (24,25,30,50,60):
        f=render('rate'+str(fps),project(make(n=fps*2),fps=fps,w=320,h=180))
        expect(f'fps{fps}/decode',len(raw(f))==fps*2)
    p=project(*[dict(id=str(i),src=('red.mp4','blue.mp4')[i%2],frames=4,gain=0) for i in range(100)],w=320,h=180)
    pics=raw(render('100cuts',p))
    bad=[i for i,p in enumerate(pics) if not (blue if (i//4)%2 else red)(pixel(p))]
    expect('stress/every_cut',len(pics)==400 and not bad,bad[:20])
    f=render('4k',project(make(n=30),w=3840,h=2160))
    expect('4k/decode',len(raw(f))==30)
@case
def safety():
    p=project(make(n=45),dict(id='B',src='blue.mp4',frames=45,dissolve=8),layers=[dict(id='m',on='B',audio='tone.wav',offset=2,frames=25)])
    src=dump('original.json',p); before=Path(src).read_bytes()
    q('patch',src,dump('op.json',{'A':{'frames':60}}),'next.json')
    new=q('plan','next.json')
    expect('patch/anchor',new['layers'][0]['at']==54 and Path(src).read_bytes()==before)
    q('patch',src,dump('op.json',{'A':{'frames':60},'m':{'offset':99}}),'wrong.json',ok=False)
    expect('patch/rollback',not Path('wrong.json').exists())
    q('render',src,'bad.mp4',ok=False)
    expect('no_overwrite',Path('bad.mp4').read_bytes()==b'broken')
    q('render',dump('bad.json',project(make('bad.mp4'))),'missing.mp4',ok=False)
    expect('no_partial',not Path('missing.mp4').exists() and not list(work.glob('.fc-*.mp4')))
    for i,k in enumerate([{'take':0},{'gain':-1},{'dissolve':2},{'from':[0,.5,.5]},{'start':-1},{'gain':1.5},{'frames':0},{'frames':160},{'freeze':True,'take':5},{'src':'missing.mov'},{'src':'tone.wav'},{'unused':1},{'id':''}]):
        q('plan',dump('bad.json',project({**make(),**k})),ok=False)
        expect('reject/'+str(i),True,k)
    q('plan',dump('bad.json',project(make(),make())),ok=False)
    expect('reject/duplicates',True)
@case
def agent_flow():
    expect('init/frames',q('init','red.mp4','first.json')['frames']==120)
    expect('init/relative',json.loads(Path('first.json').read_bytes())['clips'][0]['src']=='red.mp4')
    p=project(make(n=45),dict(id='target',src='blue.mp4',frames=34,dissolve=7),
              dict(id='out',src='motion.mp4',frames=35),
              layers=[dict(id='caption',on='target',offset=2,frames=23,rect=[.1,.45,.8,.45],text='试剪标记',size=42,fade=3)])
    f=render("context",p)
    t=time.monotonic()
    window=q('preview','context.json','target','window.mp4')
    expect('preview/range',window['start']==23 and window['frames']==64,round(time.monotonic()-t,4))
    ref=raw(f)[23:87]
    part=raw('window.mp4')
    expect('preview/count',len(part)==len(ref)==64,len(part))
    errs=[sum(abs(a-b) for a,b in zip(x,y))/len(x) for x,y in zip(ref,part)]
    expect('preview/timing_and_color',max(errs)<3,round(max(errs),3))
    q('preview','context.json','missing','none.mp4',ok=False)
    expect('preview/unknown',not Path('none.mp4').exists())
    q('review','review','first.json','context.json')
    html=Path('review/index.html').read_text()
    expect('review/no_local_path',str(work) not in html and 'motion.mp4' not in html)
    expect('review/assets',all(Path('review',str(i)+'.mp4').is_file() for i in [1,2]))
    expect('review/player','<video' in html and '__VERSIONS__' not in html)
    expect('review/content',raw('review/2.mp4')[50][2]>180)
@case
def prior():
    if len(sys.argv)<2:return
    root=Path(sys.argv[1]).resolve()
    img=str(root/'media/中文 贴图_徽章.png')
    for label,width,height,name in [('wide',1920,1080,'横'),('vertical',1080,1920,'竖')]:
        src=str(root/('exports/真实素材完整验收_'+name+'屏1080p60.mp4'))
        old=hashlib.sha256(Path(src).read_bytes()).digest()
        p=project(make(src,1800,to=[1.1,.5,.5]),dict(id='B',src=src,start=1770,frames=1800,dissolve=30),w=width,h=height,fps=60,
            layers=[dict(id='sticker',on='A',image=img,rect=[.04,.1,.2,.2],end_rect=[.55,.1,.24,.2],fade=10,offset=180,frames=120),
                dict(id='title',on='B',text='时间线验证\n双轨叠化与关键帧\n1080p / 60fps',rect=[.18,.6,.64,.25],frames=160,size=45,fade=16),
                dict(id='music',on='A',audio=str(root/'media/bgm_chord.m4a'),frames=120,gain=.35,fade=20)])
        file=render(label,p)
        expect(label+'/source_unchanged',hashlib.sha256(Path(src).read_bytes()).digest()==old)
        pixels=raw(file,8,8)
        expect(label+'/decode_all',len(pixels)==3570,len(pixels))
        expect(label+'/no_black',min(max(frame) for frame in pixels)>10,min(max(frame) for frame in pixels))
        a=audio(file)
        expect(label+'/av_duration',abs(len(a)/48000-59.5)<.04,round(len(a)/48000,5))
save()
print('CHECKS',len(report['checks']),'FAIL',report['failures'],flush=True)
sys.exit(bool(report['failures']))
