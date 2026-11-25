"""Move, click or press keys on an X display with XTest, for driving the original under Xvfb.

Usage: xclick.py DISPLAY move X Y | click X Y | rclick X Y | press X Y | release | key KEYSYM...
       | keydown KEYSYM | keyup KEYSYM | wheel up|down | windows | cursor [PNG]

`rclick` clicks the right button.
`press` moves there and holds the left button down; `release` lets it go. `keydown` holds a key
down and `keyup` lets it go. `wheel` turns the wheel a notch away from the user (`up`, X button
4) or toward (`down`, button 5).
| click X Y | press X Y | release | key KEYSYM... | windows

`press` moves there and holds the left button down; `release` lets it go.

A KEYSYM may be a chord such as Control_L+z: its keys are pressed in order and released in
reverse.

`cursor` prints the name of the cursor shown now (XFixes GetCursorImageAndName), or `-` for a
cursor without a name, and a hash of its image; given PNG, it also writes the image there.

`windows` prints the id, left, top, width and height of each mapped top-level window that can be drawn, from the
bottom of the stacking order to the top.
"""
import sys, time
from Xlib import X, XK, display
from Xlib.ext import xtest
from Xlib.protocol import rq


class GetCursorImageAndName(rq.ReplyRequest):
    """XFixes request 25, which python-xlib lacks; the image and name after the fields are read raw."""

    _request = rq.Struct(rq.Card8("opcode"), rq.Opcode(25), rq.RequestLength())
    _reply = rq.Struct(
        rq.ReplyCode(), rq.Pad(1), rq.Card16("sequence_number"), rq.ReplyLength(),
        rq.Int16("x"), rq.Int16("y"), rq.Card16("width"), rq.Card16("height"),
        rq.Card16("xhot"), rq.Card16("yhot"), rq.Card32("cursor_serial"), rq.Card32("cursor_atom"),
        rq.Card16("nbytes"), rq.Pad(2),
    )

d = display.Display(sys.argv[1])
cmd, args = sys.argv[2], sys.argv[3:]
if cmd in ("move", "click", "rclick", "press"):
    xtest.fake_input(d, X.MotionNotify, x=int(args[0]), y=int(args[1]))
    d.sync()
    if cmd in ("click", "rclick"):
        button = 3 if cmd == "rclick" else 1
        time.sleep(0.1)
        xtest.fake_input(d, X.ButtonPress, button)
        d.sync()
        time.sleep(0.05)
        xtest.fake_input(d, X.ButtonRelease, button)
    elif cmd == "press":
        time.sleep(0.1)
        xtest.fake_input(d, X.ButtonPress, 1)
elif cmd == "release":
    xtest.fake_input(d, X.ButtonRelease, 1)
elif cmd == "windows":
    for window in d.screen().root.query_tree().children:
        attributes = window.get_attributes()
        if attributes.map_state == X.IsViewable and attributes.win_class == X.InputOutput:
            g = window.get_geometry()
            print(hex(window.id), g.x, g.y, g.width, g.height)
elif cmd == "cursor":
    import hashlib
    d.xfixes_query_version()
    named = GetCursorImageAndName(display=d.display, opcode=d.display.get_extension_major("XFIXES"))
    image = d.xfixes_get_cursor_image(d.screen().root)
    pixels = b"".join(p.to_bytes(4, "little") for p in image.cursor_image)
    print(d.get_atom_name(named.cursor_atom) if named.cursor_atom else "-", hashlib.sha256(pixels).hexdigest()[:12])
    if args:
        from PIL import Image

        # XFixes gives premultiplied ARGB; the PNG wants it straight.
        out = Image.frombytes("RGBa", (image.width, image.height), pixels, "raw", "BGRa").convert("RGBA")
        out.save(args[0])
elif cmd in ("keydown", "keyup"):
    code = d.keysym_to_keycode(XK.string_to_keysym(args[0]))
    xtest.fake_input(d, X.KeyPress if cmd == "keydown" else X.KeyRelease, code)
elif cmd == "wheel":
    button = 4 if args[0] == "up" else 5
    xtest.fake_input(d, X.ButtonPress, button)
    d.sync()
    xtest.fake_input(d, X.ButtonRelease, button)
elif cmd == "key":
    for chord in args:
        codes = [d.keysym_to_keycode(XK.string_to_keysym(name)) for name in chord.split("+")]
        for code in codes:
            xtest.fake_input(d, X.KeyPress, code)
            d.sync()
        time.sleep(0.05)
        for code in reversed(codes):
            xtest.fake_input(d, X.KeyRelease, code)
            d.sync()
d.sync()
