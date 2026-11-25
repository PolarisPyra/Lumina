"""Wrap a raw RT_BITMAP resource (DIB) with a BITMAPFILEHEADER. Usage: dib_to_bmp.py in.bin out.bmp"""
import struct
import sys

d = open(sys.argv[1], "rb").read()
hs = struct.unpack_from("<I", d, 0)[0]
bpp = struct.unpack_from("<H", d, 14)[0]
clr = struct.unpack_from("<I", d, 32)[0]
pal = (clr or (1 << bpp if bpp <= 8 else 0)) * 4
off = 14 + hs + pal
open(sys.argv[2], "wb").write(b"BM" + struct.pack("<IHHI", 14 + len(d), 0, 0, off) + d)
