"""Converts Margrete's own cursor resources to PNG files for the port.

Usage: re/tools/.venv/bin/python -I re/tools/cursor_png.py RAW_DIR OUT_DIR

RAW_DIR holds the resources dump_resources.py wrote (re/out/exe/raw). For each cursor group
the view uses (0x214 Eraser, 0x215 Select, 0x216 Attribute Editing Mode, 0x23c SelectNote2)
this writes OUT_DIR/cursor-<group>.png from the group's first image, with the AND mask
applied as transparency, and prints the hotspot. The port embeds the PNGs from
crates/margrete-app/assets/cursors.
"""

import struct
import sys
from pathlib import Path

from PIL import Image

GROUPS = (0x214, 0x215, 0x216, 0x23C)


def decode(raw: bytes) -> tuple[Image.Image, tuple[int, int]]:
    """Decodes an RT_CURSOR resource: hotspot, then a DIB of XOR image over AND mask."""
    hot_x, hot_y = struct.unpack_from("<HH", raw)
    dib = raw[4:]
    header, width, double_height, _, bpp = struct.unpack_from("<IiiHH", dib)
    height = double_height // 2
    colors = struct.unpack_from("<I", dib, 32)[0] or (1 << bpp if bpp <= 8 else 0)
    pixels = header + 4 * colors
    stride = (width * bpp + 31) // 32 * 4
    mask_stride = (width + 31) // 32 * 4
    mask = pixels + stride * height
    if bpp not in (24, 32):
        raise SystemExit(f"unsupported cursor depth {bpp}")
    has_alpha = bpp == 32 and any(dib[pixels + i * 4 + 3] for i in range(width * height))
    image = Image.new("RGBA", (width, height))
    for row in range(height):
        source = pixels + (height - 1 - row) * stride
        mask_row = mask + (height - 1 - row) * mask_stride
        for col in range(width):
            b, g, r = dib[source + col * bpp // 8 : source + col * bpp // 8 + 3]
            alpha = dib[source + col * 4 + 3] if bpp == 32 else 255
            transparent = dib[mask_row + col // 8] >> (7 - col % 8) & 1
            if not has_alpha:
                alpha = 0 if transparent else 255
            image.putpixel((col, row), (r, g, b, alpha))
    return image, (hot_x, hot_y)


def main() -> None:
    raw_dir, out_dir = Path(sys.argv[1]), Path(sys.argv[2])
    out_dir.mkdir(parents=True, exist_ok=True)
    for group in GROUPS:
        data = (raw_dir / f"RT_GROUP_CURSOR_{group}_1041.bin").read_bytes()
        rid = struct.unpack_from("<H", data, 6 + 12)[0]
        image, hotspot = decode((raw_dir / f"RT_CURSOR_{rid}_1041.bin").read_bytes())
        image.save(out_dir / f"cursor-{group:x}.png")
        print(f"cursor-{group:x}.png hotspot {hotspot}")


if __name__ == "__main__":
    main()
