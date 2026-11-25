# Reverse-engineering workspace

Evidence for `docs/formats.md`, `docs/feature-inventory.md` and `docs/parity-checklist.md`.
Everything under `out/` is derived from the original Margrete 1.9.3 files in `wine/game/`
(`wine/game/Margrete.exe`, `wine/game/i18n/en_US.dll`) and can be regenerated with the commands below.
The originals are never modified. `original-sha256.txt` records their hashes. Check them with
`cd wine/game && sha256sum -c ../../original-sha256.txt`.

## Layout

| Path | Contents |
|---|---|
| `original-sha256.txt` | hashes of every file in the original distribution |
| `research/` | notes from public sources (manual, UGC spec, plugin SDK, PenguinTools); `raw/` holds the fetched pages |
| `tools/` | extraction scripts; `.venv` is a `uv` environment with `pefile` |
| `ghidra/` | headless Ghidra project (ignored by git, rebuilt by step 3) |
| `out/exe`, `out/en_US` | menus, dialogs, string tables and accelerators from the exe and the English resource DLL |
| `out/img` | toolbar and palette bitmaps |
| `out/exe_strings_*.txt` | `strings` output (ASCII and UTF-16) |
| `out/decomp_*.c` | Ghidra C pseudo-code of the functions cited in `docs/formats.md` |
| `wine/` | sandbox that runs the original under Wine, and the screenshot driver for the port (see "Comparing with the original") |

## Regenerating

All commands run from this directory (`re/`).

1. **Python environment** (once):

   ```sh
   uv venv tools/.venv && uv pip install --python tools/.venv pefile
   ```

2. **Resources and strings**:

   ```sh
   O=../..
   tools/.venv/bin/python -I tools/dump_resources.py $O/Margrete.exe out/exe
   tools/.venv/bin/python -I tools/dump_resources.py $O/i18n/en_US.dll out/en_US
   strings -n 4 $O/Margrete.exe > out/exe_strings_ascii.txt
   strings -n 4 -el $O/Margrete.exe > out/exe_strings_utf16.txt
   ```

   Bitmaps: `tools/.venv/bin/python -I tools/dib_to_bmp.py out/exe/raw/<type>_<id>_<lang>.bin out/img/bitmap_<id>.bmp`.
   The `*_x.png` files are nearest-neighbour enlargements made only for viewing, for example
   `magick out/img/bitmap_127.bmp -filter point -resize 400% out/img/bitmap_127_x.png`.

3. **Ghidra project** (once, takes several minutes):

   ```sh
   /opt/ghidra/support/analyzeHeadless ghidra Margrete -import wine/game/Margrete.exe -overwrite
   ```

4. **Decompiles**. Run with `-process Margrete.exe -noanalysis` against the project from step 3:

   ```sh
   H="ghidra-analyzeHeadless ghidra Margrete -process Margrete.exe -noanalysis -scriptPath tools"
   $H -postScript DecompileByAddr.java out/decomp_mgxc_binary.c 14005a2c0 14005ba50 140060b10
   $H -postScript DecompileByAddr.java out/decomp_mgxc_meta.c 14005a4e0
   $H -postScript DecompileByAddr.java out/decomp_mgxc_dat2.c 140062390 14005c150
   $H -postScript DecompileByAddr.java out/decomp_mgxc_sections.c 14005d670 14005ec10 14005f1d0
   $H -postScript DecompileByString.java out/decomp_mgxc.c BEGIN HEADER "@VER	9" \
      '^([0-9'"'"']+)([:>])([\S]*)$' HISPEED MRUFiles
   $H -postScript DecompileByString.java out/decomp_mgcf_writer.c "VERSION	3" "BEGIN	NOTES" "SPDMOD	"
   $H -postScript DecompileByAddr.java out/decomp_mgcf_writer_notes.c 140056750 1400589c0 140056cf0 140056f10 1400f20cc
   $H -postScript DecompileByAddr.java out/decomp_mgcf_writer_callers.c 1400cf498 140056b22
   ```

   `DecompileByString` finds functions through references to a string. When Ghidra has no
   reference to a string (`MGCF0`, `FMTVER`, `SPDMOD`), find the code through an immediate
   operand instead. Search the exe for the 4-byte constant, for example
   `grep -obUaP 'MGXC' wine/game/Margrete.exe`, then map the file offset to an address with
   `tools/.venv/bin/python -I tools/off2va.py wine/game/Margrete.exe <offset>` and pass that
   address to `DecompileByAddr`.

## Rules

- Nothing here runs the original program. Running it under Wine for validation follows the
  sandbox rules: a project-owned Wine prefix and game copy, `sha256sum` checks of the
  originals before and after each run, and `AeDebug Auto=0`.
- Decompiled code stays in `out/` as evidence. It is not copied into the Rust sources.

### `tools/peek.py`

Reads the exe without Ghidra. `str` prints the UTF-16 string at each address; the writer's code
tables in `docs/formats.md` §2.6 come from it. `calls` lists the direct `call rel32` sites of each
function, which is how the clipboard caller `FUN_1400ced10` was found. `f64`, `f32` and `u64` print
the double, float or 64-bit value at each address (dialog 585 below):

```sh
tools/.venv/bin/python -I tools/peek.py wine/game/Margrete.exe str 1403512d8 1403513f0
tools/.venv/bin/python -I tools/peek.py wine/game/Margrete.exe calls 140056390
```

`setprecision(5)` was identified by disassembling the manipulator `1400f20e0`, which stores its argument at `ios_base+0x20`:
`objdump -d --start-address=0x1400f20e0 --stop-address=0x1400f20e8 wine/game/Margrete.exe`.

The tab-separated arguments in the `DecompileByString` command above contain a literal TAB.

### Edit commands

`tools/msgmap.py` lists the MFC `WM_COMMAND` handlers with their en_US menu labels; the edit
command dispatcher `FUN_1400e0ac0` was found in its output. `tools/clean.sh FILE FROM TO` prints
a line range of a decompile without the `shared_ptr` reference-count and declaration noise;
`tools/clean2.sh` takes the same arguments and also drops the null checks and bookkeeping around
them, for reading long handlers.
`docs/editing.md` cites the functions in these files:

```sh
tools/.venv/bin/python -I tools/msgmap.py wine/game/Margrete.exe out/en_US/menus.txt > out/command_handlers.tsv
$H -postScript DecompileByAddr.java out/decomp_edit_handlers.c 1400e0ac0 1400df6c0 1400df1c0 1400df2c0 1400df380 1400e0940 1400df7c0
$H -postScript DecompileByAddr.java out/decomp_edit_workers.c 1400ca3c0 140010320 1400ca880 1400cb2b0 1400cbaf0 1400ce940 \
   1400cc4f0 1400cd680 1400cce30 1400cdf50 1400c5f30 1400cf7a0 1400c7be0 14000e560 1400df670 1400f0560 1400f0600 1400cfeb0 140048f50
$H -postScript DecompileByAddr.java out/decomp_edit_workers2.c 1400f01f0 1400f00e0 1400eff70 1400ad070 14004d050 14003cb70 \
   14004e850 1400c7520 1400adcc0 140047610 1400f0770 1400c7260 14004cee0 14004ce60 140047f70 1400477a0 1400f02d0 1400cea00 \
   1400caec0 1400c8b40 1400c8780 1400c7d40 1400c73c0 1400c30f0 1400ad3a0 140047d60 14004a460 140048200 140048150 140048040 \
   140047ed0 14000fe20 1400ad270
$H -postScript DecompileByAddr.java out/decomp_clip_helpers.c 140047950
$H -postScript DecompileByAddr.java out/decomp_event_set.c 1400c8ef0 1400c9480
```

The undo limit was read from the allocation site with
`objdump -d --start-address=0x1400d3800 --stop-address=0x1400d3850 wine/game/Margrete.exe`
(`mov QWORD PTR [rax+0x8],0x7ff`).

### `.ugc` export

`docs/formats.md` §3 cites these files. The export command handlers were found through
`out/command_handlers.tsv`, and the colour-code switch through the writer's call to `FUN_14004b000`.
The notes writer was also disassembled, because the decompiler output of its jump tables is hard
to follow:

```sh
$H -postScript DecompileByAddr.java out/decomp_ugc_export_callers.c 14004396d 1400d0fbd
$H -postScript DecompileByAddr.java out/decomp_ugc_writer.c 14007a23e
$H -postScript DecompileByAddr.java out/decomp_ugc_writer_notes.c 14007b6c0 14007ce40 14007d130
$H -postScript DecompileByAddr.java out/decomp_variation.c 14004b000
objdump -d -M intel --start-address=0x14007b6c0 --stop-address=0x14007ce40 wine/game/Margrete.exe > out/ugc_writer_notes.asm
```

The slide outline cache `FUN_140048f50` is in `out/decomp_edit_workers.c` (see *Edit commands*).

### `.ugc` import and load fix-ups

`docs/formats.md` §1.5.2, §2.5 and §3.4–3.6 and the module docs under
`crates/margrete-format/src/ugc/read/` and `crates/margrete-format/src/fixup.rs` cite these
files. The importer `FUN_14007d5e0` was reached from the File > Import Other Format File handler
`FUN_1400d1150`. Its callees were listed with
`tools/.venv/bin/python -I tools/peek.py wine/game/Margrete.exe calls 0x14007d5e0`. The version 4+
line parsers `FUN_140087180` and `FUN_1400896f0` are already in `out/decomp_mgxc.c`.

```sh
$H -postScript DecompileByAddr.java out/decomp_ugc_import_top.c 14007d5e0 140069cf0
$H -postScript DecompileByAddr.java out/decomp_ugc_reader.c 14007dba0
$H -postScript DecompileByAddr.java out/decomp_ugc_import_old.c 140080230 140081740 140084280
$H -postScript DecompileByAddr.java out/decomp_ugc_import_post.c 14006cd40 14008bc30 14008bdc0 14008cf90 14006f0f0 \
   14008c0b0 14008c7b0 14008cb40 14004aa40 140048ee0 1400489b0 14008d090 140056be0 140060010 14008cd20
$H -postScript DecompileByAddr.java out/decomp_ugc_import_sort.c 14006ee50 140075a60 14006ec10 1400d1150 1400301b0
$H -postScript DecompileByAddr.java out/decomp_import_sort_helpers.c 140075c70 140076280 14004e610 14004f460 14006f390 \
   14006ee50 14006f0f0
$H -postScript DecompileByAddr.java out/decomp_ugc_digits.c 14006e9d0 14006e850
$H -postScript DecompileByAddr.java out/decomp_split_helpers.c 140008910 140059dd0
$H -postScript DecompileByAddr.java out/decomp_ugc_import_open.c 14007d4d0 140002ef0 1400037b0 140063ba0 140064720
$H -postScript DecompileByAddr.java out/decomp_crush_helpers.c 140064590 140063aa0
$H -postScript DecompileByAddr.java out/decomp_load_fixups.c 14004da40 14004a8b0 14004a930 1400cfeb0 14008cde0
objdump -d -M intel --start-address=0x140063ba0 --stop-address=0x140064590 wine/game/Margrete.exe > out/crush_fix.asm
```

Some parts of the AIR-CRUSH upgrade `FUN_140063ba0` come from `out/crush_fix.asm`, because the
decompiler drops the `float` conversions there: the interpolation order, and the
`floorf`/`ceilf`/`FUN_1402ad884` calls at `0x1402cf2e0`, `0x1402ced50` and `0x1402ad884`.
`FUN_1402ad884` is `roundf`. It calls `_FDint` (`0x1402be950`) to cut the value to a multiple
of 0.5 and then to an integer, and adds ±1.0 if a half was left over. Its constants were read
with:

```sh
objdump -d -M intel --start-address=0x1402ad884 --stop-address=0x1402ad8ec wine/game/Margrete.exe
objdump -s --start-address=0x14039880c --stop-address=0x140398810 wine/game/Margrete.exe   # -1.0f
objdump -s --start-address=0x140398620 --stop-address=0x140398624 wine/game/Margrete.exe   # 1.0f
```

### `.sus` import

`docs/formats.md` §4 and the module docs under `crates/margrete-format/src/sus/` cite these
files. The importer `FUN_14006de30` is called by the same File > Import handler `FUN_1400d1150`
as the `.ugc` importer; the other functions are its callees.

```sh
$H -postScript DecompileByAddr.java out/decomp_sus_import.c 14006de30 14006a330 14006bfb0 14006cee0 14006d3e0 14006d650 \
   14006da70 14006dca0
$H -postScript DecompileByAddr.java out/decomp_sus_helpers.c 140069be0 14007d4d0 14006ea40 14006e0a0 140075190
```

### Chart view

`docs/rendering.md` and the modules of `crates/margrete-app/src/` cite these files.
`FUN_14000d380` paints a frame of the chart view; the other functions are the layers it calls,
the brush setup, and the mouse wheel handler.

```sh
$H -postScript DecompileByString.java out/decomp_view_draw.c "data/note_icons.png" "%03d" "Meiryo"
$H -postScript DecompileByAddr.java out/decomp_view_paint.c 1400dd7b0 1400dd860 1400dd940
$H -postScript DecompileByAddr.java out/decomp_view_render.c 14000d380 140019af0
$H -postScript DecompileByAddr.java out/decomp_view_layers.c 14001b080 140010d80 140011130 1400120e0 140012730 \
   1400137e0 140015ab0 140015d10 140016760 140015130 140014f90 1400135e0 140016e10 140016f50 1400170f0 140017ca0 \
   1400174d0 1400176e0 140017930 1400182a0
$H -postScript DecompileByAddr.java out/decomp_view_note.c 1400189a0
$H -postScript DecompileByAddr.java out/decomp_view_input.c 1400e3060
$H -postScript DecompileByAddr.java out/decomp_view_air_nodes.c 1400191e0 140019440 140019920
$H -postScript DecompileByAddr.java out/decomp_view_luminance.c 1400024c0
$H -postScript DecompileByAddr.java out/decomp_view_item_rect.c 14000f570
# Mouse input of the view, the mouse actions of the Select tool and what they call
$H -postScript DecompileByAddr.java out/decomp_view_mouse.c 1400e3f40 1400e3f50 1400e39b0 1400e3ef0 1400e2fe0 1400025f0 1400e4070
$H -postScript DecompileByAddr.java out/decomp_view_mouse_down.c 1400e5f60 1400e2ed0 14000e240
$H -postScript DecompileByAddr.java out/decomp_view_hit.c 14000db10 140010460
$H -postScript DecompileByAddr.java out/decomp_view_select.c 1400a53d0 1400a5420 1400a7730 1400a7760 1400a7880 1400a79d0 \
   1400a7ae0 1400af370
$H -postScript DecompileByAddr.java out/decomp_view_select2.c 14000e680 1400dc970 1400a7de0 1400a7e90 1400a7f50 1400a80b0
$H -postScript DecompileByAddr.java out/decomp_view_select3.c 1400108e0 14000f420 14000f520 1400176e0
# The hit tests behind 14000db10, the Ctrl+click toggle and the passes after a selection move
$H -postScript DecompileByAddr.java out/decomp_view_hit_kinds.c 14001f8b0 14001fc10 14001e2d0 14001d400 14001ef70 \
   14001e7c0 14001bcf0 14001c8c0 14001cfb0 14001ddd0 14001d7e0 14001c200 14001b550
$H -postScript DecompileByAddr.java out/decomp_view_toggle.c 1400dce00 1400dccf0
$H -postScript DecompileByAddr.java out/decomp_view_move_selection.c 1400a8e30 1400a9180 1400a8b70 1400a8e40 \
   1400a8e00 14004af90 14004d120
# The Pen tool: InsertNote and MoveNote handlers, the document commands they call, ResizeNote
$H -postScript DecompileByAddr.java out/decomp_view_pen.c 1400a5b60 1400a5da0 1400a5530 1400a5550 1400a5770 1400a5a50
$H -postScript DecompileByAddr.java out/decomp_doc_insert.c 1400c5250 1400c73c0 1400c48d0
$H -postScript DecompileByAddr.java out/decomp_view_resize.c 1400a6a30 1400a6b50 1400a6b70 1400a6df0 1402ad884
# Helpers of the move-note command 1400c48d0: children after a tick, subtree in range, shift subtree
$H -postScript DecompileByAddr.java out/decomp_doc_move.c 1400c4ff0 1400c4ef0 1400c5060
# Disable SLIDE-BEGIN Linking (32829): the handler 1400eaa90 only flips DAT_1404066da, so its
# readers were found with `objdump -d -M intel wine/game/Margrete.exe | grep "# 0x1404066da"` and
# decompiled by an address inside each (Pen move, Pen resize, a WM_MOUSEMOVE handler, wheel)
$H -postScript DecompileByAddr.java out/decomp_slide_link.c 1400a59e2 1400a6c89 1400b056f 1400e34ac
# InsertLongChild: a Pen click on the body of a long note adds a point
$H -postScript DecompileByAddr.java out/decomp_view_long_child.c 1400a6690 1400a66b0
# Eraser (EraseNotes2, EraseEvent, ReferenceImageErase) and the "applies" tests of NoteDblClk and MoveAirCrushInterval
$H -postScript DecompileByAddr.java out/decomp_view_erase.c 1400aa9f0 1400aaa00 1400ab080 1400ab7b0 1400ac090 1400a7490
$H -postScript DecompileByAddr.java out/decomp_view_erase_event.c 140043220 1400ab0b0 1400ab7d0
# NoteDblClk, MoveAirCrushInterval and ScrollVert handlers
$H -postScript DecompileByAddr.java out/decomp_view_misc_actions.c 1400ac1e0 1400ac1f0 1400a7580 1400a75a0 1400a7720 \
   1400aba60 1400aba80 1400abc00 1400abc90 1400abfa0 1400abfe0
# Side view: InsertLongChildSideView and MoveNoteSideView
$H -postScript DecompileByAddr.java out/decomp_view_side.c 1400a70d0 1400a70f0 1400a6e00 1400a6e20 1400a6f00 1400a6fb0
# Double click: the crush interval and long attribute setters
$H -postScript DecompileByAddr.java out/decomp_doc_dblclk.c 1400c7920 1400c7520
# In-view scroll bar: geometry, hit test, scroll range
$H -postScript DecompileByAddr.java out/decomp_view_scrollbar.c 14001b080 14001b320 14001f8b0 1400dd3a0
# The wheel handler is FUN_1400e3060 in out/decomp_view_input.c; its snap table is the 15
# little-endian i32 at 0x1403f2698 (read with pefile: pe.get_data(va - ImageBase, 60))
# WM_VSCROLL and the view timers; the chart check that fills the marks of the scroll bar
$H -postScript DecompileByAddr.java out/decomp_view_vscroll.c 1400dda10 1400ddf60
$H -postScript DecompileByAddr.java out/decomp_doc_marks.c 1400d074b 1400d0925 1400d16bc 1400d2fa6 1400c35d6
$H -postScript DecompileByAddr.java out/decomp_marker_tick.c 14004ab60
# The scroll bar painter passes its coordinates as floats, which the decompiler drops
objdump -d -M intel --start-address=0x1400182a0 --stop-address=0x140018b00 wine/game/Margrete.exe > out/view_scrollbar.asm
```

The handlers of a mouse action are the entries of its vtable (8 bytes each, read from the exe
at the vtable address): slot 8 asks whether the action applies, 9 whether it takes a double click, 11 is the click,
12 the release of a click, 13 the double click, 16 to 18 the start, move and end of the drag,
21 chooses the cursor. The button order of the toolbars is in
the `RT_TOOLBAR` resources (type 241: version, width, height, count, then one command
identifier per button, 0 for a separator); the note toolbar is resource 312. The first values
of the tool and note type are stored at `1400bcd25`, found by disassembling with
`objdump -d -M intel` and searching for writes to `0x1404066c8`.

The handlers of the view's window messages and the classes of its mouse actions come from
`tools/mfc_tables.py`. The message map is the one that holds the wheel handler
`FUN_1400e3060`; the vtable addresses are the ones the view constructor (near `1400db183`)
stores into the action objects:

```sh
tools/.venv/bin/python -I tools/mfc_tables.py msgmap 0x140395400
tools/.venv/bin/python -I tools/mfc_tables.py rtti 0x1403944a8 0x1403943f0 0x140394c28 0x140394338 0x140394ab8 \
   0x140394a00 0x140394948 0x140394890 0x140394b70 0x1403941c8 0x140394280 0x140394110 0x140394058 0x1403947d0 0x140394710
```

The decompiler drops some `float` arguments (stroke widths, constants read through `xmm`
registers). They were read from the disassembly, and the constant tables from `.rdata`:

```sh
# Grid layer, bookmarks, event labels (label and line coordinates)
objdump -d -M intel --start-address=0x140011130 --stop-address=0x1400137e0 wine/game/Margrete.exe
# Pointer mapping (the pointer's y and the lane clamp are float arguments)
objdump -d -M intel --start-address=0x1400104d0 --stop-address=0x140010700 wine/game/Margrete.exe
# AIR-CRUSH body layer
objdump -d -M intel --start-address=0x140016760 --stop-address=0x140016e10 wine/game/Margrete.exe
# AIR-CRUSH color table and the float constants around it
objdump -s --start-address=0x140348d20 --stop-address=0x140348d60 wine/game/Margrete.exe
objdump -s --start-address=0x140398600 --stop-address=0x140398820 wine/game/Margrete.exe
```

Files of `margrete-app` that are generated from the resources of step 2:

```sh
# crates/margrete-app/assets/toolbar_{standard,notes,edit,tools,play}.png, from bitmaps 128, 312, 326, 127 and 539
tools/.venv/bin/python -I tools/toolbar_png.py
# crates/margrete-app/src/menus.rs, from menus 128 and 509 of the English resource DLL and of
# Margrete.exe (Japanese)
tools/.venv/bin/python -I tools/menu_table.py
# crates/margrete-app/src/i18n/resources.rs, the string tables and dialog texts of both
# (out/en_US and out/exe)
tools/.venv/bin/python -I tools/text_table.py
# The scripts write unformatted Rust; the checked-in files are the result after
cargo fmt -p margrete-app -- --config max_width=130,use_small_heuristics=Max
```

The sample chart `samples/sample.mgxc` is written by an example of `margrete-format`, run
from the workspace root:

```sh
cargo run -p margrete-format --example sample_chart
```

`crates/margrete-format/tests/data/original-new.mgxc` is the original saving a new chart. Start it
with `re/wine/run-original.sh run`, press Ctrl+S, type a name and press Enter. The file lands in
`re/wine/prefix/drive_c/users/steamuser/Desktop/`. Copy it over the fixture; its song id differs on
every run, and the test only checks that our writer gives back the same bytes.

### Menu bar

`InitInstance` (`FUN_1400bd390`) installs `MargreteVisualManagerDarkMode` as the visual
manager of every MFC bar. `crates/margrete-app/src/shell/menubar.rs` takes its colors from
these decompiles. The first lists the class's vtable; the second holds the overrides that
vtable points at:

```sh
$H -postScript DecompileRuntimeClass.java out/decomp_visual_manager.c MargreteVisualManagerDarkMode 120
$H -postScript DecompileByAddr.java out/decomp_visual_manager_dark.c 1400eb9b0 1400ec250 1400ebfb0 \
   1400ec270 1400ebae0 1400ec090 1400eca70 1400eccb0 1400ec220 1400eba10 1400ec800 1400ec8e0 1400ec550 \
   1400ec6b0 1400ec4a0 1400ec480 1400ec710 1400ed760 1400ec4c0 1400ed750 1400ec740 1400ec760 1400ecb00 \
   1400eb8f0 1400ece10 1400ece80 1400ecf90 1400ed020 1400ec9a0 1400eca40 1400eca60 1400ecbc0 1400ecc30 \
   1400ed730 1400ed720 1400ed700 1400ed6f0 1400eb910
```

The sizes (bar, titles, entries, separators, check mark, bullet, arrow, shadow) come from MFC
code that is not in the exe's own functions. They were measured on screenshots of the original,
as described below.

### Toolbars and status bar

`crates/margrete-app/src/shell/toolbar.rs` uses the same visual manager decompile. The button
order is that of the `RT_TOOLBAR` resources 128, 127, 312 and 539 (step 2, `out/exe`), and
`MENU_IMAGES` is resource 326. The status bar's update handler, which blanks the BPM, beat and
combo panes unless a chart is playing, was found by its format strings:

```sh
$H -postScript DecompileByString.java out/decomp_status_panes.c "BPM %.2f" "TIL %d" "COMBO %d"
tools/.venv/bin/python -I tools/peek.py wine/game/Margrete.exe str 14034796c   # the blank text: ''
```

The Division and timeline combo boxes (`docs/rendering.md` §8) are filled by the toolbar setup
and handled by the two selection handlers and the toolbar reset. They were found with
`tools/DecompileCallers.java`, which decompiles every function that references a symbol whose
name contains a substring (here the combo box class's `SelectItemAll` and `GetItemDataAll`):

```sh
$H -postScript DecompileCallers.java out/decomp_combo_callers.c SelectItemAll GetItemDataAll
$H -postScript DecompileByAddr.java out/decomp_toolbar_combos.c 1400e8ad0 1400e9fc0 1400ea1c0 1400e9dc0
```

Custom opens the Snap grid interval dialog (`docs/rendering.md` §8). Its class was found the same
way, and its `OnInitDialog` and `OnOK` from its vftable at `0x14034c0a8`:

```sh
$H -postScript DecompileCallers.java out/decomp_snap_dialog.c CDialogCustomSnapTick
$H -postScript DecompileByAddr.java out/decomp_snap_dialog_vfuncs.c 1400399d0 1400399e0 140039c30
```

The Insert menu's event commands (`docs/editing.md` "Timing events") go through
`FUN_1400df9f0`, found in `out/command_handlers.tsv`. The dialog classes were found by name;
their constructors, `GetRuntimeClass`, `DoDataExchange`, `OnInitDialog` and `OnOK` come from
the constructor calls in the handler and from the vftables. The parse helpers are the CRT's
`atof`, `fmin`, `fmax` and `_wtoi`, as their use shows, and `1400c0ae0` loads a string resource:

```sh
for c in CDialogInsertBeatEvent CDialogInsertBPMEvent CDialogInsertNoteSpeedEvent CDialogInsertTimelineSpeedEvent; do
   $H -postScript DecompileRuntimeClass.java out/decomp_dlg_$c.c $c 40
done
$H -postScript DecompileByAddr.java out/decomp_event_insert.c 1400df9f0
$H -postScript DecompileByAddr.java out/decomp_event_dialogs.c 14003a980 14003eea0 140039d40 14003ce40 1400c80f0 140048d30 1400c9f00
$H -postScript DecompileByAddr.java out/decomp_event_dialog_vfuncs.c 14003ab70 14003f040 140039ef0 14003cfe0 14003ab20 \
   14003ab80 14003cff0 140004e10 140039f00
$H -postScript DecompileByAddr.java out/decomp_event_dialog_base.c 140004c30 1400b1270 140005440 140005450 140102178
$H -postScript DecompileByAddr.java out/decomp_event_dialog_ok.c 14003ac50 14003d0c0 14003a110
$H -postScript DecompileByAddr.java out/decomp_event_parse.c 1402ad1bc 1402ad80c 1402ad848 1402a8c84 1400c0ae0
$H -postScript DecompileByAddr.java out/decomp_event_beat_insert.c 140048540
$H -postScript DecompileByAddr.java out/decomp_event_set.c 1400c8ef0 1400c9480
tools/.venv/bin/python -I tools/peek.py wine/game/Margrete.exe str 140347924   # first denominator entry
```

The constants 1e7, -1e7 and 1.0 (`DAT_140398778`, `DAT_140398848`, `DAT_140398678`) were read
as little-endian doubles at those addresses.

The view's `WM_KEYDOWN` handler (`docs/rendering.md` §9) is the `msg=0x0100` entry of the view message map above:

```sh
$H -postScript DecompileByAddr.java out/decomp_view_keydown.c 1400de170
```

### Document title, modified mark and saving

`docs/editing.md` (Saving and the title) comes from these decompiles. The document class and
the callers of its runtime class come first. Its virtual functions are next: `OnNewDocument`,
`OnOpenDocument`, `Serialize` and the step-numbering helpers. Then come the title format (found
by its string `" * - "`), the save mark, the one command that forces the document modified, and
the view's `OnInitialUpdate`, which restores the cursor from `CTCK`. Last are File > Import and
the compatibility question it asks. The Preferences dialog (`FUN_140042330` fills it,
`FUN_140042520` stores it, both found by addresses inside them) and the GUID formatter
`FUN_140004050` show that New takes the designer from `DefaultNotesDesigner` and that the
question remembers its answer in `ConvertNextChart`:

```sh
$H -postScript DecompileRuntimeClass.java out/decomp_doc_class.c CMargreteDoc 90
$H -postScript DecompileByAddr.java out/decomp_doc_vfuncs.c 1400c3bb0 1400d4a40 14009a1a0 1400c4850 \
   1400d3670 1400c3680 1400c4310 1400db0b0
$H -postScript DecompileByAddr.java out/decomp_frame_title.c 1400e89a0
$H -postScript DecompileByAddr.java out/decomp_doc_saved_mark.c 1400f0690
$H -postScript DecompileByAddr.java out/decomp_doc_force_modified.c 1400d0090
$H -postScript DecompileByAddr.java out/decomp_view_cursor_restore.c 1400dc440
$H -postScript DecompileByAddr.java out/decomp_import_command.c 1400ea7d0
$H -postScript DecompileByAddr.java out/decomp_import_title.c 1400d3270
$H -postScript DecompileByAddr.java out/decomp_designer_default.c 1400423d4 1400426bb 140004050
```

The compatibility question is strings 565 (question), 566 (detail) and 524 (check box) of
`out/en_US/strings.txt`. MFC's own strings, such as 61443 "Untitled" and 61699 "Save changes
to %1?", are in `out/exe/strings.txt`. The save was checked end to end on a copy of the sample
chart, with the title read after each step (run from the workspace root):

```sh
cp samples/sample.mgxc target/test-scratch/save.mgxc
PORT_ARGS=target/test-scratch/save.mgxc re/wine/shot-port.sh title click:700,430 title key:Control_L+s title
cat re/wine/.title.log
```

The port's compatibility question was checked on a copy of the sample with `xver` set to 0 (the
byte at offset 0x160): the first command shoots the dialog, the second presses Yes and saves,
after which the byte reads 1 again.

```sh
cp samples/sample.mgxc target/test-scratch/compat.mgxc
printf '\x00' | dd of=target/test-scratch/compat.mgxc bs=1 seek=$((0x160)) conv=notrunc
PORT_ARGS=target/test-scratch/compat.mgxc re/wine/shot-port.sh screen:port-compat
PORT_ARGS=target/test-scratch/compat.mgxc re/wine/shot-port.sh click:701,458 key:Control_L+s
xxd -s 0x160 -l 1 target/test-scratch/compat.mgxc
```

### Preferences

The load (`FUN_1400bf290`) and save (`FUN_1400be0b0`) of the preferences, MFC's recent file
list (`FUN_140167924`), the callers of the load and save, the functions that use some of the
values, and every reference to the preferences block of the application object
(`DAT_140406500` + 0x1dd..0x2d0):

```sh
$H -postScript DecompileByString.java out/decomp_settings.c ConfVersion ConvertNextChart MRUFiles \
    DefaultNotesDesigner "Recent File List" Settings LockToolbars PrettyUgc
$H -postScript DecompileCallers.java out/decomp_settings_callers.c 1400bf290 1400be0b0
$H -postScript DecompileByAddr.java out/decomp_settings_users.c 1400e8410 1400e1640 1400ea200 1400bcd00
$H -postScript XrefsTo.java out/xrefs_settings.txt 1404066dd 1404066e0 1404066e8 1404066ec 1404066f0 \
    1404066f1 1404066f4 1404066f8 1404066fc 140406700 140406701 140406702 140406703 140406704 \
    140406708 140406728 140406748 14040674c 140406751 140406761 1404067d0
```

`re/wine/shot-port.sh` points `XDG_CONFIG_HOME` at `target/test-scratch/config`, so the port
reads and writes its preferences there. File > Quit writes them:

```sh
re/wine/shot-port.sh click:26,38 click:52,322
cat target/test-scratch/config/inonote/Margrete/Margrete2_en_US.ini
```

File > Open Recent, with three entries added to the project prefix's registry for the original
(`re/wine/shots/orig-open-recent.png`, cropped to the menu) and to the port's INI file
(`re/wine/shots/port-open-recent.png`):

```sh
K='HKCU\Software\inonote\Margrete2_en_US\Recent File List'
W() { WINEPREFIX=wine/prefix WINEDEBUG=-all \
    LD_LIBRARY_PATH=wine/proton/lib/x86_64-linux-gnu:wine/proton/lib/i386-linux-gnu wine/proton/bin/"$@"; }
W wine reg add "$K" /v File1 /t REG_SZ /d 'C:\charts\recent.mgxc' /f   # likewise File2, File3
W wineserver -w
wine/run-original.sh run &
tools/.venv/bin/python -I tools/xclick.py :77 click 30 33
tools/.venv/bin/python -I tools/xclick.py :77 move 90 139
wine/run-original.sh shot wine/shots/orig-open-recent.png
magick wine/shots/orig-open-recent.png -crop 300x220+216+126 +repage wine/shots/orig-open-recent.png
wine/run-original.sh stop
W wine reg delete "$K" /f; W wineserver -w; wine/run-original.sh check
mkdir -p ../target/test-scratch/config/inonote/Margrete
printf '[Recent File List]\nFile1=%s\n' "$PWD/../target/test-scratch/recent.mgxc" \
    > ../target/test-scratch/config/inonote/Margrete/Margrete2_en_US.ini
wine/shot-port.sh click:26,38 move:80,143 shot:port-open-recent
```

### Tab+wheel

The note type branch of the wheel handler is in `out/decomp_view_input.c` (`FUN_1400e3060`).
In the port, Tab held and three notches toward the user (the first is lost, see
`docs/rendering.md` §Wheel) pick FLICK in the note toolbar; Tab and a notch away go back to
EX-TAP:

```sh
wine/shot-port.sh move:600,450 keydown:Tab wheel:down wheel:down wheel:down keyup:Tab \
    shot:tab-forward keydown:Tab wheel:up keyup:Tab shot:tab-back
```

### Script SLIDE

The run of a script (`FUN_14003d7f0`), the header parser (`FUN_140095ed0`), the catalog
(`FUN_140095950`), dialog 514 and its panel, the insert (`FUN_1400e05c0`, `FUN_1400c5a30`) and the
preview (`FUN_1400b8320`):

```sh
$H -postScript DecompileByString.java out/decomp_script.c g_Elements "!mgscr-begin"
$H -postScript DecompileCallers.java out/decomp_script_callers.c 14003d7f0 140095ed0 14003d230
$H -postScript DecompileCallers.java out/decomp_script_dialog_callers.c 14003d7f0
$H -postScript DecompileByAddr.java out/decomp_script_list.c 140095950
$H -postScript DecompileByAddr.java out/decomp_script_dialog.c 1400948d0 14003d230 14003e2e0 14003e330 14003df50
$H -postScript DecompileByAddr.java out/decomp_script_ok.c 14003e2d0 14003d790 140094560
$H -postScript DecompileByAddr.java out/decomp_script_ui.c 140093a90 140093ba0 140093bd0 140093c40 1400942e0 \
    140094340 1400951c0
$H -postScript DecompileByAddr.java out/decomp_script_track.c 1400934e0 140093780 140093960
$H -postScript DecompileByAddr.java out/decomp_script_scroll.c 140094c40 140094d60 140094f90 14003fa60
$H -postScript DecompileByAddr.java out/decomp_script_command.c 1400e05c0
$H -postScript DecompileByAddr.java out/decomp_script_insert.c 14003d380 1400c5a30 1400df670 14003d690
$H -postScript DecompileByAddr.java out/decomp_script_note_helpers.c 14004cee0 140047610
$H -postScript DecompileByAddr.java out/decomp_script_preview.c 1400b82e0 1400b8320 1400af5f0 1400af680
$H -postScript DecompileByAddr.java out/decomp_script_preview_box.c 1400b7ca0
```

The reference shots are the dialog of the Zigzag SLIDE command (Z) and of the curve script
chosen with Home, cropped to the client area:

```sh
wine/run-original.sh run &
tools/.venv/bin/python -I tools/xclick.py :77 click 640 400
tools/.venv/bin/python -I tools/xclick.py :77 key z
wine/run-original.sh shot wine/shots/.screen.png
magick wine/shots/.screen.png -crop 808x395+4+201 +repage wine/shots/script-dialog.png
tools/.venv/bin/python -I tools/xclick.py :77 key Home
wine/run-original.sh shot wine/shots/.screen.png
magick wine/shots/.screen.png -crop 808x395+4+201 +repage wine/shots/script-dialog-curve.png
rm wine/shots/.screen.png
wine/run-original.sh stop && wine/run-original.sh check
```

The port's shots use the scripts shipped with the original, and are compared the same way:

```sh
MARGRETE_APP_DIR=$PWD/../.. wine/shot-port.sh click:640,400 key:z screen:port-script \
    key:Home screen:port-script-curve
magick wine/shots/port-script.png -crop 808x395+236+203 +repage port-crop.png
magick compare -metric AE -fuzz 6% wine/shots/script-dialog.png port-crop.png diff.png
rm port-crop.png diff.png
```

### Bookmarks

The two menu commands (`FUN_1400e2090`, `FUN_1400e2740`), the insert and its name
(`FUN_1400ca5b0` sets a bookmark), dialog 536 (`CDialogInsertBookmark`), dialog 535 and the
delete (`FUN_1400ca710`) and jump (`FUN_1400e2d10`) on the document:

```sh
$H -postScript DecompileByAddr.java out/decomp_bookmark_handlers.c 1400e2090 1400e2740
$H -postScript DecompileByAddr.java out/decomp_bookmark_insert.c 14003a260 140048df0 140048b30 1400ca5b0 14003a3b0
$H -postScript DecompileRuntimeClass.java out/decomp_dlg_insert_bookmark.c CDialogInsertBookmark 40
$H -postScript DecompileByAddr.java out/decomp_dlg_insert_bookmark_vfuncs.c 14003a470 14003a4e0 14003a4f0 \
    14003a7f0 14003a970
$H -postScript DecompileByAddr.java out/decomp_dlg_edit_bookmarks.c 140006300 140006380 1400061e0 1400065d0 \
    140006820 1400068c0 140006c20 140006fd0
$H -postScript DecompileByAddr.java out/decomp_bookmark_doc.c 1400ca710 1400e2d10
```

The reference shots are of a new chart with bookmarks inserted through Insert > Insert Bookmark
at Cursor Position. `insert-bookmark-dialog.png` and `bookmark-color-popup.png` show dialog 536
with its color bar open, from one screen shot cropped with `-crop 409x185+196+306` and
`-crop 120x120+300+420`. The list is Insert > Edit Bookmarks..., before and after a click on
the first row:

```sh
wine/run-original.sh run &
tools/.venv/bin/python -I tools/xclick.py :77 click 98 33     # Insert
tools/.venv/bin/python -I tools/xclick.py :77 click 150 268   # Edit Bookmarks...
wine/run-original.sh shot wine/shots/.screen.png
magick wine/shots/.screen.png -crop 651x227+75+285 +repage wine/shots/edit-bookmarks-dialog.png
tools/.venv/bin/python -I tools/xclick.py :77 click 135 355
wine/run-original.sh shot wine/shots/.screen.png
magick wine/shots/.screen.png -crop 651x227+75+285 +repage wine/shots/edit-bookmarks-selected.png
rm wine/shots/.screen.png
wine/run-original.sh stop && wine/run-original.sh check
```

The port's shots insert two bookmarks, open the list, choose the first row, open Edit over it,
and press Delete. Run from the workspace root:

```sh
re/wine/shot-port.sh click:104,38 click:160,293 screen:port-insert-bookmark key:Return key:Control_L+Up \
    click:104,38 click:160,293 key:Return click:104,38 click:160,272 screen:port-edit-bookmarks \
    click:414,356 screen:port-edit-bookmarks-selected click:904,373 screen:port-edit-child key:Escape \
    click:904,415 screen:port-delete-ask
magick re/wine/shots/port-edit-bookmarks-selected.png -crop 653x229+314+286 +repage port-crop.png
```

`port-crop.png` holds the caption and client of the list, to compare its lines with
`edit-bookmarks-selected.png` (`docs/rendering.md` §8); delete it afterwards.

### Reference images

Insert > Reference Image is case `0x8111` of `out/decomp_event_insert.c`. Drawing is in
`out/decomp_view_layers.c` (`FUN_140010d80` cache, `FUN_140011130` image, `FUN_140012730`
handles), and the hit test is in `out/decomp_view_hit_kinds.c`. The rest is below: the event
delete and the image's `create`; the Resize and Move actions, each an "applies" test and a
drag; their constructors, called from `FUN_1400db110`, with the pointer-to-tick mapping
`FUN_140010460`:

```sh
$H -postScript DecompileByAddr.java out/decomp_refimage_cmd.c 1400c9730 1400e7050
$H -postScript DecompileByAddr.java out/decomp_view_refimage.c 1400ab520 1400ab540 1400ab680 1400ab6a0
$H -postScript DecompileByAddr.java out/decomp_view_refimage_ctor.c 1400e6e90 1400e6f70 140010460
```

Ghidra does not name the methods of these mouse actions. `tools/rtti.py` finds them from the
class name. Slot 8 of each vftable is the "applies" test, slot 12 the button release (the
Erase action's `FUN_1400ab7d0`) and slot 17 the drag (`FUN_1400ab540`, `FUN_1400ab6a0`):

```sh
tools/.venv/bin/python -I tools/rtti.py wine/game/Margrete.exe vftables MargreteViewMouseActionReferenceImageMove \
    MargreteViewMouseActionReferenceImageResize MargreteViewMouseActionReferenceImageErase
tools/.venv/bin/python -I tools/rtti.py wine/game/Margrete.exe name 0x140394058
```

The port's shots open a chart with an image at tick 480. The first run hovers the bottom
handle and drags the middle handle up, the second drags the bottom handle down, and the third
chooses the Eraser and clicks the middle handle (`docs/rendering.md` §5, Mouse). Make the chart
from `samples/sample.mgxc`: set `ex_version` to `EX_VERSION_NEXT` (or the compatibility question
comes first) and add `ReferenceImage { tick: Tick(480), param: 0x780, path }`.
Save it as `target/test-scratch/refimg.mgxc`, then run from the workspace root:

```sh
PORT_ARGS=target/test-scratch/refimg.mgxc re/wine/shot-port.sh shot:refimg-start move:922,569 shot:refimg-hot \
    press:922,428 move:922,400 move:922,328 release shot:refimg-moved
PORT_ARGS=target/test-scratch/refimg.mgxc re/wine/shot-port.sh press:922,569 move:922,600 move:922,641 release \
    shot:refimg-resized
PORT_ARGS=target/test-scratch/refimg.mgxc re/wine/shot-port.sh click:446,64 move:922,428 shot:refimg-erase-hot \
    click:922,428 move:700,428 shot:refimg-erased
```

### Plugins

The plugin loader (`FUN_1400ed840`, `FUN_1400ee160`), dialog 570, the menu and the host side of
every SDK interface, which `margrete-extension` mirrors (`docs/extensions.md`):

```sh
$H -postScript DecompileByString.java out/decomp_plugin.c MargretePluginGetInfo MargretePluginCommandCreate plugins
$H -postScript DecompileByString.java out/decomp_plugin_str.c '"MargretePlugin"' '"Plugins"' \
    '"Failed to load plugin"' '"ManagePlugins"'
$H -postScript DecompileRuntimeClass.java out/decomp_plugin_dlg.c CDialogManagePlugins 40
$H -postScript DecompileCallers.java out/decomp_plugin_dlg2.c '"CDialogManagePlugins::vftable"' \
    '"CMargretePluginContextImpl::vftable"'
$H -postScript DecompileByAddr.java out/decomp_plugin_ctx.c 1400d4f10 1400dae70 1400daeb0 1400daef0 1400dafd0 \
    1400dafe0 1400db070 1400dac40 1400dac90 1400dacd0 1400dada0 1400d4cf0 1400d4d00 1400d4d30 1400d4d70 1400d4db0 \
    1400d4dd0 1400d4e60 1400d4e80 1400d4ea0 1400d4ed0 1400d4ef0
$H -postScript DecompileByAddr.java out/decomp_plugin_chart.c 1400d8640 1400d8680 1400d8790 1400d87b0 1400d87f0 \
    1400d8a80 1400d8dd0 1400d8de0 1400d8fc0 1400d99d0 1400da530 1400da700 1400da8c0 1400daa80
$H -postScript DecompileByAddr.java out/decomp_plugin_chartinternal.c 140048150 140048200 1400c5f30 14004cee0 \
    1400d6270 140048650
$H -postScript DecompileByAddr.java out/decomp_plugin_note.c 1400d4f20 1400d4fa0 1400d4fe0 1400d4ff0 1400d5080 \
    1400d52e0 1400d5300 1400d5330 1400d5410 1400d56a0 1400d5920 1400d59c0 1400d5c30 1400d5f50 1400d6060 1400d60a0 \
    1400d6140
$H -postScript DecompileByAddr.java out/decomp_plugin_events.c 1400d7d80 1400d63b0 1400d7dc0 1400d7df0 1400d7f70 \
    1400d8230 1400d74f0 1400d6c80 1400d7530 1400d76b0 1400d7970 1400d6c40 1400d6ca0 1400d6e20 1400d70e0 1400d6370 \
    1400d63c0 1400d63f0 1400d6570 1400d6830
$H -postScript DecompileByAddr.java out/decomp_plugin_internal.c 1400d6170 140047610 140047450 140047950 140047b40 \
    140047d60 140047ed0 1400eff70 1400f00e0 1400f01f0 1400f02d0 1400f0560 1400f0600 140020260
$H -postScript DecompileByAddr.java out/decomp_plugin_undo.c 1400cfeb0 1400eb1f0 1400c4850 1400f0770 1400e4090
$H -postScript DecompileByAddr.java out/decomp_plugin_host1.c 1400bf290 1400bef80 1400bcd00 1400eac00 1400eaea0
$H -postScript DecompileByAddr.java out/decomp_plugin_host2.c 14003f1c0 14003f280 14003f440 1400e2b50 1400e9700 \
    1400bf1c0
$H -postScript XrefsTo.java out/decomp_plugin_xrefs.c 1400ed840 1400ee160 140406880 1404068c0
$H -postScript XrefsTo.java out/decomp_plugin_xrefs2.c 140406908 140406910 140406918
$H -postScript XrefsTo.java out/decomp_plugin_xrefs3.c 1400f02d0 1400f0770 1400d4d70 1400e2b50 1400e9700 14003f1c0 \
    14003f280 14003f440
```

# Attribute Editing Mode and dialog 571

`decomp_plugin_undo.c` above also holds `FUN_1400e4090`, the attribute popups' handler
(`docs/editing.md`, Attribute Editing Mode). The click that opens them, and the AIR-CRUSH
interval dialog's init, radio, OK and data exchange handlers:

```sh
$H -postScript DecompileByAddr.java out/decomp_attribute_tool.c 1400e2a10 1400eaa40
$H -postScript DecompileByAddr.java out/decomp_dlg_air_crush_interval.c 140004e60 140004ed0 140004e70 140005220 \
    140004e10
```

The line color swatches of the popups are images of the edit toolbar's collection (bitmap and
toolbar resource 326), which the port already loads as the menu images.

The port's shots of the menu, dialog 570 and the sample's run are made as `docs/extensions.md`,
Screenshots, describes.

### Curved scroll speed dialog (585)

`CDialogInsertCurvedTimelineSpeedEvent`, opened by command 33058 (`FUN_1400df9f0` case
`0x8122`). The decompiled code: the message map getter, `DoDataExchange`, `OnInitDialog` and
`OnOK`; the constructor and destructor; the curve builder, de Casteljau, the edit filler, the
canvas paint, its mouse handler, `EN_CHANGE` and `CBN_SELCHANGE`; the canvas window's helpers.
The constants, the Template table (40 bytes per entry: name pointer, A.x, A.y, B.x, B.y) and
the message map are read with `peek.py` and `mfc_tables.py`:

```sh
$H -postScript DecompileByAddr.java out/decomp_dlg_curve.c 14003c120 14003b160 14003c130 14003c200
$H -postScript DecompileByAddr.java out/decomp_dlg_curve_ctor.c 14003add0 14003b020
$H -postScript DecompileByAddr.java out/decomp_dlg_curve_logic.c 14003b250 140008fe0 14003bea0 14003b550 \
    14003c400 14003c6a0 14003c870
$H -postScript DecompileByAddr.java out/decomp_dlg_curve_canvas.c 14003bcc0 1400045c0 140004430
tools/.venv/bin/python -I tools/mfc_tables.py msgmap 0x14034d030
tools/.venv/bin/python -I tools/peek.py wine/game/Margrete.exe f64 140398678 140398750 1403986e8   # 1, 1920, 30
tools/.venv/bin/python -I tools/peek.py wine/game/Margrete.exe f32 140398794 140398690 140398620 140398758  # 30, 2, 1, 5
tools/.venv/bin/python -I tools/peek.py wine/game/Margrete.exe u64 1403f2820   # first template's name
tools/.venv/bin/python -I tools/peek.py wine/game/Margrete.exe f64 1403f2828 1403f2830 1403f2838 1403f2840
tools/.venv/bin/python -I tools/peek.py wine/game/Margrete.exe str 14034cf00 14034796c 14034d018  # InSine, '', %d
```

Step the template addresses by 0x28 for the other 11 entries; the table ends at `0x1403f2a28`.
The port's shots: `wine/shot-port.sh click:98,38 click:200,101 screen:port-curve-dialog`
(Insert, then the menu entry), then `click:816,309` for the list or `press`/`move`/`release` on
a control point. `wine/shots/curve-dialog.png` is the original's: with `run-original.sh run`, click
Insert at (102, 33) and the entry at (190, 97), `shot` the screen and crop it with
`magick -crop 714x311+43+243`.

Curved SLIDE (`docs/editing.md` §Curved SLIDE, `docs/rendering.md` §Curved SLIDE): the
command, the object's constructor, draw, hit test and build, its Lua run, the two mouse actions
and their registration. The view's paint and hit test call the objects at document `+0x200`
(`decomp_view_render.c`, `decomp_view_hit.c`):

```sh
$H -postScript DecompileByAddr.java out/decomp_curved_slide.c 1400e05c0
$H -postScript DecompileByAddr.java out/decomp_curved_slide_obj.c 1400e7550 1400a0f50 1400a1130 1400a2020 1400a2760
$H -postScript DecompileByAddr.java out/decomp_curved_slide_build.c 1400a2890 1400a2e30 1400a2ee0
$H -postScript DecompileByAddr.java out/decomp_curved_slide_lua.c 1400a2c80
$H -postScript DecompileByAddr.java out/decomp_curved_slide_actions.c 1400a09e0 1400a09f0 1400a0a20 1400a0b20 \
    1400a0b30 1400a0b50 1400a0c40 1400a0c60
$H -postScript DecompileByAddr.java out/decomp_curved_slide_reg.c 1400a0e20 1400a1000
tools/.venv/bin/python -I tools/peek.py wine/game/Margrete.exe f32 14039860c   # 0.5, the end's lane rounding
```

The port's shots: `MARGRETE_APP_DIR=$PWD/../.. wine/shot-port.sh key:r shot:curved-slide
click:643,750 shot:curved-slide-sym click:420,428 shot:curved-slide-commit` (add the object, turn
on `symmetryH`, commit). The original's view stays white under `run-original.sh`, so there is no
reference shot.

## Edit variants that do nothing

`docs/editing.md` § Selection shows that 32949, 32950, 32995 and 32824 are no-ops. Regenerate the evidence
from `re/`:

```sh
tools/.venv/bin/python -I tools/peek.py wine/game/Margrete.exe u64 140395d00 140395d08 140395d10 \
    140395d20 140395d28 140395d30 140395d80 140395d88 140395d90 140395da0 140395da8 140395db0
$H -postScript DecompileByAddr.java out/decomp_edit_noops.c 1400df6c0 1400df380
```

Each map entry is `WM_COMMAND` (0x111), then the ID twice, then nSig 0x3d (`ON_COMMAND_EX`).

## Copy, paste and their enable state

`docs/editing.md` § Copy and paste. The handlers were found by scanning the view's message map
for the Edit IDs (32-byte entries; nCode `0xffffffff` marks the update-UI ones). Regenerate from
`re/`:

```sh
$H -postScript DecompileByAddr.java out/decomp_copy.c 1400ced10 140010320 1400df2c0
$H -postScript DecompileByAddr.java out/decomp_edit_update_ui.c 1400dd430 1400dd4e0 1400dd580
$H -postScript DecompileByAddr.java out/decomp_view_flags.c 1400dce5a 1400b0957
$H -postScript DecompileByAddr.java out/decomp_view_up.c 1400b0bd5
$H -postScript DecompileByAddr.java out/decomp_play_command.c 1400e1640
```

Ghidra decompiles only `1400dd580` of the update-UI three; read the other two with
`objdump -d --no-show-raw-insn -M intel --start-address=0x1400dd430 --stop-address=0x1400dd580 wine/game/Margrete.exe`.
The Copy handler `FUN_1400df1c0` is in `out/decomp_edit_handlers.c`. The `+0x11c` writes are at
`0x1400a54ab` (set), `0x1400a7cb1` and `0x1400df5da` (clear). `decomp_play_command.c` shows
that the play commands use the global `DAT_1404067e9`, not `+0x30`.

## Playback

`margrete-audio` and `crates/margrete-app/src/shell/playback.rs` (`docs/editing.md`,
"Playback") follow these decompiles: the unsaved-chart notice, the player's start, parts and
timer, the view's handler of the player's notifications, the toolbar's play speed control, the
start and stop of a playback, and the status bar's creation. Regenerate from `re/`:

```sh
$H -postScript DecompileByAddr.java out/decomp_notice.c 1400c0360
$H -postScript DecompileByAddr.java out/decomp_player.c 14000a830 14000b6b0
$H -postScript DecompileByAddr.java out/decomp_player_parts.c 14000b6a0 14000a5a0 14000b020 14004b1e0 14004beb0 1402a8e70
$H -postScript DecompileByAddr.java out/decomp_player_tick.c 14000b470 14000b970
$H -postScript DecompileByAddr.java out/decomp_player_notify.c 1400eb150 1400dce10
$H -postScript DecompileByAddr.java out/decomp_player_ui.c 1400bcd00 1400c3490 1400d3670 1400dd680 1400ea2e0 1400ead30
$H -postScript DecompileByAddr.java out/decomp_player_view.c 1400eaaa0 1400eaab0 1400e63f0 14000b250 14001b080 1400ea200
$H -postScript DecompileByAddr.java out/decomp_play_start.c 1400d18f0 1400d1a40
$H -postScript DecompileByAddr.java out/decomp_status_create.c 1400e8410
```

## Calculate Combo

`margrete_edit::combo::ComboCount` and `Shell::calculate_combo` (`docs/combo.md` §9) follow
the handler of Tools > Calculate Combo (command 32938, from `out/command_handlers.tsv`). Its
two line ends, `DAT_1403484c8` and `DAT_140393d68`, were read with
`tools/.venv/bin/python -I tools/peek.py ../Margrete.exe str 1403484c8 140393d68`. Regenerate
from `re/`:

```sh
$H -postScript DecompileByAddr.java out/decomp_calculate_combo.c 1400e1880
```

## Basic Info pane

`FUN_140024370` fills the Basic Info pane's property grid; it lists the files of the chart's
folder with `.wav`, `.mp3`, `.ogg` or `.m4a` for the BGM (the music formats deviation in
`docs/parity-checklist.md`). Regenerate from `re/`:

```sh
$H -postScript DecompileByAddr.java out/decomp_basic_info.c 140024370
```

## Course export

`margrete_format::ugr` (`docs/course.md`) follows the Export handler of Tools > Create Course,
the dialog's defaults and the helpers they call (file open, GUID, stream writes). Regenerate
from `re/`:

```sh
$H -postScript DecompileByString.java out/decomp_ugr.c "UMIGURI Course Rule File (*.ugr)|*.ugr||" "My Course" "Hard2Air"
$H -postScript DecompileByAddr.java out/decomp_ugr_helpers.c 1400341e0 1400319e0 140031bf0 14012c8b8 14012c3c8 1400038d0 14002e5d0
```

`crates/margrete-format/tests/data/course.ugr` is the original exporting a course. Start it with
`re/wine/run-original.sh run`, open Tools > Create Course, set each of the three tracks to
"Select random by level" (it starts at level 1), tick no duplicates and hide records, and in the
special controls turn on speed (set to 1.25), field wall and skill, keeping their other values; the
fixture's text shows the result. Export to the Desktop. The file lands in `re/wine/prefix/drive_c/users/steamuser/Desktop/`. Its
`CRSID` differs on every run; `tests/ugr.rs` writes the ID it holds.

## Chart to image

`margrete-image` (`docs/chart-image.md`) follows `ChuniChartBitmapExporter`: the dialog and the
command, the exporter's constructor, its drawing slots, its column walk and music header, its
font helper and the last-tick walk. Regenerate from `re/`:

```sh
$H -postScript DecompileByString.java out/decomp_chart_image.c "Portable Network Graphics (*.png)|*.png||" "image/png"
$H -postScript DecompileByAddr.java out/decomp_chart_image_cmd.c 1400de520
$H -postScript DecompileByAddr.java out/decomp_chart_image_ctor.c 1400237f0 14002bb20 140048ee0
$H -postScript DecompileByAddr.java out/decomp_chart_image_dialog.c 14002bff0 14002c320
$H -postScript DecompileByAddr.java out/decomp_chart_image_redraw.c 14002c330
$H -postScript DecompileByAddr.java out/decomp_chart_bitmap.c 1400239e0 140023a00 140023a20 140051b20 140051d00 140052330 140052f00 1400531b0 140053790 140053dd0 140053ec0 140054450
$H -postScript DecompileByAddr.java out/decomp_chart_bitmap_top.c 140050f20 140054fb0 140050b00 140050bd0 140050d40
$H -postScript DecompileByAddr.java out/decomp_chart_bitmap_font.c 1400561c0 140048ee0
$H -postScript DecompileByAddr.java out/decomp_chart_last_tick.c 14004a930
```

Ghidra drops the stack and `xmm` arguments of the GDI+ calls (`GdipDrawImageRectRect`,
`GdipFillRectangle`); read them from `objdump -d -M intel --start-address=…` of the call site.

`wine/shots/convert-plain.png`, `convert-info.png` and `convert-wide.png` are the original's
exports of `samples/sample.mgxc`. Start it with `wine/run-original.sh run`, open the sample,
choose File > Convert Chart to Image and save once with both check boxes off, once with
"Display music info" on and once with "Extended Field (48 lanes)" on.

`wine/shots/convert-dialog.png` and `convert-dialog-wide.png` are the original's dialog with
the sample, before and after clicking "Extended Field (48 lanes)". The port's matching shots,
and one after three wheel notches over the preview, come from (run in `margrete-rs` after
`cargo build`; the first click opens the File menu, the second Convert to image):

```sh
export MARGRETE_APP_DIR=$PWD/re/wine/game PORT_ARGS=samples/sample.mgxc
re/wine/shot-port.sh click:26,38 click:94,293 screen:port-convert-dialog
re/wine/shot-port.sh click:26,38 click:94,293 click:334,199 screen:port-convert-dialog-wide
re/wine/shot-port.sh click:26,38 click:94,293 move:600,400 wheel:up wheel:up wheel:up screen:port-convert-wheel
```

In the original, the same three notches over the preview moved the thumb two steps, since
Wine's first notch is not lost.

## Selection frame handles

`docs/rendering.md` § Mouse (MoveSelection2, ResizeSelection2, MoveEvent). The actions were
found by the vtables their factories build: the first `lea` of a factory is a
`std::_Ref_count_obj2<…>` vtable, the second the action's (ResizeSelection2 `0x140394650`,
factory `FUN_1400e6cb0`; MoveEvent `0x140393fa0`, factory `FUN_1400e6db0`). Slot `+0x40` is
"applies", `+0x80`/`+0x88`/`+0x90` are down/move/up. Regenerate from `re/`:

```sh
$H -postScript DecompileByAddr.java out/decomp_move_selection_actions.c 1400a7de0 1400a7e90 1400a7f50 1400a80b0
$H -postScript DecompileByAddr.java out/decomp_scale_selection.c 1400a9230 1400a9250 1400a9340 1400a9470
$H -postScript DecompileByAddr.java out/decomp_scale_helpers.c 1400aa860 140047d60 1400ad3a0 1400acf90 140048f50
$H -postScript DecompileByAddr.java out/decomp_scale_fix.c 1400ad7d0 1400ad510 140048f50
$H -postScript DecompileByAddr.java out/decomp_move_event.c 1400aad60
```

File > New window and the command line (`docs/editing.md`, New window):

```sh
$H -postScript DecompileByString.java out/decomp_new_window.c "windowPosLeft=" " /windowPosTop="
$H -postScript DecompileByAddr.java out/decomp_command_line_info.c 1400bcac0
```

## Comparing with the original

`wine/run-original.sh` runs the original in a sandbox inside this folder. It uses a copy of
GE-Proton's Wine, its own prefix with AeDebug off, and a copy of the game. It never writes to
Steam's folders: `setup` snapshots the hashes of `compatibilitytools.d` and of the game folder,
and `check` compares them again. Run `check` after every session.

```sh
wine/run-original.sh setup                 # once
wine/run-original.sh run &                 # Margrete on the headless X server :77
tools/.venv/bin/python -I tools/xclick.py :77 click 30 33   # drive it with XTest
wine/run-original.sh shot wine/shots/file.png
wine/run-original.sh stop && wine/run-original.sh check
wine/run-original.sh --uninstall           # removes the prefix, the copies and the shots
```

On the screen of `run-original.sh`, the client area of the window starts at (4, 23).
`wine/shots/` keeps the reference shots of every menu (`file.png`, `edit.png`, …,
`toolbars.png`, `lang.png`, `hover.png`). `snap-dialog.png` and `snap-dialog-list.png` are the Snap grid
interval dialog's client area and the dialog with the denominator's list open: open the
Division list, choose Custom, `shot` the screen and crop the dialog with `magick -crop`. `bpm-dialog.png`, `beat-dialog.png` and `scroll-speed-dialog.png` are dialogs 316, 317 and 318, opened with B, M and N and cropped the same way. Wine draws Tahoma 8 pt, writes "Control+N" and
always underlines the mnemonics; Windows draws Segoe UI 9 pt, writes "Ctrl+N" and underlines
only after Alt is pressed.

`wine/shot-port.sh` builds no code. It runs `target/debug/margrete` in a nested headless KWin
and takes the same kind of shots, for example
`wine/shot-port.sh click:25,39 move:60,110 shot:port-file`. Its header explains the
coordinates. `screen:NAME` shoots the whole nested screen, for the port's other windows such as a
dialog; `tools/xclick.py DISPLAY windows` lists the windows it lays out.

# Split View

```
$H -postScript DecompileByAddr.java out/decomp_split_view.c 1400eabe0 1400ead30
objdump -d -M intel --start-address=0x1400eabe0 --stop-address=0x1400eac30 wine/game/Margrete.exe
objdump -d -M intel --start-address=0x1400e9b20 --stop-address=0x1400e9c40 wine/game/Margrete.exe
```

Ghidra has no function at the update handler `0x1400eabe0`, so it is read with `objdump`, as is
the `CSplitterWnd::Create` call in `OnCreateClient` (`0x1400e9b20`). The handlers come from
the message map entries at `0x140397710` and `0x1403979b0`. The splitter geometry in
`docs/rendering.md` §10 was measured under Wine in a shot of the split window: run the
original, press `/` and `shot` it (`wine/shots/split-original.png`; the port's is `split-port.png`, from `PORT_ARGS=samples/sample.mgxc wine/shot-port.sh key:slash shot:split-port`).

The tracker was measured the same way: with the original split, `tools/xclick.py :77 press X Y`
on the bar, `move X Y`, `run-original.sh shot` while the button is held, then `release` and
another shot; the pixels that differ from a shot before the press are the tracker. The views
stay white under Wine, so inverted pixels read `0x000000`. In the port, `shot-port.sh key:slash
press:X,Y move:X,Y screen:NAME` shoots the tracker (`screen:` keeps the drag going). These
shots were scratch and are not kept.

## Docking panes

`margrete_app::shell::panes` and `margrete_app::note_filter` (`docs/rendering.md` §11) follow
the frame's pane creation (`FUN_1400e7d80`, `FUN_1400e9370`), the pane classes in
`0x1400af000`–`0x1400b6400` (Front View up to `0x1400b1400`, Visible Notes from
`0x1400b1410`, Proofread from `0x1400b1d10`, Waveform from `0x1400b48a0`), and the users of the
note filter `DAT_1404067a8`. The pane classes were placed with
`DecompileRuntimeClass.java <out> CPaneWaveform 0` (and `CPaneFrontView`, `CPaneProofread`),
whose only user of each runtime class is the class's `CreateObject`. The pane layout and the
caption glyphs were measured on `wine/shots/panes-original.png`. Regenerate from `re/`:

```sh
$H -postScript DecompileRange.java out/decomp_panes.c 1400af000 1400b5200
$H -postScript DecompileRange.java out/decomp_pane_waveform.c 1400b48a0 1400b6400
$H -postScript DecompileByAddr.java out/decomp_frame_panes.c 1400e7d80
$H -postScript DecompileByAddr.java out/decomp_create_panes.c 1400e9370
$H -postScript DecompileByAddr.java out/decomp_note_filter_users.c 1400bcd00 1400a7ae0 1400df380 \
   1400dd7b0 1400aba80 1400ab0b0 1400ab7d0 1400aaa00 1400e2ed0
```

`margrete_app::front_view` follows the Front View's drawing helpers (field box, grid, nodes)
and its node tests. `margrete_app::waveform` and `margrete_audio::Waveform` follow the
Waveform pane's input handlers and brushes, the music loader and its caller, the tempo-time
sum and the Direct2D wrappers the paint calls. Where the decompiler dropped the XMM arguments
of the paint `FUN_1400b4bb0`, they were read from `objdump -d --start-address=0x1400b4bb0
--stop-address=0x1400b6400 $O/Margrete.exe`, and its float constants from `.rdata`
(`docs/rendering.md` §11). Regenerate from `re/`:

```sh
$H -postScript DecompileRange.java out/decomp_front_view_draw.c 140021040 140022a30
$H -postScript DecompileByAddr.java out/decomp_front_view_nodes.c 140022a30 140023160
$H -postScript DecompileRange.java out/decomp_pane_waveform_input.c 1400b6400 1400b8000
$H -postScript DecompileByAddr.java out/decomp_waveform_music.c 1400c45c2 1400d05ba 140048b30
$H -postScript DecompileByAddr.java out/decomp_waveform_d2d.c 1400202e0 140106710 140105020 \
   14010686c 140105b60 14010530c 140106aec
$H -postScript DecompileCallers.java out/decomp_waveform_decode.c BASS_ChannelGetData \
   'CPaneWaveform::vftable' 'CPaneWaveformRenderTarget::vftable'
```

## Chart Property, Export `.ugc`, and Scale Time

`margrete_app::shell::property_dialog`, `File > Export` / `Export As...`, and Scale Time
(dialog 329) follow `CDialogChartProperty` (dialogs 106 and 320), `FUN_1400de740`,
`FUN_1400675e0` and `CDialogTransScale` (`FUN_140043000`/`FUN_1400430d0`). Regenerate from `re/`:

```sh
$H -postScript DecompileByAddr.java out/decomp_chart_property_cmd.c 1400de6f0
$H -postScript DecompileByAddr.java out/decomp_chart_property_dlg.c 14002a730 14002a790
$H -postScript DecompileByAddr.java out/decomp_chart_property_general.c 140023ea0 140028da0
$H -postScript DecompileByAddr.java out/decomp_chart_property_pages.c 140024370 14002aef0 14002af40
$H -postScript DecompileByAddr.java out/decomp_export_and_scale.c 1400de740 1400675e0 140043000 1400430d0
```
