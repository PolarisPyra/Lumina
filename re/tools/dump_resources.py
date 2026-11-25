"""Dump Win32 resources (menus, dialogs, string tables, accelerators, misc) from a PE file.

Usage: uv run --python .venv python -I dump_resources.py <pe-file> <out-dir>
Regenerates margrete-rs/re/out/<name>/*.txt.
"""
import os
import struct
import sys

import pefile

RT = {v: k for k, v in pefile.RESOURCE_TYPE.items()}


def u16str(data, off):
    end = off
    while data[end:end + 2] != b"\0\0":
        end += 2
    return data[off:end].decode("utf-16-le", "replace"), end + 2


def sz_or_ord(data, off):
    (w,) = struct.unpack_from("<H", data, off)
    if w == 0:
        return "", off + 2
    if w == 0xFFFF:
        return f"#{struct.unpack_from('<H', data, off + 2)[0]}", off + 4
    return u16str(data, off)


def align4(off):
    return (off + 3) & ~3


def parse_menu(data):
    out = []
    ver, hdr = struct.unpack_from("<HH", data, 0)
    if ver == 1:  # MENUEX
        off = 4 + hdr

        def walk(off, depth):
            while True:
                typ, state, mid, flags = struct.unpack_from("<IIIH", data, off)
                off += 14
                text, off = u16str(data, off)
                off = align4(off)
                kind = "SEP" if typ & 0x800 else ""
                out.append(f"{'  ' * depth}{text or '----'}  id={mid} {kind}")
                if flags & 1:
                    off += 4  # helpid
                    off = walk(off, depth + 1)
                if flags & 0x80:
                    return off

        walk(off, 0)
    else:
        off = 4

        def walk(off, depth):
            while True:
                (flags,) = struct.unpack_from("<H", data, off)
                off += 2
                mid = None
                if not flags & 0x10:
                    (mid,) = struct.unpack_from("<H", data, off)
                    off += 2
                text, off = u16str(data, off)
                out.append(f"{'  ' * depth}{text or '----'}" + (f"  id={mid}" if mid is not None else ""))
                if flags & 0x10:
                    off = walk(off, depth + 1)
                if flags & 0x80:
                    return off

        walk(off, 0)
    return "\n".join(out)


CTRL_CLASS = {0x80: "BUTTON", 0x81: "EDIT", 0x82: "STATIC", 0x83: "LISTBOX", 0x84: "SCROLLBAR", 0x85: "COMBOBOX"}


def parse_dialog(data):
    out = []
    sig, ver = struct.unpack_from("<HH", data, 0)
    ex = sig == 1 and ver == 0xFFFF
    if ex:
        _help, _exs, style, n, x, y, cx, cy = struct.unpack_from("<IIIHhhhh", data, 4)
        off = 26
    else:
        style, _exs, n, x, y, cx, cy = struct.unpack_from("<IIHhhhh", data, 0)
        off = 18
    menu, off = sz_or_ord(data, off)
    cls, off = sz_or_ord(data, off)
    title, off = u16str(data, off)
    if style & 0x40:  # DS_SETFONT
        off += 2
        if ex:
            off += 4
        font, off = u16str(data, off)
    else:
        font = ""
    out.append(f"DIALOG '{title}' {cx}x{cy} font='{font}' style={style:#x}")
    for _ in range(n):
        off = align4(off)
        if ex:
            _h, _es, cstyle, x, y, w, h, cid = struct.unpack_from("<IIIhhhhI", data, off)
            off += 24
        else:
            cstyle, _es, x, y, w, h, cid = struct.unpack_from("<IIhhhhH", data, off)
            off += 18
        (w0,) = struct.unpack_from("<H", data, off)
        if w0 == 0xFFFF:
            cclass = CTRL_CLASS.get(struct.unpack_from("<H", data, off + 2)[0], "?")
            off += 4
        else:
            cclass, off = u16str(data, off)
        text, off = sz_or_ord(data, off)
        (extra,) = struct.unpack_from("<H", data, off)
        off += 2 + extra
        if cid == 0xFFFF or cid == 0xFFFFFFFF:
            cid = -1
        out.append(f"  {cclass:<20} id={cid:<6} [{x},{y},{w},{h}] style={cstyle:#010x} '{text}'")
    return "\n".join(out)


def parse_strings(block_id, data):
    out = []
    off = 0
    for i in range(16):
        (ln,) = struct.unpack_from("<H", data, off)
        off += 2
        if ln:
            s = data[off:off + ln * 2].decode("utf-16-le", "replace")
            out.append(f"{(block_id - 1) * 16 + i}\t{s!r}")
        off += ln * 2
    return out


def parse_accel(data):
    out = []
    for off in range(0, len(data), 8):
        flags, key, cmd, _ = struct.unpack_from("<HHHH", data, off)
        mods = [m for b, m in ((0x08, "Ctrl"), (0x04, "Shift"), (0x10, "Alt")) if flags & b]
        k = f"VK_{key:#04x}" if flags & 1 else repr(chr(key))
        out.append(f"{'+'.join(mods + [k])}\t-> {cmd}")
    return "\n".join(out)


def name_of(entry):
    return str(entry.name) if entry.name else f"{entry.id}"


def main(path, outdir):
    os.makedirs(outdir, exist_ok=True)
    pe = pefile.PE(path)
    files = {}
    strings = []
    for t in pe.DIRECTORY_ENTRY_RESOURCE.entries:
        tname = RT.get(t.id, name_of(t)) if t.id is not None else name_of(t)
        for r in t.directory.entries:
            for lang in r.directory.entries:
                d = lang.data.struct
                data = pe.get_data(d.OffsetToData, d.Size)
                rid = name_of(r)
                tag = f"{rid} lang={lang.id}"
                try:
                    if tname == "RT_MENU":
                        files.setdefault("menus", []).append(f"=== MENU {tag}\n{parse_menu(data)}")
                    elif tname == "RT_DIALOG":
                        files.setdefault("dialogs", []).append(f"=== {tag}\n{parse_dialog(data)}")
                    elif tname == "RT_STRING":
                        strings += [f"[lang={lang.id}] " + s for s in parse_strings(r.id, data)]
                    elif tname == "RT_ACCELERATOR":
                        files.setdefault("accelerators", []).append(f"=== ACCEL {tag}\n{parse_accel(data)}")
                    else:
                        files.setdefault("index", []).append(f"{tname} {tag} size={len(data)}")
                        raw = os.path.join(outdir, "raw")
                        os.makedirs(raw, exist_ok=True)
                        with open(os.path.join(raw, f"{tname}_{rid}_{lang.id}.bin"), "wb") as f:
                            f.write(data)
                except Exception as e:  # keep dumping other resources
                    files.setdefault("errors", []).append(f"{tname} {tag}: {e}")
    files["strings"] = strings
    for k, v in files.items():
        with open(os.path.join(outdir, f"{k}.txt"), "w") as f:
            f.write("\n".join(v) + "\n")
    print({k: len(v) for k, v in files.items()})


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
