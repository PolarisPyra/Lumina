# 01 - .mgxc format (binary v1-4 and text MGCF/VERSION 3)

No official spec exists for the binary format (Margrete FAQ says it is not public). Everything below is
reverse-engineered by third parties, except the TEXT variant, which inonote's own MargreteOnline parses.
Raw copies: `raw/penguin/`, `raw/extra/`, `raw/mgxc2s/`.

## Sources
- PenguinTools (Foahh), HEAD 41eb0fe: https://github.com/Foahh/PenguinTools
  - PenguinTools.Chart/Parser/mgxc/MgxcParser.cs, MgxcParser.Meta.cs, MgxcParser.Event.cs, MgxcParser.Note.cs, Extensions.cs
  - writer: MgxcChartWriter.cs; ImHex pattern: mgxc.hexpat (all copied in raw/penguin/)
- inonote/MargreteOnline src/chart/parser/mgxc.ts (TEXT variant, VERSION 3): https://github.com/inonote/MargreteOnline/blob/main/src/chart/parser/mgxc.ts  -> raw/extra/MargreteOnline_mgxc.ts
- sbga-tech/mgxc2s (archived) Parser.cs, Notes.cs -> raw/mgxc2s/
- Kenton1989/osu_2_mgxc osu_mania_to_mgxc.py (text writer, MGCF0 / VERSION 2) -> raw/mgxc2s/
- Other repos seen in code search (not read): Qman11010101/sound2slide plugin/src/mgxc.rs (Rust; saved raw/extra/sound2slide_mgxc.rs), kmlnwiz/UMIGURI-SkillTools mgxc/js/mgxc_generate.js

## Binary layout (little-endian everywhere)
```
"MGXC"            4 ASCII
s32 blockSize     = file length - 8 (writer patches it at the end; reader ignores it)
s32 version       1..4 (reader rejects >4 and <1)
"meta" s32 size, <size bytes>   repeated records until block end:  char[4] tag, Field value
"evnt" s32 size, <size bytes>   repeated records until block end:  char[4] tag, fields (see below)
"dat2" s32 size, <size bytes>   repeated Note records until block end
```
Block reader (Extensions.cs): reads 4-char name, `s32 size`, `size` bytes, then loops the record parser until
the sub-stream is exhausted. So there are no record counts; blocks are size-delimited.
The hexpat shows, between meta and evnt, two extra s32 (`00 00 00 00`, `00 00 23 00`) - the reader does
not see these; they are presumably the tail of the meta block (record with tag `\0\0\0\0` is skipped in Meta.cs).

### Field (typed value, "Field")
```
s16 type; s16 attr;
type 4: string, attr = byte length (u16), UTF-8 bytes follow
type 3: double (f64) follows         (attr unused)
type 2: s32 follows                  (attr unused)
type 1 or 0: value is `attr` itself (inline s16, no more bytes)
```
(Extensions.cs ReadField; hexpat Field struct.)
### WideField (used by bmrk, rimg)
```
s32 type; s32 len; if type==4: UTF-8 bytes[len]
```

### meta tags (MgxcParser.Meta.cs; tag -> text-variant key)
xfld(ExtendedField bool) titl TITLE, sort SORT, arts ARTIST, genr GENRE, dsgn DESIGNER, diff DIFFICULTY,
plvl PLAYLEVEL, weat WEATTRIBUTE, cnst CHARTCONST, sgid SONGID, wvfn BGM file, wvof BGMOFFSET, wvp0/wvp1 BGMPREVIEW,
jack JACKET, bgfn BG, bgsc BGSCENE, bgsy BGSYNC, flcl FIELDCOL, flbg FIELDBG, flsc FIELDSCENE, mtil MAINTIL,
mbpm MAINBPM, ttrl TUTORIAL, sofs SOFFSET, uclk USECLICK, xlng EXLONG, xver (ex version), bgmw BGMWAITEND,
atls AUTHOR_LIST, atst AUTHOR_SITES, durl DLURL, lcpy COPYRIGHT, ltyp/lurl LICENSE type/url, cmmt COMMENT,
flcx (field extension), HSCL (height scale, v4; default 10), CTCK, LXFN (unknown/extra), `\0\0\0\0` skipped.
Writer emits WriteStringField/IntField/DoubleField per tag (MgxcChartWriter.cs WriteMeta).

### evnt records (MgxcParser.Event.cs; tag is 4 chars)
| tag | fields (all `Field` unless noted) |
|---|---|
| `beat` | bar, numerator, denominator |
| `bpm ` | tick, bpm (double) |
| `smod` | tick, speed (note speed modifier) |
| `til ` | timelineId, tick, speed |
| `bmrk` | WideField id(uuid), Field tick, WideField tag(name), WideField rgb |
| `mbkm` | tick (bar-breaking marker; text key BMARKER holds a bar number) |
| `rimg` | Field, Field, WideField, s32 (reference image; kept raw by Penguin) |
Unknown tag aborts parsing in Penguin ("Unrecognized event").
Penguin uses bookmarks with tag prefix `MGR_ORIGIN=` / `MGR_PREROLL=` as its own markers (not Margrete semantics).

### Note record (dat2) - one flat list; children follow their parent
```
s8 type; s8 longAttr; s8 direction; s8 exAttr; s8 variationId;
geometry (version dependent):
  v>=4: u8 reserved; u8 width; s8 x; u16 height; u16 reserved
  v==3: s8 x; u8 width; u8 reserved; u16 height; u16 reserved
  v<=2: s8 x; s16 width; s32 height
s32 tick; s32 timelineId;
if type==AirCrush && longAttr==Begin: s32 optionValue   (0=tracelike, 1..0x7FFFFFFE=density, 0x7FFFFFFF=head only)
```
Writer (current output): `type,longAttr,direction,exAttr,variationId (s8 each); u8 0; u8 width; s8 lane; u16 height; u16 0; s32 tick; s32 timeline; [s32 option]`.
Height unit: v4 height with HSCL scale: `height*10/HSCL`; HSCL=10 default; capped at 360 (v4 rescale).
Ticks: 480 per beat (1920 per 4/4 bar). Note x is -128..127 signed, lanes 0..15 are normal field; width u8.

Enums (MgxcParser.Note.cs / hexpat):
- NoteType: 0 Unknown, 1 Tap, 2 ExTap, 3 Flick, 4 Damage, 5 Hold, 6 Slide, 7 Air, 8 AirHold, 9 AirSlide, 10 AirCrush, 11 Click, 13 Last
- LongAttr: 0 None, 1 Begin, 2 Step, 3 Control, 4 CurveControl, 5 End, 6 EndNoAct
- Direction: 0 None, 1 Auto, 2 Up, 3 Down, 4 Center, 5 Left, 6 Right, 7 UpLeft, 8 UpRight, 9 DownLeft, 10 DownRight, 11 RotateLeft, 12 RotateRight, 13 InOut, 14 OutIn
- ExAttr: 0 None, 1 Invert, 2 HasNote, 3 ExJdg, 4 AxisY, 5 AxisZ (hexpat; Penguin enum lists to 3)
Parent/child: Hold/Slide/AirHold/AirSlide/AirCrush: first record longAttr=Begin, following records are Step/Control/CurveControl/End/EndNoAct children.
Air notes: an Air record immediately precedes its AirHold/AirSlide (Penguin merges the Air into the parent; the
text parser in MargreteOnline likewise removes the preceding AIR and takes its direction/inverted flag).
AirCrush color/variationId map is in MgxcParser.Note.cs (CreateAirCrush).

## TEXT variant (this is where the exe strings MGCF/BEGIN/META/HEADER/NOTES/BMARKER/BKMRK come from)
Source: raw/extra/MargreteOnline_mgxc.ts, raw/mgxc2s/*. Lines split on TAB. Expected version `VERSION\t3` (MargreteOnline
refuses anything else; osu_2_mgxc writes `MGCF0` first line and `VERSION 2`; mgxc2s accepts older).
```
MGCF0                       (magic line; MargreteOnline ignores)
VERSION <n>
BEGIN META | BEGIN HEADER | BEGIN NOTES      (sections)
```
META keys (arg1..): TITLE SORT ARTIST GENRE DESIGNER DIFFICULTY(int) PLAYLEVEL WEATTRIBUTE CHARTCONST SONGID BGM BGMOFFSET
BGMPREVIEW(t0 t1) JACKET BG BGSCENE BGSYNC FIELDCOL FIELDBG FIELDSCENE MAINTIL MAINBPM TUTORIAL SOFFSET USECLICK EXLONG
BGMWAITEND AUTHOR_LIST AUTHOR_SITES DLURL COPYRIGHT LICENSE(type url) COMMENT, BMARKER(bar), BKMRK(uuid tick name color).
HEADER: `BPM tick bpm`, `BEAT bar num den`, `TIL id tick speed`, `SPDMOD tick speed`.
NOTES: 10+ tab columns: `[.]*type  sub  dir  attr  tick  x  width  height  timeline  variation`
- type char in last char of col0 (leading '.' chars = child depth): t Tap, e ExTap (dir U D C L R RL RR IO OI), f Flick (L R else auto), d Damage,
  h Hold, s Slide, a Air (dir U D UL UR DL DR; attr IV = inverted), H AirHold, S AirSlide, C AirCrush
- col1 sub: BG begin, ST step, EN end, LC control, CC curve control, EX (air action control)
- tick = col4 (bar*1920 + tick), x = col5, width = col6, height = col7 (air long notes/crush), timeline = col8, variation = col9 (AirCrush)
- AirCrush: col3 `AT` means with action (else no action).
Example from osu_2_mgxc: `t N N N tick lane width 8 0 0`, `h BG N N ...`, `.h EN N N ...`.
BEAT tick = bar*1920 (mgxc2s Parser.cs).

## Confirmed / not found
Confirmed: binary header, block structure, Field encoding, all event and note layouts for v1-4 (2 independent sources agree: C# reader/writer + hexpat).
Not found: any official binary spec; semantics of meta tags flcx/CTCK/LXFN; meaning of the two s32 after meta (00000000, 00002300) in hexpat; exact `rimg` field meaning; ExAttr 4/5 semantics.
