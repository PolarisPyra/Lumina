"""Convert the 32-bit toolbar bitmaps to PNG, keeping the alpha channel Pillow drops.

Usage (from re/): tools/.venv/bin/python -I tools/toolbar_png.py
Writes ../crates/margrete-app/assets/toolbar_{tools,standard,notes,edit,play}.png.
"""
import struct
from PIL import Image

for rid, name in ((127, "toolbar_tools"), (128, "toolbar_standard"), (312, "toolbar_notes"), (326, "toolbar_edit"), (539, "toolbar_play")):
    data = open(f"out/img/bitmap_{rid}.bmp", "rb").read()
    offset = struct.unpack_from("<I", data, 10)[0]
    width, height = struct.unpack_from("<ii", data, 18)
    im = Image.frombytes("RGBA", (width, abs(height)), data[offset:], "raw", "BGRA")
    if height > 0:
        im = im.transpose(Image.FLIP_TOP_BOTTOM)
    print(name, im.size, "alpha", im.getextrema()[3])
    im.save(f"../crates/margrete-app/assets/{name}.png")
