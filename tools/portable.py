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
