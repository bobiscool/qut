"""Run against a release binary on Windows, Linux or Mac. No Python packages required."""
import json, os, shutil, subprocess, sys, tempfile, time, urllib.request
from pathlib import Path

root = Path(__file__).resolve().parents[1]
paths = [arg for arg in sys.argv[1:] if arg!='--offline']
exe = (Path(paths[0]) if paths else root/'target/release'/('qut.exe' if os.name=='nt' else 'qut')).resolve()
with tempfile.TemporaryDirectory(prefix='qut-test-') as path:
    tmp = Path(path)
    env = dict(os.environ, QUT_HOME=path, QUT_BACKEND='web')
    def run(*args, ok=True, **extra):
        r = subprocess.run([exe,*args],cwd=tmp,env={**env,**extra},capture_output=True,timeout=90)
        x = json.loads(r.stdout)
        assert x['ok']==ok and (r.returncode==0)==ok, (args,x)
        return x['data'] if ok else x['error']
    before = run('doctor')
    assert not before['web']['installed'] and before['binary_bytes']==before['installed_bytes']==exe.stat().st_size
    assert before['binary_bytes']<1_500_000 and before['web']['next']=='qut add web'
    shutil.copy(root/'tools/fixtures/tone.mp4',tmp/'a b.mp4')
    data = {'width':320,'height':180,'fps':30,'clips':[{'id':'A','src':'a b.mp4','frames':24}]}
    project = tmp/'edit.json'
    project.write_text(json.dumps(data))
    assert run('compile','edit.json')['plan']['frames']==24
    assert 'add web' in run('plan','edit.json',ok=False)
    assert 'invalid arguments' in run('add','untrusted',ok=False)
    info = run('add','web')
    assert info==run('add','web')
    addon = tmp/'addons/web.js'
    assert info['installed_bytes']==exe.stat().st_size+addon.stat().st_size==before['web']['with_web_bytes']<4_000_000
    print('Installed:',info['installed_bytes'],flush=True)
    assert 'QUT_BROWSER' in run('doctor','web',QUT_BROWSER='does-not-exist',ok=False)
    original = addon.read_bytes()
    altered = original[:-1]+bytes([original[-1]^1])
    addon.write_bytes(altered)
    assert run('doctor')['web']['conflict']
    for args in [('add','web'),('doctor','web'),('remove','web')]:
        run(*args,ok=False)
        assert addon.read_bytes()==altered
    addon.write_bytes(original)
    if '--offline' not in sys.argv:
        caps = run('doctor','web')
        assert caps['avc'] and caps['video_decoder'], caps
        scan = run('roughcut','a b.mp4')
        assert scan['project'] is None and scan['frames']==30 and scan['removed_frames']==0
        assert run('roughcut','a b.mp4','rough.json')['clips']==scan['clips']
        assert run('compile','rough.json')['plan']['clips'][0]['id']=='cut001'
        assert run('init','a b.mp4','init.json')['frames']==30
        assert json.loads((tmp/'init.json').read_bytes())['clips'][0]['src']=='a b.mp4'
        (tmp/'change.json').write_text('{"A":{"frames":21}}')
        run('patch','edit.json','change.json','v2.json')
        assert run('plan','v2.json')['frames']==21
        test = run('doctor','project','v2.json')
        assert test['sample_frames']==21 and test['sample_export']['video_codec']=='h264'
        run('render','v2.json','bad.mp4','--codec','invalid',ok=False)
        assert not (tmp/'bad.mp4').exists()
        assert run('preview','v2.json','A','preview.mp4')['frames']==21
        assert run('render','edit.json','out.mp4')['frames']==24
        probe = run('probe','out.mp4')
        assert probe['video'] and probe['audio'] and abs(probe['seconds']-.8)<.001, probe
        assert len(run('sheet','out.mp4','out.jpg')['seconds'])==9
        assert (tmp/'out.jpg').read_bytes().startswith(b'\xff\xd8')
        p = subprocess.Popen([exe,'studio','edit.json','--no-open'],cwd=tmp,env=env,stdout=subprocess.PIPE)
        try:
            url = json.loads(p.stdout.readline())['url']
            assert url.startswith('http://127.0.0.1:')
            def state(rev):
                for _ in range(200):
                    with urllib.request.urlopen(url+'state',timeout=5) as r:
                        obj = json.load(r)
                    if obj['revision']>=rev:
                        return obj['versions'][0]
                    time.sleep(.2)
                raise AssertionError(obj)
            a = state(1)
            assert a['plan']['frames']==24
            project.write_bytes((tmp/'v2.json').read_bytes())
            b = state(2)
            assert b['plan']['frames']==21 and b['file']!=a['file']
            req = urllib.request.Request(url+b['file'],headers={'Range':'bytes=0-15'})
            with urllib.request.urlopen(req,timeout=5) as r:
                assert r.status==206 and b'ftyp' in r.read()
        finally:
            p.terminate()
            p.wait(timeout=10)
    assert run('remove','web')==before==run('remove','web')
    assert not addon.exists()
    # Linux ELF supports padding a throwaway copy. Check both sides of the byte limit.
    if sys.platform.startswith('linux'):
        size_check = tmp/'size-check'
        shutil.copy(exe,size_check)
        exe = size_check
        for size in [4_000_000,3_999_999]:
            with exe.open('r+b') as f:
                f.truncate(size-before['web']['addon_bytes'])
            if size==4_000_000:
                assert 'budget exceeded' in run('add','web',ok=False)
                assert not addon.exists()
            else:
                assert run('add','web')['installed_bytes']==size
                run('remove','web')
    print('PASS',before['platform'],before['arch'],'offline only' if '--offline' in sys.argv else 'including render and studio reload')
