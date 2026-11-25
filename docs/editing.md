# Edit commands

What each Edit and Transform command in Margrete 1.9.3 does to the chart, from the decompiled
handlers (`research/out/decomp_edit_*.c`, regeneration commands in `research/README.md`). The Rust
implementation is the `margrete-edit` crate; each section names its function.

Terms: a *root* is a note with no parent (a TAP, the begin of a HOLD, SLIDE or AIR-CRUSH, …).
Its *children* are the points of a long note and the AIRs placed on it (see `Note` in
`margrete-model`). The *cursor* is the tick of the timeline cursor.

## Dispatch

`FUN_1400e0ac0` handles the commands below. It collects the selected roots (selected notes
whose parent is gone or absent) and the selection span from `FUN_140010320`: the smallest and
largest tick of any selected object. A note counts at its own tick only, so a long note's span
includes its later points only when they are selected too. A time signature counts at the tick
its bar starts.

With nothing selected, only Split SLIDE (`0x8050`), Convert AIR-SLIDE to SLIDE (`0x80ff`) and
Split AIR-CRUSH (`0x811d`) run, at the cursor. With a selection, `0x80ff` does nothing.

## Undo and redo — `History`

Every edit runs in an undo transaction. A transaction that recorded nothing adds no step and
keeps the redo list. Committing a step drops the redo list and the oldest step past 2047
(`0x7ff`, set at `0x1400d383c`). Margrete stores per-object before/after records; the port
stores the changed run of roots plus the events and properties when they changed, which
restores the same states.

## Saving and the title — `History::is_modified`, `Shell`

Decompiles: `research/out/decomp_doc_*.c`, `decomp_frame_title.c`, `decomp_view_cursor_restore.c`
and `decomp_import_*.c` (commands in `research/README.md`).

- **Modified.** Each committed step gets the next number, starting at 1 (`FUN_1400f02d0`).
  Saving remembers the number of the step the chart is at, or 0 below the first
  (`FUN_1400f0690`). The document is modified when steps exist and that number differs from
  the current one (`FUN_1400f0770`). So undoing back to the saved step clears the mark, and a
  new chart, or one just opened, is never modified. A second flag keeps the document modified
  until the next save (`History::mark_modified`). Setting or deleting a bookmark sets it
  instead of recording a step (`FUN_1400ca5b0`, `FUN_1400ca710`), so bookmark edits cannot be
  undone, and undo and redo leave the bookmarks as they are. The failure paths of Flip
  Horizontally and `FUN_1400d0090` set it too; the port has neither.
- **Title** (`FUN_1400e89a0`): `NAME - Margrete 1.9.3`, or `NAME * - Margrete 1.9.3` while
  modified. `NAME` is the file name, or `Untitled` (MFC string 61443) before the first save.
- **Cursor.** `Serialize` stores the cursor's tick under `CTCK`, and the view's
  `OnInitialUpdate` (`FUN_1400dc440`) moves the cursor there when a chart opens.
- **Save** (Ctrl+S) writes to the chart's file. It acts as Save As when the chart has no file
  yet, or when the file is missing or read-only (MFC `DoFileSave`). Saving writes even when
  nothing changed.
- **Save As** asks for a path, suggesting `NAME.mgxc`, and adds `.mgxc` when the name has no
  extension (MFC `DoSave`). The chart then takes that path. A failed write shows "Failed to
  save document." (61698).
- **Asking to save.** New, Open, Import, Exit and closing the window ask "Save changes to
  NAME?" with Yes, No and Cancel while the chart is modified (MFC `SaveModified`). Yes saves
  as above, and a cancelled or failed save cancels the command. Open asks for the file first;
  choosing the chart's own file does nothing.
- **New** (`OnNewDocument`, `FUN_1400c3680`; `Chart::new_default` and the app's `new_chart`)
  makes a chart titled "Untitled" (string 351) with `xver` 1, a 4/4 time signature at bar 0,
  120 BPM and a scroll speed of 1.0 on the main timeline at tick 0. The song id is "MGC" and
  the 16 bytes of a new GUID as upper-case hex. The timeline combo goes back to TIL 0. The
  designer comes from the `DefaultNotesDesigner` preference (see Preferences below).
- **Import** (`FUN_1400bfba0`) reads a `.ugc` or `.sus` chart into a new untitled document,
  so Save asks for a path. After an import, and after every Open (`OnDocumentEvent`,
  `FUN_1400c4310`, event 1), Margrete asks whether to turn off compatibility mode
  (`FUN_1400d3270`: strings 565, 566 and 524, shown when `xver` is not 1). Yes sets `xver` to 1
  without an undo step. With the check box, the answer is stored in the `ConvertNextChart`
  preference (1 = always convert, 2 = never) and the question is not shown again. The port asks
  the same question (`margrete_app::shell::compat_dialog`, look in `docs/rendering.md` §8) and
  keeps the answer in the same preference. Margrete takes 0 as "ask", 1 as "convert" and any
  other value as "leave the chart alone".

The port writes the file under a temporary name next to the target, flushes it and renames it
over the old file. Margrete writes in place through MFC's `CFile`. A failed save leaves the
old file whole, and the new file gets the default mode for new files, not the old file's mode.

## New window — `margrete_app::command_line`

Decompiles: `research/out/decomp_new_window.c` and `decomp_command_line_info.c` (commands in
`research/README.md`).

- **File > New window** (`FUN_1400ea590`, command 33024) starts the program again with
  `/windowPosLeft=X /windowPosTop=Y`. The position is the window's rectangle moved 15 pixels
  right and down, then moved back left and up as far as needed to keep its right and bottom
  edges in the monitor's work area. Margrete runs `ShellExecuteW` and ignores a failure; the
  port prints the error to stderr.
- **Command line** (`CMargreteCommandLineInfo::ParseParam`, `FUN_1400bcac0`). A flag whose
  text starts with `windowPosLeft=` or `windowPosTop=`, in any case, gives the value read with
  `_wtoi`. When both are given, startup (`FUN_1400bd390`) moves the window there with
  `SetWindowPos` without changing its size. The first argument that is not a flag is the chart
  to open. Windows paths never start with `/`, so the port takes an argument starting with `/`
  that is not a position flag as a path.

Differences:

- The port has no monitor work area (gpui gives only the display's bounds), so it keeps the
  new window inside the whole display.
- The position is passed to gpui, but the window system decides. gpui's X11 backend sets no
  position hint, so KWin places the window itself: in the headless KWin, a window started with
  `/windowPosLeft=100 /windowPosTop=50` opened centered at (320, 154). Wayland never lets a
  client choose its position. File > New window did start a second process there, which KWin
  placed at (360, 177).

## Preferences — `margrete_app::settings`

Margrete reads its preferences once, in `InitInstance` (`FUN_1400bd390` calls `FUN_1400bf290`
right after `SetRegistryKey(L"inonote")`), from `HKCU\Software\inonote\Margrete2_<lang>`, the
language coming from `[app] lang` of the `conf` file in its data folder (`%APPDATA%\inonote\Margrete`,
or `config` next to the program; default `ja_JP`). It writes them back only when the main
window closes (`FUN_1400be0b0`, the frame's `SaveState`), so a crash loses the changes of the
session. The keys of `Settings`, with the value read when a key is missing:

| Key | Default | Use |
|---|---|---|
| `ConfVersion` | 0 | Always written as 1. When 0, the main window starts with the default toolbar layout (`FUN_1400e8410`). |
| `LockToolbars` | 0 | Toolbars cannot be moved. |
| `PlaybackRate` | 0 | Position of the play speed control (`FUN_1400ea200` writes it, `FUN_1400e1640` reads it when playing). |
| `MRUFiles` | 10 | Length of File > Open Recent, 1 to 16 in the Preferences dialog. Read once at start. |
| `PrettyUgc` | 0 | Pretty-printed `.ugc` export. |
| `EnableAntialias` | 1 | |
| `GhostNote` | 0 | |
| `ForceFixedJudgment` | 1 | |
| `ConvertNextChart` | 0 | The compatibility question's remembered answer (Import above). |
| `DefaultNotesDesigner` | "" | Designer of a new chart. |
| `UmiguriAppDir` | "" | Folder of UMIGURI. |
| `PlayVolumeBGM`, `PlayVolumeNote`, `PlayVolumeMet` | 10 | Playback volumes. |
| `PlayHighPerformance` | 1 | |
| `PlayHighResTimer` | 0 | |
| `LastProofreadItems` | none | Binary value. |
| `LastProofreadTemplateIndex` | 0 | |
| `Plugins` | "" | Enabled plugins, each name followed by `;`; empty names are skipped. |

The recent files are MFC's `CRecentFileList` (`FUN_140167924`): key `Recent File List`,
values `File1`… up to the `MRUFiles` count read at start, shown shortened to 30 characters.
File > Open Recent lists them in place of its placeholder entry (`ID_FILE_MRU_FILE1`), which
stays, disabled, while the list is empty. Each entry is its number and the path, by the file
name alone when the file is in the current folder, shortened by `AfxAbbreviatePath` to 30
characters: the drive and first folder, `\...`, and as many of the last folders as fit, or the
file name alone (`research/wine/shots/orig-open-recent.png`). Opening a chart, Save and Save As put
its file first; an import does not, as the document has no file. An entry whose file cannot be
read leaves the list (`CWinApp::OnOpenRecentFile`). The port does the same
(`settings::recent_file_label`, `Shell::open_recent`) with `/` as the root where Windows has a
drive, so a Linux path keeps one folder more before `/...` (`research/wine/shots/port-open-recent.png`).
It compares paths exactly, where Windows ignores case.

The port keeps the same keys and values in an INI file, `Margrete2_<lang>.ini`, in
`$XDG_CONFIG_HOME/inonote/Margrete` (or `~/.config/inonote/Margrete`, or `config` next to the
program), `<lang>` being the display language's code (Display language below). Each registry
key is a section, numbers are decimal, the binary value is hex. The window
reads the file when it opens and writes it when it goes away or the program quits. A file that
cannot be read leaves the defaults and a message in the status bar; a failed write is reported
on standard error. The port stores every key but uses only `ConvertNextChart`,
`DefaultNotesDesigner`, `MRUFiles` and the recent files (File > Open Recent) so far; the
others wait for the features that use them. The first-run toolbar reset of `ConfVersion` 0
has nothing to reset in the port, whose toolbars do not move.


## Display language — `margrete_app::i18n`

Margrete has two display languages: Japanese, the resources of `Margrete.exe`, and English,
those of `i18n\en_US.dll`. At start (`FUN_1400bd390`) it lists the languages
(`FUN_1400be4a0`): its own `ja_JP` "日本語" first, then the lines of `i18n\lang_list` next to
the program, a UTF-16LE file of `code<TAB>name` lines (the stock one lists `ja_JP` and
`en_US` "English (US)"). Lines without a tab are skipped, codes are compared without case
(a later line replaces an earlier one, and `ja_JP` lines change nothing), and the list stops
at 16 languages. It then reads `[app] lang` of `conf` in its data folder, 31 characters at
most, default `ja_JP`, and keeps it only when it is one of the listed codes, compared with
case; otherwise it uses `ja_JP`. For another code it loads `i18n\<code>.dll` as the resource
module (`FUN_1400bedf0`); when that fails the program's own Japanese resources stay. The
language picks the registry key of the preferences, `Margrete2_<code>`.

View > Language lists the languages as commands 8050 onward (`FUN_1400eb1f0`), the current one
with a bullet (`FUN_1400eac00`). Choosing another one (`FUN_1400eaea0`) writes its code to
`[app] lang` of `conf` (`FUN_1400bf1c0`, `WritePrivateProfileStringW`) and shows "Changed the
display language.\nRestart this app for the changes to take effect", a literal in the code
that is English in either language. Nothing else changes until the next start; choosing the
current language does nothing.

The port does the same (`i18n::init`, called before the preferences are read), except that
its default is English: it always lists `en_US` "English (US)" (after the others when the
`lang_list` lacks it), and uses `en_US` when `conf` names no listed language. The app dir is
the program's folder, or `MARGRETE_APP_DIR` when set. Its texts are tables generated from both resources
(`i18n/resources.rs`, by `research/tools/text_table.py`; the menus by `research/tools/menu_table.py`):
`i18n::string` gives a string table entry, `i18n::dialog` a dialog template's text by its
English text. A language other than `en_US` and `ja_JP` that a `lang_list` adds is listed and
chosen as in the original, but the port has only the two languages' texts and shows Japanese
for it, as Margrete does when the DLL cannot be loaded.

Differences from the original:

- The default language is English, not Japanese, and English is listed without a `lang_list`.
- Message box buttons (OK, Yes, No, Cancel) and the notices' OK are drawn by Windows in the
  system's language; the port keeps them English.
- Japanese text is drawn with the system's fallback font for CJK (Noto Sans CJK here), not
  Yu Gothic UI or MS UI Gothic.
- Texts that are literals in Margrete's code stay English in both languages, as in the
  original: the language notice, "No scripts loaded" and the Script SLIDE error statuses.

## Selection — `Selection`, `ops::select_all`

- **Select All** clears the selection, then adds each root together with all its children when
  the root and every child pass the note filter (`DAT_1404067a8[kind]`). When the event filter
  (`DAT_1404067b5`) is on, it also adds every BPM, TIL, SPDMOD and time signature.
- **Unselect** clears the selection.
- **Select from Head to Cursor Position** (32949), **Select from Cursor Position to Tail** (32950),
  **Delete Selected Child Notes** (32995, Ctrl+Del) and **Delete Selected Events** (32824,
  Shift+Del) do nothing in v1.9.3. Their message-map entries (`ON_COMMAND_EX`, nSig 0x3d, at
  0x140395d00, 0x140395d20, 0x140395d80 and 0x140395da0) route them to the Select handler
  `FUN_1400df380` or the Delete handler `FUN_1400df6c0`. Those handlers act only on Select All
  (0xE12A), Unselect (0x803B) or Delete (0xE120), and return TRUE for any other ID, so routing
  stops there. None of the four is in a menu. The port maps no command to these IDs.
- **Ctrl+click** (`ops::toggle`) and **dragging the selection** (`ops::move_selection`) are
  mouse actions; `docs/rendering.md` §5 "Mouse" describes them.

## Insert — `insert::insert` (`FUN_1400c5250`)

Creates one note, with its end if it begins a long note, and attaches it to a parent where
its kind needs one. It is the document command behind the Pen tool; `docs/rendering.md` §5
"Mouse" (InsertNote) lists its rules together with the click that calls it.

### Script SLIDE — `insert::insert_slide_points` (`FUN_1400e05c0`, `FUN_1400c5a30`)

Insert in the Script SLIDE dialog adds the points of the last run (`docs/formats.md` §6.3) as
one SLIDE at the cursor, on the current timeline, as one undo step. The first point is the
begin, the points between are controls and the last is the end; each note is at the cursor's
tick plus the point's tick, with the point's lane and width and the default height. The new
notes become the selection. With fewer than two points nothing is added; the original
dereferences the null note it gets back and crashes.

### Curved SLIDE — `margrete_app::curved_slide` (`FUN_1400e05c0`, `FUN_1400a09f0`)

Insert > Curved SLIDE (R, `0x805c`) adds a floating object (`FloatingObjectCurvedSlide`,
`FUN_1400e7550`) to the document's list (`+0x200`): begin at the cursor's tick, length 480,
width 4, bend 12 lanes to the right, lane 0, both symmetries off. Nothing in the chart
changes and there is no undo step. A new document or opening a file drops the objects.

Its points come from `scripts/slide/curve.lua` (`FUN_1400a2890`, `FUN_1400a2c80`), with
one Lua state per object, rebuilt whenever a variable changes. The globals are `length`
(absolute), `width`, `xMove` (absolute bend), `xOffset` (`16 - x - width` for a negative
bend, else `x`), `symmetryH`, `symmetryV`, `flipH` (bend < 0) and `flipV` (length < 0); the
ticks of the points count from the lower of the begin and the end. Otherwise the run is that
of a Script SLIDE (`docs/formats.md` §6.3), except that a failure shows nothing.

Two mouse actions follow SelectNote2 and MoveSelection2 (`docs/rendering.md` §5 "Mouse"):

- CurvedSlideHandle (`FUN_1400a0b30`, `FUN_1400a0b50`, `FUN_1400a0c60`) applies on a
  handle, whatever the tool. A symmetry box toggles its variable on the press. A drag of the
  other handles, with the pointer less where in the handle it was pressed, sets:
  - begin: the tick to the snapped tick and the lane to the ceiling of the lane;
  - width: `floor(lane) - x + 1`, at least 1;
  - end: the length to the snapped tick less the begin (0 becomes 1) and the bend to
    `trunc(raw lane + 0.5) - x` within −15 to 15, the raw lane not kept within the field.
- Commit (`FUN_1400a09f0`, `FUN_1400a0a20`) applies to any other press while there are
  objects. In one undo step it turns each object into a SLIDE through its points on the
  edited timeline, as Script SLIDE inserts them, and drops the objects. The selection does
  not change and the press does nothing else.

An object whose script gives fewer than two points adds nothing; Margrete crashes there,
as for Script SLIDE. Without `curve.lua` it has no points and only its handles are drawn.

## Timing events — `events` (`FUN_1400df9f0`)

Insert > BPM Change Event (B, 32852), Scroll Speed Change Event (N, 32856), Note Speed Change
Event (D, 32999) and Time Signature Event (M, 32858) open a dialog filled from the chart at the
cursor; Confirm sets the event at the cursor as one undo step. The dialogs are drawn in
`docs/rendering.md` §8.

| Command | Dialog | Prefill | Setter |
|---|---|---|---|
| BPM | 316 `CDialogInsertBPMEvent` | `bpm_at`: last change at or before the cursor, else 120 | `set_bpm` (`FUN_1400c7d40`) |
| Scroll speed | 318 `CDialogInsertTimelineSpeedEvent` | `scroll_speed_at`: same, on the current timeline only, else 1 | `set_scroll_speed` (`FUN_1400c8780`) |
| Note speed | 515 `CDialogInsertNoteSpeedEvent` | `note_speed_at`, else 1 | `set_note_speed` (`FUN_1400c8b40`) |
| Time signature | 317 `CDialogInsertBeatEvent` | always 4/4 | `set_time_signature` (`FUN_1400c80f0`) at `Events::bar_at(cursor)` (`FUN_140048d30`) |

Each setter changes the event already at that tick (for scroll speed: that tick and timeline;
for time signature: that bar), else adds one. Only a new BPM change is raised to at least 1
(`DAT_140398678`); an existing one takes the value as entered.

**Value dialogs** (316, 318, 515; `OnOK` `FUN_14003ac50` and `FUN_14003d0c0`). Every character
of the text must be a digit or `.`, and for the two speeds also `-`; otherwise the warning
string 0x1a8 "Enter a real number." appears and the dialog stays open. The text is read with
`atof`, so "1.2.3" is 1.2 and "." or "-" is 0, then clamped to at most 1e7 (`DAT_140398778`)
and at least 0 for BPM or -1e7 (`DAT_140398848`) for the speeds, and stored as a `float`.
`OnInitDialog` shows the value with `%.2f` and sets the up-down's range to 1..1000 for BPM and
-1024..1024 for the speeds; its position is the value truncated to an integer. Each up-down step
replaces the text with the new integer.

**Time signature dialog** (317, `OnOK` `FUN_14003a110`). Both combos are editable and read with
`_wtoi`; if either is below 1, the warning string 0x1a9 "Value must be greater than or equal
to 1." appears and the dialog stays open. The numerator list is 1–16 and the denominator list
1, 2, 3, 4, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 384, 480 (`OnInitDialog` `FUN_140039f00`).

**Shifting later time signatures.** When a time signature follows the changed bar, the `gap`
bars of the old fraction up to it become `ceil(gap × old / new)` bars of the new one, and every
later time signature moves by the difference. Notes and other events stay where they are. With
no time signature before the bar the old fraction is 0, so the later ones move onto the bar
(Margrete does the same).

**Breaking marker** (Insert > Breaking Marker, 32956, `FUN_1400c9f00`). No dialog: the
command looks for a marker at the cursor's bar (`Events::bar_at`, as for a time signature) and
removes it if there is one, otherwise adds one (`UndoActionEventDelete` or
`UndoActionEventInsert`). Either way it is one undo step. A marker holds a bar index, not a
tick (`docs/formats.md` §1.4); the view draws it on that bar (`docs/rendering.md` §4).

**Bookmarks** (Insert > Insert Bookmark at Cursor Position, 33010, `FUN_1400e2090`; Insert >
Edit Bookmarks..., 33011, `FUN_1400e2740`; neither has an accelerator). Insert opens dialog 536
at the cursor with the name `#N | POSITION (SECONDS s)` (N is the number of bookmarks plus one,
the seconds have six decimals; `events::new_bookmark_name`) and white. Confirm gives the
bookmark a new id (`docs/formats.md` §1.4) and sets it (`events::set_bookmark`, `FUN_1400ca5b0`):
a bookmark with the same id and tick is replaced in place; otherwise the old one, if any, is
removed and the bookmark goes in after the last one at or before its tick, so the list stays
sorted. Delete (`events::delete_bookmark`, `FUN_1400ca710`)
removes it by id. Neither records an undo step; both keep the chart modified until the next save
(`History::mark_modified`), and undo and redo leave bookmarks alone.

The Edit Bookmarks list (dialog 535) keeps its selection by index, as Margrete's owner-data list
does. Choosing a row moves the cursor to the bookmark and scrolls the view, putting the tick one
bottom margin above the bottom edge, only when the tick is off screen or within that margin of
either edge (`FUN_1400e2d10`). After a delete the same index stays
selected; when it is past the end the last row is selected, and when the list is empty nothing
is. Margrete also moves the play position to the bookmark; the port has no playback, so it does
not.

**Reference images** (Insert > Reference Image, 33041, `FUN_1400df9f0` case `0x8111`). A file
dialog with the filter `Images|*.bmp;*.jpg;*.jpeg;*.gif;*.png;*.tif;*.tiff` picks the file, and
the image is added at the cursor with a length of `0x780` ticks
(`events::add_reference_image`). The view moves, resizes and erases images with the Pen and
the Eraser (`docs/rendering.md` §5, Mouse; `events::move_reference_image`,
`events::resize_reference_image`, `events::delete_reference_image`). Margrete changes its image
list directly in all four cases, so none of them records an undo step or marks the chart
modified. Undo and redo leave images alone, and closing after only an image change does not ask
to save. The port does the same. GPUI's file prompt has no type filter, so any file can be
chosen; one that cannot be decoded is kept and not drawn, as in Margrete. A path that is not
UTF-8 is refused with a message in the status bar, because the model stores paths as text.

**Curved scroll speed** (Insert > Curved Scroll Speed Change Event, 33058, no accelerator;
`FUN_1400df9f0` case `0x8122`; `curve`). Dialog 585 shapes the speed over one 4/4 bar
(1920 ticks, `DAT_140398750`) with a cubic Bézier curve from (0, 0) through the control points
A and B to (1, 1). X is the time and Y blends the begin value into the end value. It opens with
begin 1, A (0.42, 0), B (0.58, 1), end 0 and division 10 (`FUN_14003add0`). Insert
(`FUN_14003c200`) samples the curve with de Casteljau (`FUN_140008fe0`, each step
`t·next + (1 − t)·current`) at `t = i / (division + 1)` for i = 0..=division + 1. Each sample
gives the offset `(int)(x × 1920)`, truncated, and the speed `(1 − y) × begin + y × end`. The
command clears the selection and then, as one undo step, sets each change at the cursor plus its
offset on the view's timeline with `set_scroll_speed` and selects it. Samples that truncate to
the same tick keep the last speed and are selected once. Out-of-range points are kept: a
dragged control point outside the unit square, or one typed in, can give offsets before the
cursor or past the bar and speeds beyond begin and end, as in Margrete.

Every edit field is read again when any of them changes (`EN_CHANGE`, `FUN_14003c6a0`): the
values with `_wtof` and the division with `_wtoi`, clamped to 1..30 while its text stays as
typed. The Template list (`FUN_14003c870`) holds an empty entry and 12 easings from the table at
`0x1403f2820`. Choosing an easing sets A and B; choosing the empty entry changes nothing. The
dialog itself is described in `docs/rendering.md` §8.

Deviations: Margrete appends a new event to the end of its list and sorts only when a chart is
loaded; the port inserts it in order, as the model's time computations need sorted lists.
Whether Margrete's statically linked C runtime rounds an exact `%.2f` tie (0.125) to even, as
the port does, was not checked.

## Move one note — `adjust::move_note` (`FUN_1400c48d0`)

The document command behind a drag with the Pen tool (MoveNote and ResizeNote in
`docs/rendering.md` §5 "Mouse"). It takes a new lane, tick, width and height, each optional
(`0xff000000` means "keep"), and a flag telling whether the notes below follow. An AIR is
refused. The differences to the current values are then cut down one by one:

1. TAP, ExTAP, FLICK, DAMAGE, HOLD and SLIDE keep their height. A HOLD or AIR-HOLD note
   that is not a begin keeps lane, width and height. The begin of an AIR-HOLD or AIR-SLIDE
   keeps tick, lane and width.
2. A point of a long note that has a parent keeps its tick unless the new one is free: an
   end must come after the parent and after the second to last child of the parent (after
   the parent alone if there is only one child); any other point must lie strictly between
   the parent and its last child and on no tick a child already has.
3. Lane, width and height are kept together unless the note stays inside the field, 1 to
   16 lanes wide, and (AIR-HOLD, AIR-SLIDE, AIR-CRUSH) at a height of 0 to 360.
4. With the flag, lane, width and height are also kept unless `FUN_1400c4ef0` passes. It
   walks every note below (recursively) and applies the test of step 3 to each child so no
   descendant can be pushed outside the field or out of its width/height range. Without the
   flag, the tick is kept unless every note below comes after the new tick (`FUN_1400c4ff0`).

What is left is applied to the note and, with the flag, to every note below it
(`FUN_1400c5060`). The children of the parent are then sorted by tick again
(`FUN_14004d120`); the port sorts stably and returns the new place of the note.

`History::commit` records the difference between a kept copy of the chart and the current
one, so that the many calls of one drag undo as one step.

## Delete — `ops::delete` (`FUN_1400c5f30`)

- Selected events are removed from their lists. No guard for the event at tick 0 was found.
- A note that is not an end is removed with all its children. Neighbouring points are not
  relinked.
- An end (`long_attr` 5 or 6) is removed only when its parent has at least two children. The
  point before it becomes the end (`long_attr` 5). When the parent is an AIR-CRUSH and that
  point is a step, Margrete also re-interpolates its x and width between the anchors; the port
  does not (see the parity checklist).

### Eraser click — `ops::erase` (`FUN_1400aaa00`)

A click of the Eraser deletes the note under the pointer with the same command. The end of an
AIR-HOLD or AIR-SLIDE whose begin has no other point is replaced by its begin first, so the
whole long note goes; the only end of a HOLD, SLIDE or AIR-CRUSH stays, as Delete leaves it.

## Move to timeline — `ops::move_to_timeline` (`FUN_1400c7be0`)

Sets `timeline` on each selected note, root or child. Unselected children keep theirs.

## Copy and paste — `clipboard`, `ops::paste`

- **Copy** (`FUN_1400df1c0`, then `FUN_1400ced10`) runs only with a selection. It deep-copies
  the selected roots (`FUN_140047950`) and the selected BPM, TIL and SPDMOD events, skips
  selected children and time signatures, and shifts everything back by the copy origin
  (`FUN_140048200`). The origin is the earlier of the first selected object
  (`FUN_140010320`) and the cursor, so a cursor below the selection keeps its gap on paste.
  When the selection was last built by Ctrl-click (view state `+0x11c`, set by the toggle
  `FUN_1400a5420` and cleared by the drag select `FUN_1400a7ae0` and Select All), the cursor is
  left out. Margrete puts the `MGCF0` text on the clipboard as UTF-16LE under the format
  `Margrete.ChuniChart.mgxc` and shows message 0x182 if that fails.
- **Copy Events** (Ctrl+Shift+C, 32924) has its own map entry but the same handler, which only
  tells Cut (0xE123) apart. It is Copy. **Cut** is Copy then Delete (`FUN_1400df6c0`).
- **Clipboard on Linux (deviation).** GPUI offers only plain text, so the port writes the same
  `MGCF0` text as plain text and Paste reads any text. Text that is not `MGCF0` is ignored, as
  Margrete ignores other formats.
- **Paste** (`FUN_1400cf7a0`; Paste Flipped is `0x803a`) parses the clipboard with the `MGCF0`
  reader and leaves the chart alone if that fails. Everything moves by the cursor. Each root is
  appended to the chart (mirrored first for Paste Flipped) and keeps its stored timeline.
  Events merge into the chart:
  - BPM (`FUN_1400c7d40`): an existing change at the same tick takes the pasted value
    (`FUN_1400c8ef0`); otherwise a new change is inserted with the value raised to at least 1.0
    (`DAT_140398678`).
  - SPDMOD (`FUN_1400c8b40`): the same, without the clamp (`FUN_1400c9480`).
  - TIL (`FUN_1400c8780`): matched by tick on the timeline being edited (`DAT_1404066d4`), and
    inserted on that timeline when there is none.
- The selection is not changed: it keeps naming the same objects, so the port moves the
  indices of selected events past the inserted ones (`Selection::shift_for_inserted`).
  Margrete records one undo step and marks the chart modified when anything was added
  (`FUN_1400df2c0`).
- **Enabled** (update-UI handlers): Copy, Cut, Copy Events and Delete need a selection
  (`FUN_1400dd4e0`); Paste and Paste Flipped need the clipboard format (`FUN_1400dd580`);
  Select All and Unselect need nothing more (`FUN_1400dd430`). All of them are greyed while
  the left button is down in the view with the Pen or Select tool (`+0x138`, set by
  `FUN_1400b07f0`, cleared by `FUN_1400b0b20`) and while view state `+0x30` is set, which
  cases 1 and 2 of the notification handler `FUN_1400dce10` toggle. What sends those is
  untraced; the port has no counterpart and leaves that part out. The port cannot check the
  clipboard format cheaply on every redraw, so Paste stays enabled and does nothing without
  `MGCF0` text.

## Transform — `transform`

- **Flip Horizontally** (`FUN_1400ca3c0`): for each selected root and all its children,
  `x = 16 - width - x`. Directions swap left and right: 5↔6, 7↔8, 9↔10, 11↔12.
- **Flip Vertically** (`FUN_1400ca880`, `FUN_1400caec0`): nothing happens when the span is a
  single tick. A root is skipped when it carries an AIR that heads an AIR-HOLD or AIR-SLIDE, or
  when it is a long note (kinds 5, 6, 8, 9, 10, 12; mask `0x1760`) with an AIR on its begin or
  on its end. Otherwise every tick becomes `max - tick + min`, children first. A long-note begin
  then swaps tick, x, width, height and timeline with its last child, and the children are
  sorted by tick. Events do not move.
- **Scale** (`0x8052`, dialog `0x149`, default 1.0): every tick in each selected root becomes
  `(int)((float)(tick - pivot) * factor + (float)pivot)`, where the pivot is the span start.
  Single precision, truncated, not clamped. Events do not move. Margrete calls `FUN_1400ad7d0`
  afterwards; what it does is not known.

## SLIDE — `long`

- **Merge SLIDE (Step / Control)** (`FUN_1400cb2b0`, `0x804d` / `0x804e`): the candidates are
  the selected slide begins that have children. Repeat until nothing changes: when a candidate's
  end has no children and another candidate starts at the same tick, x, width and timeline as
  that end, the other candidate's begin is deleted, the end becomes a step (2) or control (3),
  and the other candidate's points are appended in order.
- **Split SLIDE** (`FUN_1400cbaf0`, `0x8050`): for each slide begin with children, the first
  child at the cursor that is not the last becomes the end, and a new slide begin with that
  child's tick, x, width, height and timeline takes the remaining points. Nothing is
  interpolated.
- **Convert SLIDE to AIR-SLIDE** (`FUN_1400cc4f0`, `0x80ad`): for each selected note with an
  AIR (a TAP, ExTAP, FLICK, DAMAGE or AIR uses its first AIR; a HOLD or SLIDE the first AIR on
  its end) that does not head an AIR-HOLD or AIR-SLIDE, the first selected slide that starts
  at the AIR's tick, x, width and timeline and has no AIR on its end is moved under the AIR. It
  and its points become AIR-SLIDE (kind 9) and curve controls become controls. The AIR's
  direction becomes up. One slide per AIR.
- **Convert AIR-SLIDE to SLIDE** (`FUN_1400cce30`, `0x80ff`): for each root, the AIR-SLIDE at
  the cursor on its AIR (found as above, ground notes only) leaves the AIR, which stays, and
  becomes a slide. Its points become slides with `ex_attr` 0; the head keeps its `ex_attr`.

## AIR-CRUSH — `long`

- **Merge AIR-CRUSH** (`FUN_1400cd680`, `0x80b4`): as Merge SLIDE on AIR-CRUSH begins, with
  three differences: the height must match too, the joint is always a control point, and the
  end may have children. The children are sorted by tick afterwards. The first note keeps its
  interval and colour.
- **Split AIR-CRUSH** (`FUN_1400cdf50`, `0x811d`): as Split SLIDE; the new AIR-CRUSH keeps the
  interval and colour (`crush_interval`, `variation`) of the one it was split from.

## Attribute Editing Mode — `attributes` (`FUN_1400e2a10`, `FUN_1400e4090`, menu 509)

With the Attribute Editing Mode tool (`0x8045`, A), a left click on a note opens one of menu
509's eleven popups at the pointer (`Popup::of`): TAP, ExTAP, FLICK, DAMAGE, AIR, AIR heading an
AIR-HOLD or AIR-SLIDE, the end of an AIR-HOLD, AIR-SLIDE or AIR-CRUSH, an AIR-CRUSH begin, a
SLIDE or AIR-SLIDE step or control point, a SLIDE begin, and "There are no changeable
attributes" for the rest. The click neither changes nor clears the selection.

- **Targets** (`targets`): every selected note when the clicked note is selected, otherwise the
  clicked note alone. Each entry changes only the targets it is meant for, such as notes of the
  clicked note's kind, AIR that do not head a string, or AIR-CRUSH begins.
- **Marks** (`marks`): the current value of each group is radio-checked (direction, Translate
  kind, Has Note / No Note, Step / Control, judgement, axis, line color) and Invert is checked.
  Margrete draws radio and plain checks alike, as the menu bar's check. A checked entry with an
  image (the line colors, whose swatches come from the edit toolbar's images, resource 326)
  shows only its image, without the menu bar's box (measured under Wine).
- **Entries** (`apply`): every entry is one undo step. Translate changes the kind;
  the direction entries set the direction (ids of the AIR range without an entry give Up);
  Invert toggles it from the clicked note's state; Has Note / No Note set an AIR-HOLD or
  AIR-SLIDE end to 5 or 6, and give an AIR-CRUSH the snap interval, 0 (begin) or head-only
  `0x7fffffff` (end, through its begin); Step / Control set the long attribute; the axis sets
  `ex_attr` 0, 4 or 5; a line color sets `variation` to the id less 32965; a SLIDE begin's
  Sky or Transparent sets its color.
- **AIR-CRUSH interval** (8003) opens dialog 571 (below) on the clicked note's interval;
  Confirm gives it to every AIR-CRUSH begin among the targets in one undo step.

### AIR-CRUSH interval dialog 571 — `shell::snap_dialog` (`FUN_140004ed0`, `FUN_140004e70`, `FUN_140005220`)

Three radios and the fraction combos of the Snap dialog (numerator 1–16, denominator list of
dialog 319). On opening, `0x7fffffff` checks Head only and 0 checks No puts, both showing the
snap; any other value checks Custom. The value is reduced over 1920 by Euclid, and a whole or
half note is shown in quarters; a denominator not in the list leaves the denominator empty.
The combos are enabled only while Custom is checked. Confirm gives num × 1920 / den for
Custom, `0x7fffffff` for Head only and 0 for No puts.

Deviations: a denominator of 0 (empty or non-numeric) changes nothing, where Margrete divides by
zero and crashes; a value of 0 shows numerator 0, where Margrete leaves it uninitialized; the
radios are not reached with the arrow keys, and Space on a radio does nothing.

## Playback — `margrete-audio`, `shell::playback`

The play commands (`FUN_1400e1640`):

- **Play from Cursor Position** (32775, Space) and the **Play at Speed** button (33020): while
  a chart is playing they stop it and scroll back to the cursor when it is near an edge of the
  view (notification 6). Otherwise they play from the cursor, at normal speed for 32775 and at
  `PlaybackRate` percent for 33020.
- **Play from Start** (32831, Ctrl+Space) stops any playback and plays from tick 0 at normal
  speed.
- A chart that was never saved still plays, without music. First it gets a notice (strings 526
  and 525, shown by `FUN_1400c0360`) unless its check box was ticked before, which Margrete
  keeps as `Workspace\DontShowMeThisDialogAgain\{2C5E29DA-E20F-4E21-AC44-61FC29AEFB6A}=1`.
  However the notice is closed (OK, the close button, Enter, Esc), the box is read and
  playback starts.
- **Metronome** (32899) and **Fix Cursor to Bottom** (32940) are switches, off at start and
  not saved.

Starting (`FUN_1400d18f0`, `FUN_14000a830`) builds the cue list (`Schedule`): a tap sound per
note, a combo step per judged point (`docs/combo.md`), the tempos, the beats and the start of
the music, the file named in the chart next to the chart's file. A 16 ms timer (`FUN_14000b470`,
`Session`) reads the clock, scaled by the speed, fires the cues that came due and tells the
view what to do:

- notification 3, redraw: the play line moves to the tick of the time. With Fix Cursor to
  Bottom the view scrolls to keep it half a bottom margin above the bottom; otherwise, when the
  line is within a margin of an edge, the view jumps to put it a margin above the bottom. With
  `PlayHighPerformance` this happens every 32 ms at most.
- notification 5: the status bar shows `COMBO n`, `BPM x.xx` and `bar : beat` (both from 1).
- the end (a second after the last cue, or the end of the music if later): playback stops and
  the view scrolls back to the cursor as for notification 6 (notification 7).

While playing, the view draws the play line instead of the cursor and no control points,
Delete, Cut and Copy are greyed, and the pointer over the view shows that it takes no action.

The play speed control (`CMargreteToolbarSliderButton`, range 50 to 150) shows `PlaybackRate`,
or 100 when the value is outside the range; dragging its thumb sets `PlaybackRate`
(`FUN_1400ea200`).

Differences in the port:

- The sound output opens on the first playback (or when auditioning Note SE / Metronome in
  Preferences), not when the program starts, so that a window that never plays does not hold the
  device. Without an output device the chart plays silently.
- When `data/tap.wav` or `data/met2.wav` is not present under the program directory, `Engine`
  falls back to built-in synthesized PCM hitsound and metronome (downbeat-accented woodblock)
  voices so hitsounds and metronome work out of the box without external assets.
- Playback volume 10/10 maps to a 0.35 linear gain ceiling (~-9 dB) instead of 0 dBFS, and the
  Play toolbar includes an in-app `Vol` slider (0–10; clicking `Vol` opens Tools > Preference on
  the Play tab for BGM, Note SE, and Metronome levels).
- `File > Import Music...` picks an audio file, stores its path in `ChartMeta::bgm_file`
  (relative to the chart directory when inside it, absolute otherwise so playback and waveform
  work before saving), reloads the waveform, and auto-fills Title, Title (Reading), Artist,
  Genre, Basic BPM (plus an untouched default 120 BPM tick-0 event), Copyright, License, and
  Comment from MusicBrainz Picard / audio metadata tags (`margrete_audio::read_tags`). Chart
  Property (`P`) also provides a `Scan Metadata` button to manually scan or refresh tags from
  the configured BGM file (or pick an audio file if none is set).
- Sounds go through rodio, not BASS: the music formats are those rodio decodes, and a music
  position it cannot seek to plays from the start.
- An AIR-CRUSH with a negative interval would loop forever in Margrete; the port sounds nothing
  for it, as for an interval of 0. A speed of 0 is outside the control's range and cannot be
  set.
- Which mouse actions of the view stay usable while playing is not known; the port keeps only
  the scroll bar.
- Clicks on the speed control's track and its drop-down button (dialog 546) are not ported.
- The notice's warning icon is drawn after Wine's (the original uses the system's icon), and
  its text is in Inter.
