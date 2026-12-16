"""Assemble a Release from the four tested executables. Run on Linux with Python 3.11+."""
import argparse
from hashlib import sha256
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import tomllib

root = Path(__file__).resolve().parents[1]
version = tomllib.loads((root / "Cargo.toml").read_text())["package"]["version"]
tag = (root / ".github/release.txt").read_text().strip()
if tag != "v" + version:
    raise SystemExit("Release tag does not match Cargo.toml")
artifacts = root / "dist" / ".".join(version.split(".")[:2])
output = root / "dist/publish"
files = {
    "macos-arm64": "qut-macos-arm64",
    "win-x64": "qut.exe",
    "linux-x86_64": "qut-linux-x64",
    "linux-aarch64": "qut-linux-arm64",
}
upstream = {
    "core": ("1.62.0", "03d524ffa1a1429616bcd4434f97714a77432bd7"),
    "encoder": ("1.65.0", "cd6612380c7e3f1261d74b9b550e6fc3b65a53bc"),
}
ffmpeg = "60a2818f76dcd1fee3155b1791304af104a0fc1b"


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def check_arch(platform, path):
    data = path.read_bytes()
    if platform == "win-x64":
        pe = int.from_bytes(data[60:64], "little")
        return data[:2] == b"MZ" and data[pe:pe+6] == b"PE\0\0\x64\x86"
    if platform == "macos-arm64":
        return data[:8] == bytes.fromhex("cffaedfe0c000001")
    machine = 183 if platform == "linux-aarch64" else 62
    return data[:6] == b"\x7fELF\x02\x01" and int.from_bytes(data[18:20], "little") == machine


def source_tree(temp, cache):
    src = temp / f"qut-{version}"
    src.mkdir()
    # Archive the tag's tracked files only. Never include .git, local QA or user media.
    archive = temp / "tracked.tar"
    subprocess.run(["git", "archive", "--output", archive, "HEAD"], cwd=root, check=True)
    subprocess.run(["tar", "-xf", archive, "-C", src], check=True)
    cargo = ["cargo", "vendor", "--locked", "--versioned-dirs"]
    if cache:
        cargo.append("--offline")
    config = subprocess.check_output(cargo + ["vendor"], cwd=src)
    (src / ".cargo").mkdir()
    (src / ".cargo/config.toml").write_bytes(config)
    third = src / "upstream"
    third.mkdir()
    for name, (v, commit) in upstream.items():
        checkout = (cache or temp) / f"{name}-src"
        if not cache:
            subprocess.run(["git", "clone", "--depth=1", "--no-checkout", "--filter=blob:none",
                            "--branch", "v" + v, "https://github.com/Vanilagy/mediabunny.git",
                            checkout], check=True)
        if subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=checkout).decode().strip() != commit:
            raise SystemExit(f"Unexpected {name} source revision")
        paths = ["LICENSE", "README.md", "package.json", "package-lock.json", "tsconfig.json",
                 "tsdoc.json", "api-extractor.json", "scripts", "shared", "src", "packages",
                 "docs/api-config.json"]
        if name == "encoder":
            paths.append("tsconfig.packages.json")
        if not cache:
            subprocess.run(["git", "checkout", "HEAD", "--", *paths], cwd=checkout, check=True)
        destination = third / ("mediabunny-" + v)
        destination.mkdir()
        # Export only checked-in paths, without downloading example media from the sparse clone.
        subprocess.run(["git", "diff", "--cached", "--exit-code", commit, "--", *paths],
                       cwd=checkout, check=True)
        names = subprocess.check_output(["git", "ls-files", "-z", "--", *paths], cwd=checkout)
        subprocess.run(["git", "checkout-index", "--stdin", "-z", f"--prefix={destination}/"],
                       cwd=checkout, input=names, check=True)

    ff = third / ("ffmpeg-" + ffmpeg + ".tar.gz")
    if cache:
        shutil.copyfile(cache / "ffmpeg-source.tar.gz", ff)
    else:
        subprocess.run(["curl", "--retry", "3", "-fsSL", "-o", ff,
                        "https://codeload.github.com/FFmpeg/FFmpeg/tar.gz/" + ffmpeg], check=True)
    if digest(ff) != "50cac4cd224ec15e613b2180e654466a2ee25f86dde77c88228b80cda69f7351":
        raise SystemExit("FFmpeg archive checksum mismatch")
    return src


def stage(cache):
    output.mkdir(exist_ok=True, parents=True)
    if any(output.iterdir()):
        raise SystemExit("Use an empty dist/publish to avoid uploading unrelated files")
    notices = [(root / "NOTICE.md").read_text()]
    for platform, name in files.items():
        folder = artifacts / platform
        binary = folder / ("qut.exe" if platform == "win-x64" else "qut")
        checksum, filename = (folder / "SHA256SUMS").read_text().split()
        if filename != binary.name or digest(binary) != checksum or not check_arch(platform, binary):
            raise SystemExit(f"Wrong artifact or checksum for {platform}")
        shutil.copyfile(binary, output / name)
        (output / name).chmod(0o755)
        notice = (folder / "RUST-LICENSES.txt").read_text(encoding="utf-8")
        if notice not in notices:
            notices.append(notice)
    shutil.copyfile(root / "LICENSE", output / "LICENSE")
    with tempfile.TemporaryDirectory() as work:
        src = source_tree(Path(work), cache)
        encoder = src / "upstream/mediabunny-1.65.0/packages/aac-encoder"
        for path in [encoder / "LICENSE", encoder / "licenses/ffmpeg/COPYING.LGPLv2.1",
                     encoder / "licenses/ffmpeg/LICENSE.md", root / "docs/musl-COPYRIGHT"]:
            notices.append(path.read_text())
        (output / "THIRD-PARTY.txt").write_text("\n\n".join(notices), encoding="utf-8")
        with tarfile.open(output / f"{src.name}-source.tar.gz", "w:gz", compresslevel=3) as tar:
            tar.add(src, arcname=src.name)
    rows = [f"{digest(path)}  {path.name}\n" for path in sorted(output.iterdir())]
    (output / "SHA256SUMS").write_text("".join(rows))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, help="directory containing pre-fetched upstream sources")
    stage(parser.parse_args().cache)
