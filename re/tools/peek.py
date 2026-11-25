"""Print UTF-16 strings at VAs and find direct call sites of functions in Margrete.exe.

Usage: peek.py EXE str VA... | peek.py EXE calls VA... | peek.py EXE f64|f32|u64 VA...

f64, f32 and u64 print the little-endian double, float or 64-bit value (in hex) at each VA.
"""
import sys, struct, pefile

pe = pefile.PE(sys.argv[1], fast_load=True)
base = pe.OPTIONAL_HEADER.ImageBase
data = pe.get_memory_mapped_image()
mode, vas = sys.argv[2], [int(v, 16) for v in sys.argv[3:]]
if mode in ("f64", "f32", "u64"):
    fmt = {"f64": "<d", "f32": "<f", "u64": "<Q"}[mode]
    for va in vas:
        value = struct.unpack_from(fmt, data, va - base)[0]
        print(hex(va), hex(value) if mode == "u64" else value)
elif mode == "str":
    for va in vas:
        off = va - base
        end = off
        while data[end:end + 2] != b"\0\0":
            end += 2
        print(hex(va), repr(data[off:end].decode("utf-16le")))
else:
    text = next(s for s in pe.sections if s.Name.rstrip(b"\0") == b".text")
    start = text.VirtualAddress
    blob = data[start:start + text.Misc_VirtualSize]
    for target in vas:
        for i in range(len(blob) - 5):
            if blob[i] == 0xE8:
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                if base + start + i + 5 + rel == target:
                    print(hex(target), "called from", hex(base + start + i))
