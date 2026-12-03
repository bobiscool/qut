"""Optional release step after node web/build.mjs. Run with uv run web/compact.py."""
# /// script
# dependencies = ["zopfli==0.4.3"]
# ///
from pathlib import Path
import zlib
import zopfli.zlib

path = Path(__file__).with_name("render.deflate")
original = path.read_bytes()
source = zlib.decompress(original, -15)
packed = zopfli.zlib.compress(source, numiterations=10)[2:-4]
assert zlib.decompress(packed, -15) == source
if len(packed) < len(original):
    path.write_bytes(packed)
print(f"{len(original)} -> {path.stat().st_size} bytes")
