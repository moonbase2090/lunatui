#!/usr/bin/env python3
# Writes the zlib streams in lunatui-fonts/fonts/deflated from the font files beside them.
# Run it again whenever a bundled font file changes; the lunatui-fonts tests check that every
# stream decompresses to its original file. Streams written by another zlib build may
# differ byte for byte, so --check compares the decompressed bytes.
#
# Usage: deflate-fonts.py [--check]
import pathlib
import sys
import zlib

fonts = pathlib.Path(__file__).resolve().parent.parent / "lunatui-fonts" / "fonts"
check = "--check" in sys.argv[1:]
stale = []
for source in sorted(list(fonts.glob("*.ttf")) + list(fonts.glob("compact/*.ttf"))):
    target = fonts / "deflated" / source.relative_to(fonts).with_suffix(".ttf.zz")
    data = source.read_bytes()
    if check:
        try:
            current = zlib.decompress(target.read_bytes())
        except (OSError, zlib.error):
            current = None
        if current != data:
            stale.append(str(target.relative_to(fonts)))
        continue
    packed = zlib.compress(data, 9)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(packed)
if stale:
    print("deflate-fonts: stale or missing streams: " + ", ".join(stale))
    sys.exit(1)
print("deflate-fonts: ok")
