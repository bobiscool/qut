"""Package the four artifacts without dev dependencies. Run after a Mac and cross build."""
import hashlib, json, shutil, zipfile, zlib
from pathlib import Path
root = Path(__file__).resolve().parents[1]
out = root / "dist/0.2"
out.mkdir(parents=True, exist_ok=True)
shutil.copy(root/'target/release/qut',out/'qut-macos-arm64')
addon = len(zlib.decompress((root/'web/render.deflate').read_bytes(),-15))
report = {}
for name in ("macos-arm64","win-x64","linux-aarch64","linux-x86_64"):
    suffix = ".exe" if name.startswith("win") else ""
    src = out / ("qut-"+name+suffix)
    arc = out / ("qut-"+name+".zip")
    size = src.stat().st_size
    total = size + addon
    if size >= 1_500_000 or total >= 4_000_000:
        raise SystemExit(f"Over budget: {name} ({size}, {total})")
    with zipfile.ZipFile(arc,'w',compression=zipfile.ZIP_DEFLATED,compresslevel=9) as z:
        z.write(src,'qut'+suffix)
    with zipfile.ZipFile(arc) as z:
        assert z.namelist()==['qut'+suffix] and z.read('qut'+suffix)==src.read_bytes()
    report[name] = dict(binary_bytes=size,addon_bytes=addon,total_bytes=total,
                        zip_bytes=arc.stat().st_size,sha256=hashlib.sha256(arc.read_bytes()).hexdigest())
    print(name, size, total, arc.stat().st_size)
(out/'sizes.json').write_text(json.dumps(report, indent=2)+'\n')
(out/'SHA256SUMS').write_text(''.join(row['sha256']+'  qut-'+name+'.zip\n' for name,row in report.items()))
