"""List MFC WM_COMMAND handlers (AFX_MSGMAP_ENTRY, 32 bytes on x64) in Margrete.exe.

Usage: msgmap.py EXE MENUS_TXT > out/command_handlers.tsv
Scans .rdata for message-map records whose handler points into .text and prints, for each
command (notification code 0), the id range, handler VA, entry VA and the en_US menu label.
"""
import re, struct, sys
import pefile

WM_COMMAND = 0x111
pe = pefile.PE(sys.argv[1], fast_load=True)
labels = {}
for line in open(sys.argv[2], encoding="utf-8"):
    m = re.match(r"\s*(.*?)  id=(\d+)$", line.rstrip("\n"))
    if m and m.group(2) != "0":
        labels.setdefault(int(m.group(2)), m.group(1))
base = pe.OPTIONAL_HEADER.ImageBase
img = pe.get_memory_mapped_image()
sec = {s.Name.rstrip(b"\0").decode(): s for s in pe.sections}
lo = base + sec[".text"].VirtualAddress
hi = lo + sec[".text"].Misc_VirtualSize
rd = sec[".rdata"]
rows = []
for off in range(rd.VirtualAddress, rd.VirtualAddress + rd.Misc_VirtualSize - 32, 8):
    msg, code, id0, id1, sig, pfn = struct.unpack_from("<IIIIQQ", img, off)
    if msg == WM_COMMAND and code == 0 and lo <= pfn < hi and 0 < id0 <= id1 < 0x10000 and sig < 0x100:
        rows.append((id0, id1, pfn, base + off))
print("first_id\tlast_id\thandler\tentry\tlabel")
for id0, id1, pfn, entry in sorted(rows):
    print(f"{id0}\t{id1}\t{pfn:#x}\t{entry:#x}\t{labels.get(id0, '')}")
