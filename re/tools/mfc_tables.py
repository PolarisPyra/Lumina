"""Dump an MFC message map or name the classes behind vtables in Margrete.exe.

Usage (from re/):
  tools/.venv/bin/python -I tools/mfc_tables.py msgmap 0x140395400
  tools/.venv/bin/python -I tools/mfc_tables.py rtti 0x1403947d0 0x140394710

`msgmap` takes the address of the first AFX_MSGMAP_ENTRY (message, code, first id, last id,
signature, handler; 32 bytes) and prints entries up to the terminating empty one.
`rtti` prints the class name MSVC stored for each vtable address.
"""

import struct
import sys

import pefile

EXE = "wine/game/Margrete.exe"


def main() -> None:
    pe = pefile.PE(EXE, fast_load=True)
    base = pe.OPTIONAL_HEADER.ImageBase

    def read(va: int, size: int) -> bytes:
        return pe.get_data(va - base, size)

    mode, addresses = sys.argv[1], [int(a, 16) for a in sys.argv[2:]]
    if mode == "msgmap":
        va = addresses[0]
        while True:
            message, code, first, last, sig, handler = struct.unpack("<IIIIQQ", read(va, 32))
            if handler == 0:
                break
            print(f"msg={message:#06x} code={code:#x} id={first}..{last} sig={sig} handler={handler:#x}")
            va += 32
    elif mode == "rtti":
        for vtable in addresses:
            (locator,) = struct.unpack("<Q", read(vtable - 8, 8))
            (descriptor,) = struct.unpack("<I", read(locator + 12, 4))
            name = read(base + descriptor + 16, 96).split(b"\0")[0].decode()
            print(f"{vtable:#x} {name}")
    else:
        sys.exit(__doc__)


main()
