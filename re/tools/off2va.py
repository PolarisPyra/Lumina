"""Map raw file offsets in a PE to virtual addresses. Usage: off2va.py <pe> <off>..."""
import sys
import pefile
pe = pefile.PE(sys.argv[1], fast_load=True)
for o in map(int, sys.argv[2:]):
    print(o, hex(pe.get_rva_from_offset(o) + pe.OPTIONAL_HEADER.ImageBase))
