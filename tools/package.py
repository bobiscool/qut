"""Stage standalone executables with license notices and SHA-256 checksums."""
import argparse
import hashlib
import json
import shutil
import subprocess
import zlib
from pathlib import Path

root = Path(__file__).resolve().parents[1]
targets = {
    "macos-arm64": "aarch64-apple-darwin",
    "win-x64": "x86_64-pc-windows-msvc",
    "linux-aarch64": "aarch64-unknown-linux-musl",
    "linux-x86_64": "x86_64-unknown-linux-musl",
}
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--platform", choices=targets, help="package a single platform")
parser.add_argument("--binary", type=Path, help="path to a single release binary")
parser.add_argument("--windows-gnu",action="store_true",help="use GNU dependency notices for a MinGW binary")
args = parser.parse_args()
if args.windows_gnu:
    targets["win-x64"]="x86_64-pc-windows-gnu"
if args.binary and not args.platform:
    parser.error("--binary requires --platform")
out = root / "dist/0.3"
if args.platform:
    out /= args.platform
out.mkdir(parents=True, exist_ok=True)
addon = len(zlib.decompress((root / "web/render.deflate").read_bytes(), -15))
report = {}
notices = {}
for name, target in targets.items():
    if args.platform and name != args.platform:
        continue
    exe = "qut.exe" if name.startswith("win") else "qut"
    filename = exe if args.platform else "qut-" + name + Path(exe).suffix
    src = args.binary or (root / "target/release" / exe if args.platform or name == "macos-arm64"
                          else out / filename)
    size = src.stat().st_size
    if size >= 1_500_000 or size + addon >= 4_000_000:
        raise SystemExit(f"Over budget: {name} ({size}, {size + addon})")
    binary = out / filename
    if src.resolve() != binary.resolve():
        shutil.copy(src, binary)
    report[filename] = dict(binary_bytes=size, addon_bytes=addon, total_bytes=size + addon,
                           sha256=hashlib.sha256(binary.read_bytes()).hexdigest())
    print(filename, size, size + addon)
    packages = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--offline", "--format-version", "1",
         "--filter-platform", target], cwd=root))["packages"]
    for package in packages:
        if package["source"] is None:
            continue
        key = package["name"] + " " + package["version"]
        folder = Path(package["manifest_path"]).parent
        files = [p for p in folder.iterdir() if p.name.lower() in
                 ("license-mit", "license-mit.md", "license-unicode")]
        if not files:
            raise SystemExit("Check license files for " + key)
        notices[key] = "\n".join(p.read_text() for p in sorted(files))

for filename in ("LICENSE", "NOTICE.md"):
    shutil.copy(root / filename, out)
(out / "RUST-LICENSES.txt").write_text(
    "\n".join(k + "\n" + notices[k] for k in sorted(notices)), encoding="utf-8")
(out / "sizes.json").write_text(json.dumps(report, indent=2) + "\n")
(out / "SHA256SUMS").write_text("".join(
    row["sha256"] + "  " + name + "\n" for name, row in report.items()))
