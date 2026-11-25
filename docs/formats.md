# Margrete 1.9.3 — File Formats

Every statement here is traceable to a decompiled function in `research/out/` (see `research/README.md` for
how to regenerate those dumps). "Confirmed" means it was read from the original binary;
"cross-checked" means a third-party implementation agrees. Open questions are listed at the end
of each section rather than guessed silently.

## 1. `.mgxc` — native chart (binary, little-endian)

Writer: `FUN_14005a2c0` (top level), `FUN_14005a4e0` (`meta`), `FUN_14005ba50` (`evnt`), per-note
serializer `FUN_14005c150` (`dat2`). Reader: `FUN_140060b10`. Dump: `research/out/decomp_mgxc_binary.c`.

### 1.1 Container

| Offset | Type | Value |
|---|---|---|
| 0 | `[u8; 4]` | `"MGXC"` (`0x4358474d`) |
| 4 | `i32` | file length − 8 (patched after writing; readers ignore it) |
| 8 | `i32` | format version; the writer emits 4, the reader accepts 1–4 |
| 12 | blocks | `meta`, `evnt`, `dat2` in that order |

Each block is `[u8; 4] tag`, `u32 length`, `length` bytes of payload. The reader also accepts a
legacy `data` block (pre-`dat2` note layout) for old files; it never writes one.

### 1.2 Typed values

`Field`: `i16 type`, `i16 attr`, then a payload depending on `type`.

| Type | Payload |
|---|---|
| 0, 1 | none; the value is `attr` itself (the writer uses 1 for ints in `i16` range) |
| 2 | `i32` |
| 3 | `f64` |
| 4 | `attr` bytes of UTF-8 text |

`WideField` (used by `bmrk` and `rimg`): `i32 type`, `i32 len`, then `len` UTF-8 bytes when
`type == 4`. Readers must accept type 1 and type 2 for every integer field.

### 1.3 `meta` records

Each record is a 4-char tag plus one `Field`. A record whose tag is four NUL bytes is skipped.
Unknown tags are skipped by this reader (assumed to match the original; not yet confirmed).

Write order (`FUN_14005a4e0`), with the text-variant key in brackets:

| # | Tag | Type | Meaning |
|---|---|---|---|
| 1 | `titl` | text | [TITLE] |
| 2 | `sort` | text | [SORT] sort key |
| 3 | `arts` | text | [ARTIST] |
| 4 | `genr` | text | [GENRE] |
| 5 | `dsgn` | text | [DESIGNER] |
| 6 | `diff` | int | [DIFFICULTY] 0 BASIC, 1 ADVANCED, 2 EXPERT, 3 MASTER, 4 WORLD'S END, 5 ULTIMA |
| 7 | `plvl` | text | [PLAYLEVEL] |
| 8 | `weat` | text | [WEATTRIBUTE] |
| 9 | `cnst` | f64 | [CHARTCONST] |
| 10 | `sgid` | text | [SONGID] |
| 11 | `wvfn` | text | [BGM] audio file |
| 12–14 | `wvof`, `wvp0`, `wvp1` | f64 | [BGMOFFSET], [BGMPREVIEW] start/end |
| 15–17 | `jack`, `bgfn`, `bgsc` | text | [JACKET], [BG], [BGSCENE] |
| 18 | `bgsy` | bool | [BGSYNC] |
| 19 | `flcl` | text | [FIELDCOL] |
| 20 | `flcx` | int | field colour index (meaning unconfirmed, preserved) |
| 21–22 | `flbg`, `flsc` | text | [FIELDBG], [FIELDSCENE] |
| 23 | `mtil` | int | [MAINTIL] main timeline |
| 24 | `mbpm` | f64 | [MAINBPM] |
| 25–29 | `ttrl`, `sofs`, `uclk`, `xlng`, `bgmw` | bool | [TUTORIAL], [SOFFSET], [USECLICK], [EXLONG], [BGMWAITEND] |
| 30–35 | `atls`, `atst`, `durl`, `lcpy`, `ltyp`, `lurl` | text | [AUTHOR_LIST], [AUTHOR_SITES], [DLURL], [COPYRIGHT], [LICENSE] type/url |
| 36 | `xver` | int | [EXVER]; 1 is the UMIGURI NEXT format, other values compatibility mode (`FUN_1400d3270`) |
| 37 | `xfld` | bool | extended field (32 lanes) |
| 38 | `cmmt` | text | [COMMENT] |
| 39 | `CTCK` | int | cursor tick when saved; the view moves the cursor there on open (`FUN_1400dc440`) |
| 40 | `LXFN` | text | meaning unknown, preserved |
| 41 | `HSCL` | f64 | AIR height scale; the writer always emits 10.0 (`DAT_1403986d0`) |
| 42 | NUL tag | field type 0, attr 0 (`00 00 00 00`) | terminator. Margrete 1.9.3 drops every block after `meta` when this field is the inline type 1 instead (observed under Wine), so it is not a plain integer field |

Integers use the inline `Field` (type 1) when they fit in `i16`, else type 2. Booleans are
integers 0/1. Text is UTF-8 and limited to 65535 bytes by the 16-bit length.

`HSCL` scales note heights on load: `height = (10.0 / HSCL) × raw`. A file without `HSCL`
(older versions) uses 10, which leaves heights unchanged (inferred: the reader initialises the
scale to the same constant before parsing `meta`).

### 1.4 `evnt` records

Every record is a 4-char tag, its fields, then an `i32` 0 terminator (`FUN_14005ba50`).
The writer emits the kinds in this order:

| Tag | Fields |
|---|---|
| `mbkm` | bar index (0-based) of a breaking marker |
| `bmrk` | `WideField` id (UUID text; Margrete saved the id `1` back as 32 zeros, so it parses the id as a GUID; a new bookmark's id is a new GUID's 16 bytes as 32 upper-case hex digits, `FUN_140004050`), `Field` tick, `WideField` name, `WideField` colour (uppercase hex without padding, e.g. `FF8000`) |
| `rimg` | `Field` tick, `Field` parameter, `WideField` path: reference image (the parameter is the length of the image in ticks, as the hit test `FUN_14001b550` uses it) |
| `beat` | bar, numerator, denominator (the writer skips bars `< 0`) |
| `bpm ` | tick, bpm (`f64`) |
| `til ` | timeline id, tick, speed (`f64`): scroll speed change |
| `smod` | tick, speed (`f64`): note speed change |

### 1.5 `dat2` note records

One flat list in pre-order: every note is followed by its attached notes (see 1.5.1).
Reader `FUN_140060b10` → per-block `FUN_140062390`; writer per note `FUN_14005c150`.
Dump: `research/out/decomp_mgxc_dat2.c`.

```
offset  v4 (current)        v2, v3              v1 (`data` block, 16 bytes)
0       i8 type             i8 type             u8 type
1       i8 long_attr        i8 long_attr        u8 long_attr
2       i8 direction        i8 direction        u8 direction
3       i8 ex_attr          i8 ex_attr          u8 ex_attr
4       u8 variation        u8 variation        u8 variation
5       u8 0                i8 x                u8 x
6       u8 width            u8 width            u8 width
7       i8 x                u8 0                u8 height
8       u16 height          u16 height          i32 tick
10      u16 0               u16 0
12      i32 tick            i32 tick            i32 timeline
16      i32 timeline        i32 timeline
20      i32 crush_interval  (all versions, only when type = AIR-CRUSH and long_attr = begin)
```

- `type`: 1 TAP, 2 ExTAP, 3 FLICK, 4 DAMAGE, 5 HOLD, 6 SLIDE, 7 AIR, 8 AIR-HOLD, 9 AIR-SLIDE,
  10 AIR-CRUSH, 11 CLICK. 12 and 13 are accepted and treated like TAP for tree building, but
  the editor never creates them.
- `long_attr`: 0 none, 1 begin, 2 step, 3 control, 4 curve control, 5 end, 6 end without action.
- `direction`: 0 none, 1 auto, 2 up, 3 down, 4 centre, 5 left, 6 right, 7 up-left, 8 up-right,
  9 down-left, 10 down-right, 11 rotate CCW, 12 rotate CW, 13 in-out, 14 out-in.
- `ex_attr`: 0 none, 1 invert, 2 has note, 3 ExJudge (awesome ExTAP), 4 axis Y, 5 axis Z.
- `crush_interval`: 0 trace-like, `0x7FFFFFFF` head only, otherwise interval in ticks.
- Ticks: 480 per beat, 1920 per 4/4 bar.

Validation and clamping on load:

| Check | v1–3 | v4 |
|---|---|---|
| `type` outside 1–13 or `long_attr` outside 0–6 | load fails | load fails |
| width | clamped to 1–16 | clamped to 1–16 |
| x | clamped to 0 … 16 − width | clamped to −16 … 32 − width |
| height (after `HSCL` scaling) | clamped to 0–12960 | clamped to 0–360 |

The original does not validate `direction` and `ex_attr`. This reader rejects values outside
the ranges above with a descriptive error, because the model stores them as enums. Margrete
never writes such values.

#### 1.5.1 Tree reconstruction

The reader keeps a *current parent* (initially none) and handles each record by type:

| Record | Placement | Becomes current parent |
|---|---|---|
| TAP, ExTAP, FLICK, DAMAGE, CLICK, types 12/13 | new root | yes |
| HOLD/SLIDE begin, AIR-CRUSH begin | new root | yes |
| HOLD/SLIDE end | child of current | yes (an AIR placed on the end attaches to it) |
| HOLD/SLIDE step/control, AIR-CRUSH non-begin | child of current | no |
| AIR | child of current | yes (it heads a following AIR-HOLD/AIR-SLIDE) |
| AIR-HOLD/AIR-SLIDE begin | child of current | yes |
| AIR-HOLD/AIR-SLIDE non-begin | child of current | no |

A child before any root makes the original dereference a null parent; this reader reports
"attached note appears before any parent note" with the byte offset instead.

#### 1.5.2 After loading

When the whole file was read, Margrete stable-sorts the time signatures by bar and the tempo,
scroll-speed and note-speed changes by tick (`FUN_14004a460`, called from `FUN_140060b10`).
Equal positions keep file order. Rust: `margrete_format::mgxc::read` ends with the same sort.

### 1.6 Open questions

- Meaning of `flcx`, `LXFN`, the `rimg` parameter, and the `variation` byte outside
  AIR-CRUSH. They are preserved, so files round-trip without knowing the semantics.
- Signedness of the v1–3 `x` byte (negative values clamp to 0 when read as signed).

## 2. Text chart (`MGCF0`) — File > Open and the clipboard

Reader `FUN_14005cf00`; sections `FUN_14005d670` (META), `FUN_14005ec10` (HEADER),
`FUN_14005f1d0` (NOTES). Implemented in `margrete_format::mgcf` (`decode`, `read`).

### 2.1 Lines and values

- **Encoding:** the Rust reader accepts UTF-16LE (with or without a byte-order mark),
  UTF-16BE with a mark, and UTF-8 (with or without a mark). This set is inferred: Margrete
  stores text as UTF-16, and its own decoding path has not been traced.
- **Signature:** the text must start with `MGCF0`; otherwise the load fails.
- **Lines:** CR and LF both end a line, and empty lines are skipped. Tokens are separated by
  TAB. Empty tokens between tabs are kept, but a single trailing tab adds no token
  (`getline` semantics). Keys are case-sensitive.
- **Numbers:** read like `_wtoi` / `wcstod`, as the longest valid prefix, so garbage reads as 0.
- **Booleans:** true only for exactly `1`, `true`, `y`, `yes`, `enable` or `enabled`
  (`FUN_140003590`).
- **Leniency:** unknown keys, unknown section names and lines with too few tokens are skipped
  silently.

### 2.2 Structure

| Line | Meaning |
|---|---|
| `VERSION n` | Before the first `BEGIN`: the file version (default 0). |
| `FMTVER n` | Before the first `BEGIN`: stored in a field no other format has; ignored by the Rust reader. |
| `BEGIN META` / `HEADER` / `NOTES` | Switches section. |

Every line inside a section first checks the version: if `VERSION` is newer than the reader's
maximum, the load fails at that line. The maximum is assumed to be 3, the version Margrete 1.9.3
writes (`FUN_140056390` emits `VERSION 3`). Whether the reader also accepts newer versions is unconfirmed.

### 2.3 META

| Key | Arguments | Field |
|---|---|---|
| `TITLE` `SORT` `ARTIST` `GENRE` `DESIGNER` `PLAYLEVEL` `WEATTRIBUTE` `SONGID` `BGM` `JACKET` `BG` `BGSCENE` `FIELDCOL` `FIELDBG` `FIELDSCENE` `AUTHOR_LIST` `AUTHOR_SITES` `DLURL` `COPYRIGHT` | text | same-named string |
| `DIFFICULTY` | int | clamped to 0..5 |
| `CHARTCONST` `BGMOFFSET` `MAINBPM` | double | |
| `BGMPREVIEW` | start end | needs both values |
| `BGSYNC` `TUTORIAL` `SOFFSET` `USECLICK` `EXLONG` `BGMWAITEND` | bool | |
| `FIELDCOLINDEX` `MAINTIL` `EXVER` | int | |
| `LICENSE` | type [url] | |
| `COMMENT` | text | appended to the comment, followed by CRLF |
| `BMARKER` | bar index | breaking marker |
| `BKMRK` | uuid tick name colour | Skipped when the uuid does not parse or is all zero. Colour is hex `RRGGBB`. The accepted uuid and colour spellings are inferred. |
| `REFIMG` | tick param path | reference image |

### 2.4 HEADER

| Key | Arguments | Notes |
|---|---|---|
| `BPM` | tick bpm | |
| `BEAT` | bar num den | skipped when bar < 0 |
| `TIL` | timeline tick speed | scroll speed |
| `SPDMOD` | tick speed | note speed |

### 2.5 NOTES

Each line is one note:

| Column | Content |
|---|---|
| 0 | leading `.` × depth, then a type letter |
| 1 | long attribute: `BG` 1, `ST` 2, `LC` 3, `CC` 4, `EN` 5, `EX` 6, anything else 0 |
| 2 | direction: `A` `U` `D` `C` `L` `R` `UL` `UR` `DL` `DR` `RL` `RR` `IO` `OI` → 1–14, anything else 0 |
| 3 | ex attribute: `IV` 1, `AT` 2, `TY` 4, `TZ` 5, anything else 0 |
| 4–6 | tick, x, width |
| 7 | height in AIR units (double). Stored ×10, truncated, and not clamped. |
| 8 | timeline |
| 9 | variation; read when the version is 0 or ≥ 2 |
| 10 | AIR-CRUSH interval, when present |

- **Type letters:** `t` TAP, `e` ExTAP, `f` FLICK, `d` DAMAGE, `h` HOLD, `s` SLIDE, `a` AIR,
  `H` AIR-HOLD, `S` AIR-SLIDE, `C` AIR-CRUSH and `c` CLICK. Lines with any other letter are
  skipped.
- **No ExJudge code:** ex attribute 3 has no text code, so it cannot be expressed in this format.
- **AIR-HOLD to AIR-SLIDE:** an `H` note whose stored height is not 80 (8.0 in the text)
  becomes an AIR-SLIDE.
- **Tree:** the depth is the number of dots.
  - A line deeper than the current chain plus one is skipped.
  - A note at depth *d* becomes the child of the latest note at depth *d − 1*, and later chain
    entries are dropped.
  - A child line before any top-level note fails the load (Margrete would dereference null).
- **Paste-events mode:** Margrete skips NOTES lines when the caller passes a non-zero mode
  flag. The clipboard code (E9) will use this.
- **After loading:** the events are stable-sorted as in §1.5.2, and AIR-HOLD and AIR-SLIDE
  begins without parts are removed at any depth (`FUN_14004aa40`). This applies to File > Open
  and to Paste, which both use this reader.

### 2.6 Writer and clipboard

`ChuniChartMgxcExporter` (`FUN_140056390`, events `FUN_140056510`, notes `FUN_140056750`);
Rust: `margrete_format::mgcf::write`. Margrete only uses it for Copy (`FUN_1400ced10`):

- **Temporary chart:** the selected notes and events are copied into a temporary chart and shifted
  so they are relative to the copy origin. That chart is written into a `std::wstringstream`.
- **Clipboard:** the UTF-16LE text goes on the clipboard without a terminating NUL, under the
  registered format `Margrete.ChuniChart.mgxc`.
- **Output layout:** the lines are `MGCF0`, `VERSION 3`, `FMTVER 1`, `BEGIN HEADER`, every
  `BEAT` (bar ≥ 0 only), every `BPM`, every `TIL` (timeline, tick, speed), every `SPDMOD`,
  `BEGIN NOTES`, and then the note tree in pre-order. Each note line carries depth dots and all
  11 columns. There is no `META` section, and no bookmarks or breaking markers are written.
- **Line ends and numbers:** lines end with LF (`std::endl`). Doubles are written `std::fixed`
  with `setprecision(5)`, as in `8.00000`.
- **Values with no code:** a missing code is written as `N`. A kind with no letter (12, 13) is
  written as `?`, and the reader skips that line. Ex attribute 3 is written as `N`.

### 2.7 Rust deviations

- **Column count:** Margrete checks it only for version 1 (≥ 9 tokens) and version 2
  (≥ 10). For versions 0 and 3 it reads past the end of short lines. The Rust reader requires
  10 tokens for every version except 1.
- **Error positions:** errors report LF-counted line numbers.

## 3. `.ugc` — UMIGURI chart (text, export and import)

Margrete 1.9.3 writes this format from File > Export (Rust: `margrete_format::ugc::write`) and
reads it from File > Import Other Format File (§3.4).
Sources: `research/out/decomp_ugc_writer.c` (`FUN_14007a180` top level), `research/out/decomp_mgxc.c` line 4811
(`FUN_14007a2f0` header),
`research/out/decomp_ugc_writer_notes.c` and `research/out/ugc_writer_notes.asm` (`FUN_14007b6c0` notes),
`research/out/decomp_variation.c` (`FUN_14004b000` colour codes), and `research/out/decomp_edit_workers.c`
(`FUN_140048f50` slide outline cache).

### 3.1 Layout

The stream is set to fixed notation with 5 decimals, so every real number prints as `0.00000`.
Fields are separated by TAB, and lines end in `\n`.

1. `' Created with Margrete v1.9.3-89c5cdc`.
2. Pretty only: `\n\n' Header Section`.
3. Header, in this order:
   - `@VER 9`, `@EXVER`, `@TITLE`, `@SORT`, `@ARTIST`.
   - `@GENRE`, only when non-empty.
   - `@DESIGN`, `@DIFF`, `@LEVEL`.
   - `@WEATTR`, only when `@DIFF` is 4 (WORLD'S END).
   - `@CONST`, `@SONGID`. ¶
   - `@BGM`, `@BGMOFS`, `@BGMPRV <start> <end>`. ¶
   - `@JACKET`.
   - `@BGSCENE` if a scene is set, otherwise `@BGIMG`.
   - `@BGMODE PASSIVE TRUE|FALSE`. It is TRUE when the background is not synchronised.
   - `@FLDCOL`.
   - `@FLDSCENE` if set, otherwise `@FLDIMG`. ¶
   - Seven `@FLAG <name> TRUE|FALSE` lines: `DIFFTTL SOFFSET CLICK EXLONG BGMWCMP HIPRECISION
     EXFIELD`. `HIPRECISION` is always TRUE. ¶
   - `@ATINFO AUTHORS`, `@ATINFO SITES`, `@DLURL`, `@COPYRIGHT`, `@LICENSE <name> <url>`.
   - One `@CMT` per comment line. The comment is split as `getline` does: an empty last line is
     not written. One `\r` or `\n` is then stripped from each end of every line.
   - `@TICKS 480`. ¶
   - `@BEAT <bar> <num> <den>` for each time signature with bar ≥ 0. ¶
   - `@BPM <bar'tick> <bpm>`. ¶
   - `@TIL <timeline> <bar'tick> <speed>`. ¶
   - `@SPDMOD <bar'tick> <speed>`.
   - `@MAINTIL`.
   - `@MAINBPM`, only when > 0.
   - `@ENDHEAD`, then a blank line (always).
4. Pretty only: `\n\n' Notes Section`.
5. Notes.

¶ marks a blank line that is written only in pretty mode. Strings are written unescaped.

`bar'tick` splits an absolute tick at the time signatures. Bars start in 4/4. For each signature
whose start tick is before the position, the start tick advances by
`trunc((bar − previous bar) × 1920 × previous ratio)`. The bar is then
`previous bar + trunc(offset / 1920 / ratio)`, and the tick is `offset mod trunc(ratio × 1920)`.
Tick 0 is always `0'0`.

### 3.2 Notes

The writer walks the note tree depth first, starting with a current timeline of 0. Before each
note, if the note's timeline differs from the current one, it writes `@USETIL <timeline>` and
updates the current timeline. Children are visited after their parent, except the children of
an AIR-CRUSH, which the crush writes itself. In pretty mode a blank line follows each root that has
children.

Heads are written `#<bar'tick>:<body>`. Children are written `#<tick − head tick>><body>`. Codes:

- `X`: lane + 16 in `0-9A-Za-z`. A value outside 0..=61 is written `z`.
- `W`: width as one base-36 digit `0-9A-Z`. A value outside 0..=35, including negatives read
  unsigned, is written `Z`.
- `HH`: a height as two base-36 digits, `h / 36` then `h mod 36`.
- `I`: `I` when the note's extended attribute is *invert*, otherwise `N`.
- `col`: colour code, one base-36 digit (see below).

| Kind | Line |
|---|---|
| TAP | `:tXW` |
| DAMAGE | `:dXW` |
| ExTAP | `:xXW<d>`. `d` is one of `U D C L R A W I O`: up, down, centre, left, right, rotate left, rotate right, in-out, out-in. |
| FLICK | `:fXW<d>`. `d` is `L`, `R`, or `A` (auto) |
| HOLD begin | `:hXW` |
| HOLD end | `><dt>>s`, with no lane |
| AIR | `:aXW<dd>I`. `dd` is one of `UC DC UL UR DL DR`. The line is skipped when the AIR heads an AIR-HOLD or AIR-SLIDE. |
| AIR-HOLD begin | `:HXWI`. `I` comes from the parent AIR. |
| AIR-HOLD step/end | `><dt>>s` |
| AIR-HOLD end without action | `><dt>>c` |
| SLIDE | `:sXW<col>`, then one line per outline point (below) as `>s` for steps and ends, or `>c` for samples and controls, followed by `XW` |
| AIR-SLIDE | `:SXWHHI`, then outline points with `XWHH`. The last point is `>c` when the slide ends without action. |
| AIR-CRUSH | `:CXWHH<col><axis>,<interval>`. `axis` is `Y`, `Z`, or `N`. `interval` is `$` for head-only and otherwise decimal. Then one `>cXWHH` line per child, using the raw points. A child gets `@USETIL` only when the interval is 0. |
| CLICK | `:c` |

Colour codes (`FUN_14004b000`), as variation → code: 1→1, 2→2, 3→3, 4→5, 5→6, 6→9, 7→10, 8→11,
10→12, 11→13, 12→4, 13→7, 14→8, 15→34, 35→35, and anything else → 0.

### 3.3 Slide outline

SLIDE and AIR-SLIDE lines come from the outline cache `FUN_140048f50`, not from the stored
points. Rust: `margrete_model::slide_path`. The outline starts with the head. Then, for each child
that is not a curve control:

1. If curve controls precede the child, the Bézier curve from the previous point through those
   controls to the child is sampled at 1024 steps. Left and right edges are sampled separately.
   Each edge is clamped to 0..=16, or to −16..=32 with the extended field. A sample is kept only
   when both clamped edges are within 0.05 of a whole lane, and when its truncated tick lies
   strictly after the last kept sample and is neither the start tick nor the end tick. Samples
   use the start point's timeline.
2. The child itself is appended. Steps and ends get the step flag (`>s`).

Two passes then thin the samples. The comparison key is the rounded left edge, the rounded right
edge, and round(height / 5).

- Pass 1 drops a sample whose key equals both of its neighbours. The last sample compares with
  the end point, which has unrounded edges and a truncated height.
- Pass 2 drops a sample whose key equals its predecessor's and which lies less than 240 ticks
  after it.

The cache stores lanes ÷ 16 in single precision. The port keeps those conversions so the
rounding matches.

AIR-CRUSH outlines are the head plus the raw children, without the step flag. The writer does not
use the outline for AIR-CRUSH.

### 3.4 Import (File > Import Other Format File)

Rust: `margrete_format::ugc::read`, which returns the chart, whether the file is legacy, and the
upgrades applied to it. The importer is `FUN_14007d5e0`. The open handler `FUN_1400d1150`
(`research/out/decomp_ugc_import_sort.c`) runs the legacy upgrades of §3.5 after it. Module docs in
`crates/margrete-format/src/ugc/read/` name the function behind each step.

- **Text:** the file is converted from UTF-8 to UTF-16. Invalid bytes become U+FFFD, and a
  byte-order mark stays as U+FEFF, so it hides the `@` of the first line. Lines end at LF or
  CR, empty lines are skipped, and a U+FFFF unit ends the file. Field positions count UTF-16
  units.
- **Tokens:** fields split like repeated `std::getline` calls. Empty fields between TABs are
  kept, and a trailing TAB adds none.
- **Header lines** (`@TAG<TAB>value`, `FUN_14007dba0`): tags are case-sensitive. Unknown tags
  and tags with too few values are ignored. An `@CMT` line with no text is skipped, so blank
  comment lines are lost.
- **Note lines by `@VER`:**
  - 0: ignored.
  - 1: one field per value (`FUN_140080230`).
  - 2 and 3: a packed code with base-36 digits (`FUN_140081740`, `FUN_140084280`).
  - 4–8: `#bar'tick:<letter>...` and child lines `#offset>...` (`FUN_140087180`).
  - 9 and later: the same layout with base-62 lanes (`FUN_1400896f0`).
  - Long-note parts of versions 1–3 carry a link ID instead of child lines.
- **After the last line:**
  1. Bar 0 gets a 4/4 signature if it has none.
  2. Events are converted to 1920-tick bars, and notes of versions 1–3 are sorted by tick.
  3. Long-note parts are grouped and AIRs attached.
  4. The roots are copied, and part-less AIR-HOLD and AIR-SLIDE begins are pruned
     (`FUN_14004aa40`).
  5. Unlike `.mgxc` and `MGCF0` loads, the events are not stable-sorted afterwards.
- **Heights:** a line without a height field leaves the note constructor's 80. Stored heights
  are the file's value × 10, or × 1 when `@FLAG HIPRECISION TRUE` is set (version 8 and later).
- **AIR-HOLD heads:** an AIR-HOLD begin is a copy of the AIR it starts on, including its invert
  flag. An export followed by an import therefore does not always give back the same chart.
- **Errors:** inputs that crash Margrete or throw are reported as errors with the line number:
  - a bare `@` or `#` line where a token is needed;
  - an empty position;
  - a field read past the end of its line;
  - a child line before any long note;
  - `@TICKS 0`.

### 3.5 Legacy upgrades

Files before `@VER 8` are *legacy*. After importing one, Margrete runs `FUN_140063ba0` and then
`FUN_140064720`. If either changed something, it shows message 577 ("The chart is fixed due to
extinct notes have been included."). Rust: the `upgrades` of the import, applied by
`margrete_format::ugc::read`. Sources: `research/out/decomp_ugc_import_open.c`, `research/out/crush_fix.asm`
and `research/out/decomp_crush_helpers.c`.

**AIR-CRUSH steps** (`FUN_140063ba0`) apply to each top-level AIR-CRUSH begin with interval 0.

*Judged parts* are steps, plus an end with the "has note" flag. They are *even* when each
judged part lies the same number of ticks after the previous judged part (or the head). Both
flags (head and last part) are cleared. Then:

| Head flag | Last flag | Judged parts | Result |
|---|---|---|---|
| set | set | some, even | interval = the spacing; steps removed |
| set | clear | none | interval = head only |
| clear | clear | none | interval stays 0 |
| clear | set | none | steps removed; a head-only AIR-CRUSH added at the last part |
| any other case | | | split (below), reported (code 21) |

**Split:** each step becomes a separate head-only AIR-CRUSH. Its lane, width and height are
interpolated between the parts before and after it that are not steps. The fraction is
computed in `double` from `float` operands and stored as `float`. The blend is computed in
`double` and stored as `float`. It is then floored (lane), ceiled (width) or rounded half away
from zero (height, `FUN_1402ad884` = `roundf`), and truncated. Steps after the last part that
is not a step are dropped.

The head gets the head-only interval if its flag was set, otherwise 0. A set last flag adds a
head-only AIR-CRUSH at the last part. The steps are then removed.

**New notes** (`FUN_140064590`) are appended to the chart's top-level notes after all heads are
processed:
- head: colour 35 ("none"), head-only interval;
- one end, one tick later, with the same lane, width and height.

**ExTAP Out-In** (`FUN_140064720`): every top-level ExTAP with direction Out-In (14) gets
Center (4) and is reported (code 20).

**Undefined case:** Margrete reads the last part without checking that one exists. The import
never produces an AIR-CRUSH begin without parts; the port leaves such a note unchanged.

### 3.6 Open points

- The writer has not been compared with a file exported by Margrete itself. Still unverified:
  - sampled ticks;
  - NaN and infinity formatting;
  - the save encoding (UTF-8 conversion and BOM).
- Margrete divides by zero when a time signature makes a bar shorter than one tick. The port
  writes offset 0.
- The importer follows the decompiled code. It has not been compared with charts Margrete
  imports under Wine. Still unconfirmed:
  - the character set behind `\S` in the version 4+ line pattern;
  - that the root copy (`FUN_140069b60`) leaves children to the later attachment pass;
  - the dropped blank `@CMT` lines.

## 4. `.sus` — Seaurchin import

Rust: `margrete_format::sus::read`, which returns the chart and the upgrades applied to it. The
importer is `FUN_14006de30`; the header parser is `FUN_14006a330`, and the note parser is
`FUN_14006bfb0`. Module docs in `crates/margrete-format/src/sus/` name the function behind each
step. Sources: `research/out/decomp_sus_import.c` and `research/out/decomp_sus_helpers.c`.

- **Text:** decoded and split into lines like `.ugc` (§3.4).
- **Lines** match `^#([a-zA-Z0-9]+)[ :]\s*([\s\S]*)$`. The line is passed to the regex as a C
  string, so text after a NUL is ignored. Lines that do not match are skipped. The key goes to
  the header parser first and to the note parser when the header parser does not know it.
- **Start state** (`FUN_140069cf0`): ticks per bar 768 (192 per beat); timeline 0; bar offset 0;
  `SOFFSET` and `CLICK` on.
- **Header keys** (case-sensitive): most values lose one leading and one trailing `"`.
  - `TITLE`, `ARTIST`, `DESIGNER`, `PLAYLEVEL`, `SONGID`, `WAVE`, `JACKET`, `BACKGROUND`,
    `FIELDBACKGROUND` and `DIVLINECOLOR` (field colour) set the matching property.
  - `WAVEOFFSET` reads the value as written, so a quoted offset reads as 0.
  - `DIFFICULTY n`: values below 0 give BASIC, values above 4 give ULTIMA. A value that contains
    `:` gives WORLD'S END, with the level before the first `:` and the attribute after it
    (further `:` are dropped).
  - `REQUEST "name value"`:
    - `ticks_per_beat n` sets ticks per bar to 4n;
    - `metronome` sets `CLICK`;
    - `x_ug_tutorial` sets the tutorial flag and clears `CLICK` when set;
    - `preview_range` and `x_ug_preview_range` set the preview start and end from `a,b`.
    The flags are lower-cased and read like `.mgxc` booleans.
  - `BPMxx v`: defines tempo `xx` (base 36); a later definition replaces an earlier one.
  - `TILxx`: a comma-separated list of speed items for timeline `xx`. Each item is searched for
    `[\s]*(\d+)[\s]*?'[\s]*(\d+)[\s]*?:[\s]*?(-?\d+(\.\d+)?)[\s]*` (`bar'tick:speed`), so the
    quotes around the list are skipped. Items that do not match are ignored.
- **Other keys:**
  - `HISPEED n` sets the timeline of following notes (decimal, not base 36);
  - `NOSPEED` is ignored;
  - `MEASUREBS n` sets the bar offset added to following note lines;
  - `MEASUREHS n` sets the main timeline.
- **Note lines** `#mmmTL[G]`: the first three characters must each be a digit or `:`, or the line
  is skipped. The bar is `mmm` plus the bar offset; `T` is the type, `L` the lane and `G` the
  long-note group, each one base-36 character. The value is a list of two-character pairs that
  split the bar evenly; `00` is empty and an odd last character is ignored. The second character
  of a pair is the width, clamped to 1–16.
  - Type 0, lane 2: the measure length in beats. It is floored to 1024ths of a whole note and
    reduced; halves and wholes are written as quarters (1/1 becomes 4/4, 1/2 becomes 2/4). A
    length of 0 gives 0/4. No bar check is made.
  - Type 0, lane 8: each pair is a `BPMxx` reference.
  - Types 1–5:

    | Type | `1` | `2` | `3` | `4` | `5` | `6` |
    |---|---|---|---|---|---|---|
    | 1 | TAP | ExTAP Up | FLICK | DAMAGE | ExTAP Center | ExTAP Down |
    | 2 (HOLD) | begin | end | | | | |
    | 3 (SLIDE) | begin | end | step | curve control | control | |
    | 4 (AIR-HOLD) | begin | end | step | | | |
    | 5 (AIR) | Up | Down | Up-Left | Up-Right | Down-Left | Down-Right |

    Other first characters make no note.
- **After the last line** (`build.rs`):
  1. Bar 0 gets a 4/4 signature if it has none (`FUN_14006cd40`, as for `.ugc`).
  2. BPM references whose id is defined become tempo changes. Tick 0 gets 120 if it has none
     (`FUN_14006cee0`).
  3. Each `#TIL` item lands at the bar start plus `tick × 1920 / ticks per bar`
     (`FUN_14006d3e0`).
  4. A note's tick is the bar start plus `index × bar length / pair count`. The bar length comes
     from the last signature at or before the bar.
  5. Notes are stable-sorted by tick; on the same tick, ends come first and AIRs last.
  6. Long-note parts are grouped by kind and group (`FUN_14006d650`). Parts on the tick of the
     previous part are not added. HOLD and AIR-HOLD parts take the begin's lane and width.
  7. AIRs go on a ground note at the same tick, lane and width that has no AIR yet. Up AIRs take
     an AIR-HOLD begin at the same place (`FUN_14006da70`). Unlike `.ugc`, the order of lines
     does not matter.
  8. TAP, ExTAP, FLICK, DAMAGE, and HOLD and SLIDE begins whose last part is an end become the
     top-level notes (`FUN_14006dca0`). Every note has height 80. Unclosed long notes and
     unattached AIRs are dropped. Part-less AIR-HOLD and AIR-SLIDE begins are pruned
     (`FUN_14004aa40`).
- **Legacy upgrade:** the importer never sets the chart's version, so the open handler
  `FUN_1400d1150` always runs the §3.5 upgrades and may show message 577.
- **Errors:** inputs where Margrete throws or faults are reported as errors with the line
  number:
  - a note key of three characters or fewer;
  - a HOLD, SLIDE or AIR-HOLD key of fewer than five characters with a non-empty pair;
  - `ticks_per_beat 0` together with a `#TIL` item (integer division by zero).

### 4.1 Open points

- The importer follows the decompiled code. It has not been compared with charts Margrete
  imports under Wine.
- `\s` and `\d` in the two patterns are taken as ASCII. Whether `std::wregex` also matches other
  Unicode spaces and digits has not been checked.
- A negative measure length keeps a negative denominator (-2 beats gives 1/-2); the bar start
  then follows the same arithmetic as Margrete.

## 5. Settings

INI-style section `Settings`, application key `inonote.margrete.1.0.0.0`; key list in
`docs/feature-inventory.md` §7. On Linux this maps to `$XDG_CONFIG_HOME/margrete/settings.toml`.

## 6. Slide scripts (Lua 5.3)

`margrete_script`; sources in `research/out/decomp_script*.c` (`research/README.md` §Script SLIDE).

### 6.1 Catalog (`FUN_140095950`)

Every `*.lua` file directly in `<app dir>/scripts/slide` is a script, keyed by its file stem and
ordered by the UTF-16 code units of the key (a `std::map<std::wstring, …>`). The dialog lists
them in that order, showing the header's title, or the key when there is none. A file that
cannot be read gets an empty header.

### 6.2 Header (`FUN_140095ed0`)

The file is read as text, so CRLF ends count as LF. Only lines that start with `--` matter.
`--!mgscr-begin` and `--!mgscr-end` open and close the header; between them, the text after
`--` is split on `,` like repeated `std::getline` calls, so a trailing empty field is dropped.
Entries with too few fields, and unknown kinds, are ignored:

| Entry | Fields after the kind | Control |
|---|---|---|
| `title,<text>` | — | the name in the script list |
| `variable,track,<name>,<label>,<min>,<max>,<default>` | 3 | slider; the value is the position |
| `variable,pow2track,<name>,<label>,<min>,<max>,<default>` | 3 | slider; the value is `(int)pow(2, position)` |
| `variable,check,<name>,<label>,<default>` | 1 | check box; the value is 1 or 0 |
| `variable,beat,<name>,<label>,<measures>,<numerator>,<division>` | 3 | measures (0 to 999) `:` numerator (0 to 1920) `/` division combo box |

Numbers are read with `_wtoi`. A beat's value in ticks is
`measures * 1920 + (int)(numerator / division * 1920.0)`, where the division is the combo box text
read with `_wtoi` ("240 \*" reads as 240). The combo box lists 1, 2, 3, 4, 8, 12, 16, 24, 32,
48, 64, 96, 128, 192, "240 \*", 384, "480 \*", "640 \*", "960 \*" and "1920 \*" and starts on
the first item that begins with the decimal text of the default (`CB_SELECTSTRING`), so 6
selects "64". Doubles become integers like `cvttsd2si`: truncated, and `i32::MIN` when out of
range or NaN.

### 6.3 Run (`FUN_14003d7f0`)

Choosing a script creates a Lua state, opens the standard libraries and executes the file once;
errors at that point are not reported. Each run, after any control changes, then:

1. sets the global `g_Elements` to a new empty table and each variable's name to its value;
2. calls the global `main` through `pcall`; on failure the dialog shows a message box with the
   status text as its title and Lua's message, and the run gives no points (a missing `main`
   fails this way);
3. reads `g_Elements[1]`, `g_Elements[2]`, … up to its length: the fields `x`, `width` and
   `tick` as numbers (anything else is 0), truncated. `x` is clamped to 0 to 15 and `width` to 1
   to 16 − x; an entry whose tick is not greater than the last kept tick (starting from −1) is
   dropped.

The state lives until another script is chosen, so globals a script sets survive between its
runs. The kept points become the preview and, with Insert, a SLIDE (`docs/editing.md`
§Script SLIDE). `ScriptRunner::run` gives the ticks as the script wrote them;
`ScriptRunner::run_from` adds a base tick before the comparison, as a Curved SLIDE does
(`FUN_1400a2890`, `docs/editing.md` §Curved SLIDE).

### 6.4 Rust deviations

- The `debug` library is not opened (mlua's safe set); the bundled scripts do not use it.
- A `g_Elements` that is not a table gives no points, and an entry that is not a table is
  skipped; the original reads them without checking and crashes.
- Lua's error statuses are told apart as mlua reports them; a memory error has the status
  text of the original but mlua's message.
