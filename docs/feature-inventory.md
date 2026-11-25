# Margrete 1.9.3 — Feature Inventory

Source of truth: static analysis of `Margrete.exe` v1.9.3-89c5cdc (MFC Feature Pack, x64,
Direct2D/GDI+), `i18n/en_US.dll`, bundled data and scripts. Raw dumps live in `research/out/`
(regenerate with `research/tools/dump_resources.py`, see `research/README.md`). Resource IDs are kept
so every item can be traced back to the original.

Legend for the parity column: ✅ implemented and verified · 🟡 partial · ⬜ not started ·
❌ not reproducible (see notes). The authoritative status table is `docs/parity-checklist.md`.

## 1. Application shell

| Item | Original | Notes |
|---|---|---|
| Main frame | MFC SDI (`MargreteApp`, `MargreteView`), title `"<file> - Margrete"`, `*` when dirty | Window position persisted (`windowPosLeft/Top`) |
| Multiple windows | File > New window (33024) spawns a second process | `/windowPosLeft= /windowPosTop=` CLI args |
| Toolbars | Standard (bitmap 128, 13 buttons), Notes (bitmap 312, 19 buttons), Edit (bitmap 326, 24 buttons), Playback-rate combo, Snap grid combo, Timeline combo | Lockable (`LockToolbars`), MFC customization dialogs |
| Docking panes | Basic Info (property grid, dlg 106), Comments (dlg 320), Proofread results, Front View, Waveform | `Toolbars and Docking Windows` submenu |
| Status bar | Tool, BPM `BPM %.2f`, beat `%d : %d`, `COMBO %d`, `Playback Rate: x%.2f`, `TIL n` | Toggle (59393) |
| Split view | `/` key (32933) splits working window vertically | Two independent scroll positions |
| Language | `i18n/lang_list` + resource DLLs (ja_JP built in, en_US) | Restart required (strings 'Changed the display language') |
| Visual themes | Windows/Office/VS styles (strings 484–494), dark mode via `DarkMode_Explorer` | |

## 2. Menus (resource 128)

File: New (Ctrl+N) · New window · Open… (Ctrl+O) · Import Other Format File… (`.ugc`, `.sus`) ·
Open Recent (MRU, count configurable) · Save (Ctrl+S) · Save As… (Ctrl+Shift+S) · Chart Property (P) ·
Export (F5, `.ugc`) · Export As… · Convert to image… · Quit.

Edit: Undo (Ctrl+Z) · Redo (Ctrl+Y) · Cut (Ctrl+X) · Copy (Ctrl+C) · Copy Events (Ctrl+Shift+C) ·
Paste (Ctrl+V) · Paste Flipped (Ctrl+Shift+V) · Delete (Del) · Delete Selected Child Notes (Ctrl+Del) ·
Delete Selected Events (Shift+Del) · Select All (Ctrl+A) · Unselect (Ctrl+Shift+A) ·
Select from head to cursor (32949) · Select from cursor to tail (32950) ·
(Ctrl+Del, Shift+Del, 32949 and 32950 reach handlers that ignore them; see `docs/editing.md`) ·
Move Selected Notes to Current Timeline (Ctrl+T) · Disable SLIDE-BEGIN Linking (F, toggle).

Insert: BPM Change (B) · Scroll Speed Change (N) · Curved Scroll Speed Change · Note Speed Change (D) ·
Time Signature (M) · Curved SLIDE (R) · Zigzag SLIDE (Z) · Script SLIDE · Breaking Marker ·
Edit Bookmarks… · Insert Bookmark at Cursor (Ctrl+B) · Reference Image….

Transform: Flip Horizontally (H) · Flip Vertically (V) · Merge SLIDE–Step (J) · Merge SLIDE–Control (Shift+J) ·
Split SLIDE (K) · Convert SLIDE to AIR-SLIDE (G) · Convert AIR-SLIDE to SLIDE · Merge AIR-CRUSH ·
Split AIR-CRUSH · Scale Time (L).

View: Zoom In · Zoom Out · Visible Control Notes (C) · Display SLIDE judging area · Split View (/) ·
Toolbars and Docking Windows · Status Bar · Lock Toolbars · Language.

Tools: Pen (W) · Select (S) · Eraser (E) · Attribute Editing Mode (A) · Proofread (F4) ·
Calculate Combo · BPM Analyze · Create Course · Preference.

Play: Play from Cursor (Space) · Play from Start (Ctrl+Space) · Metronome (toggle) ·
Fix Cursor to Bottom (toggle) · Playback rate (combo, 33019–33021).

UMIGURI: Start sync (named pipe `\\.\pipe\rayof`, launches `UMIGURI.exe --rayof=…`) ·
Choose game directory location….

Extensions: plugin commands (dynamic, id base 8200) · Manage Extensions….

Help: Help Index (F1, opens https://margrete.inonote.jp/) · About.

Pane switching: F6 / Shift+F6 (57680/57681).

## 3. Note palette (Notes toolbar, accelerators)

| Key | Cmd | Tool |
|---|---|---|
| 1 | 32793 | TAP |
| 2 | 32794 | ExTAP (effect editable in attribute mode) |
| 3 | 32795 | FLICK (autoplay fx direction editable) |
| 6 | 32796 | HOLD |
| 4 | 32797 | SLIDE; a click on a SLIDE adds a control point |
| 5 | 32798 | SLIDE; a click on a SLIDE adds a step |
| 7 | 32799 | AIR-UP (32800 UL, 32801 UR) |
| 8 | 32802 | AIR-DOWN (32803 DL, 32805 DR) |
| 9 | 32806 | AIR-HOLD |
| T | 32807 | AIR-SLIDE |
| Y | 32808 | AIR-SLIDE control |
| U | 32809 | AIR-CRUSH |
| I | 32810 | AIR-CRUSH control |
| 0 | 32811 | DAMAGE |
| – | 33027/33028 | Click sound note |

## 4. Attribute editing popups (menu 509)

`[AIR]` direction UC/UL/UR/DC/DL/DR + invert colour · `[EXT]` background fx U/D/C/L/R/RotCCW/RotCW/InOut
+ translate TAP/ExTAP/FLICK/DAMAGE · `[FLK]` autoplay fx Auto/L/R + translate · `[HAS_NOTE]` ·
`[ATB]` (AIR-HOLD/SLIDE/CRUSH end) Has note/Head only/No note/AIR-CRUSH interval, axis X/Y/Z,
line colour (16 colours incl. transparent) · `[AIR_STR]` invert · `[SLD]` step/control ·
`[TAP]`/`[DMG]` translate · `[SLD_BGN]` colour · `[NONE]`.

## 5. Dialogs (Margrete-owned)

About (100) · Basic Info property grid (106) · BPM (316) · Time signature (317) · Scroll speed (318) ·
Snap grid interval (319, n/d combos) · Comments (320) · Scale time (329) · Preferences: General (330),
Play (331) · Proofread (336) · Convert chart to image (496) · Create Course (500) + random-by-level (581),
random-from-selected (583), Modifier (584) · Script SLIDE (514) · Note speed (515) · Bookmarks (535/536) ·
Slider (546, value+trackbar, used for playback rate) · UMIGURI SYNC (551) · Manage extensions (570) ·
AIR-CRUSH interval (571) · Curved scroll speed (585, easing template + Bezier A/B + division).

Curve templates: InSine OutSine InOutSine InCubic OutCubic InOutCubic InQuint OutQuint InOutQuint
InCirc OutCirc InOutCirc.

## 6. Chart properties (Basic Info grid; strings 428–593)

Song: Song ID, Title, Title reading, Artist, Genre, Designer. Chart: Difficulty
(BASIC/ADVANCED/EXPERT/MASTER/WORLD'S END/ULTIMA), WE attribute, Play level, Chart constant,
Base timeline, Tutorial, Click SE, blank bar before first measure, Join ExTAP to SLIDE/HOLD BEGIN,
Wait until end of BGM, extended field (48 lanes). BGM: filename, offset, preview start/end.
Display: jacket, background image/video, BG sync, BG 3D scene ID, field background, field 3D scene,
field divider colour. Copyright and License: download URL, copyright, license, license URL.

## 7. Preferences (persisted keys, section `Settings`)

`ConfVersion LockToolbars PlaybackRate MRUFiles PrettyUgc EnableAntialias GhostNote ForceFixedJudgment
ConvertNextChart DefaultNotesDesigner UmiguriAppDir PlayVolumeBGM PlayVolumeNote PlayVolumeMet
PlayHighPerformance PlayHighResTimer LastProofreadItems LastProofreadTemplateIndex Plugins
DontShowMeThisDialogAgain lang`.

## 8. Proofread regulations (strings 394–423, 495–507, 574–593)

Templates: NEW, STAR, AIR, 1st gen, AMZN+/CRSTL/CRSTL+/PRDS/PRDS LOST, STAR+/AMZN, LMNS, Custom.
Checks: strict widths (several sets), overlapping TAP-family, straight SLIDE, Ikasu SLIDE, AIR-* without
AIR, awesome ExTAP, new awesome ExTAP, non-up AIR, inverted AIR, insufficient AIR placement,
AIR-CRUSH begin required, defective ExSLIDE/ExHOLD, invalid long-note step timing, notes outside field,
ULTIMA unsupported. Results list: Beat / Type / X / Width / Problem.

## 9. Files

| Format | Direction | Evidence |
|---|---|---|
| `.mgxc` | open/save (native) | binary `MGXC` container (`meta`/`evnt`/`dat2`); open also accepts the `MGCF0` text variant (`BEGIN META/HEADER/NOTES`), see `docs/formats.md` §1–2 |
| `.ugc` | export, import | `@VER 9` header commands, `bar'tick:` note lines, optional pretty printing |
| `.sus` | import | Seaurchin `#KEY value` / `#mmmcc:data` |
| `.ugr` | export (course) | UMIGURI course rule file |
| `.png` | export (chart image) | Convert to image |
| Audio | BGM wav/mp3/ogg/m4a (the port adds flac, see the checklist's Deviations); SE `data/tap.wav`, metronome `data/met2.wav` | BASS |
| Lua | `scripts/slide/*.lua` with `--!mgscr-begin` header (`--title`, `--variable,<kind>,<name>,<label>,min,max,default`) and `g_Elements` output | Lua 5.3 |
| Plugins | `plugins/*.dll` + `.ini` (`title/desc/dev` per language) | Windows-only ABI — see parity notes |
