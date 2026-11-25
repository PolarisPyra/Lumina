"""Map MSVC x64 RTTI between class names and vftables in Margrete.exe.

Usage (from re/):
  tools/.venv/bin/python -I tools/rtti.py wine/game/Margrete.exe vftables CLASS...
  tools/.venv/bin/python -I tools/rtti.py wine/game/Margrete.exe name VFTABLE...

`vftables` prints each vftable of a class (for example
`MargreteViewMouseActionReferenceImageMove`) with its first 18 slots. Classes with several
bases have one vftable per base. `name` prints the class name of a vftable address. Ghidra
leaves many mouse action classes without a name; this finds their methods.

The layout is the x64 one: the type descriptor holds the decorated name `.?AV<name>@@` at
offset 0x10, a complete object locator starts with signature 1 and holds the type descriptor's
RVA at offset 0xc, and the vftable is preceded by a pointer to its locator.
"""
import re
import struct
import sys

import pefile

TYPE_NAME_OFFSET = 0x10
COL_TYPE_OFFSET = 0xC
COL_SIGNATURE_X64 = 1
SLOTS = 18


def vftables(data, base, name):
    type_desc = data.find(b".?AV" + name.encode() + b"@@") - TYPE_NAME_OFFSET
    for match in re.finditer(re.escape(struct.pack("<I", type_desc)), data):
        col = match.start() - COL_TYPE_OFFSET
        if struct.unpack_from("<I", data, col)[0] != COL_SIGNATURE_X64:
            continue
        col_va = struct.pack("<Q", base + col)
        at = data.find(col_va)
        while at != -1:
            table = at + 8
            slots = [hex(struct.unpack_from("<Q", data, table + 8 * k)[0]) for k in range(SLOTS)]
            print(name, "vftable", hex(base + table), " ".join(slots))
            at = data.find(col_va, at + 1)


def class_name(data, base, address):
    table = int(address, 16) - base
    col = struct.unpack_from("<Q", data, table - 8)[0] - base
    type_desc = struct.unpack_from("<I", data, col + COL_TYPE_OFFSET)[0]
    start = type_desc + TYPE_NAME_OFFSET
    print(address, data[start : data.index(b"\0", start)].decode())


def main():
    exe, mode, *args = sys.argv[1:]
    pe = pefile.PE(exe)
    data = pe.get_memory_mapped_image()
    base = pe.OPTIONAL_HEADER.ImageBase
    for arg in args:
        (vftables if mode == "vftables" else class_name)(data, base, arg)


main()
