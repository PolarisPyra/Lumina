# Combo: the judged points of a chart

How Margrete builds the points that make up the combo (Tools > Calculate combo, and the COMBO
pane while playing). `margrete_edit::combo` implements both builders; this is the analysis it
follows, checked against the disassembly. Regenerate the sources with the `decomp_player*.c`
commands in `research/README.md`.

Sources: `decomp_player_parts.c` (lines 238-939 and 940-1835), and disassembly
checked with `objdump -d -M intel` over 0x14004b1e0-0x14004beb0 and
0x14004beb0-0x14004cc00. Every point below that could be misread from the
decompile (loop starts, `<` vs `<=`, cut conditions, the `0x238` gate, jump tables)
was checked against the asm. Addresses are cited where they matter.

## 0. Context, constants, data

### Caller (FUN_14000a830, decomp_player.c:73-101)
```
chart = doc+0x180
out = []                                   // vector<Entry16>
if chart.xver (+4) < 1 && !ForceFixedJudgment (DAT_140406703):
    FUN_14004b1e0(chart, &chart.notes (+0x328), &out)     // legacy
else:
    FUN_14004beb0(chart, &chart.notes (+0x328), &out)     // current
std::sort(out, by entry.tick ascending)    // FUN_14004dcc0
for e in out: push judge event {time = FUN_140048b30(chart, e.tick), type = 3}
```
The caller reads only `entry.tick` (the first int). Kind, attr, and flag do not
affect the result, and neither does the order of entries with equal ticks. **Duplicate
ticks are kept**: there is no dedup, so each entry is one combo.

### Constants (verified with objdump -s)
| addr | value |
|---|---|
| DAT_140398678 | 1.0 |
| DAT_1403986f8 | 60.0 |
| DAT_140398708 | 120.0 |
| DAT_140398710 | 240.0 |
| DAT_140398720 | 480.0 |
| DAT_140398738 | 960.0 |
| DAT_140398750 | 1920.0 (not used by the builders; used by FUN_140048b30) |
| DAT_140398650 | 0.25 (FUN_140048b30 only) |

### Chart fields used
- `+0x004 int xver`
- `+0x238 bool` is written to MGXC as `@FLAG\tDIFFTTL\tTRUE|FALSE` (name string
  UTF-16 at 0x14038aac8 = "DIFFTTL"; writer decomp_mgxc.c:5035-5043; also read in
  decomp_ugc_reader.c:1162). Below it is called `DIFFTTL`.
- `+0x23b bool EXLONG`
- `+0x340/+0x348` = **@TIL list** (timeline speed events), vector<shared_ptr<TilEvent>>,
  16-byte elements {ptr, ctrl}. TilEvent: `+0x20 int tick`, `+0x24 int timeline_id`,
  `+0x28 double speed` (writer decomp_mgxc.c:5240-5270 prints `@TIL <+0x24> <mes'tick> <+0x28>`).
- `+0x358/+0x360` = BPM events, vector<shared_ptr>; `+0x20 int tick`, `+0x28 double bpm`.

### Note fields used
`+0x20 id`, `+0x24 kind`, `+0x28 long_attr`, `+0x38 x`, `+0x3c width`,
`+0x44 crush interval`, `+0x4c tick`, `+0x50 timeline id`, `+0x58/+0x60 children`.

### Switch (both functions)
`idx = kind - 1; if (unsigned)idx > 9 -> default`. Jump tables are legacy 0x14004be80 and
current 0x14004cce8 (dumped and checked):
1,3,4,7 -> simple; 2 -> ExTap; 5,6 -> Hold/Slide; 8,9 -> AirHold/AirSlide; 10 -> AirCrush.
**Kind 11 (Click), 12, 13, 0, and anything else emit nothing** but are still recursed into.

## 1. Output entry layout (16 bytes)

| off | type | meaning |
|---|---|---|
| +0x0 | int32 | tick (the sort key; the only field the player uses) |
| +0x4 | int32 | kind: the note's kind for note entries; the **root (begin) note's kind** for generated ticks; literally 10 for AirCrush |
| +0x8 | int32 | long_attr: the note's `+0x28` for note entries; **0** for generated ticks; literally **2** for AirCrush entries |
| +0xC | uint8 | 0 = entry for a real note/node; 1 = generated (interpolated) hold tick |
| +0xD..+0xF | 3 bytes | uninitialized stack garbage (left over from the previous temp); ignore |

Shorthand used below:
- `EMIT(t, k, a, f)` = push_back {t, k, a, f}.
- `NOTE(n)` = `EMIT(n.tick, n.kind, n.long_attr, 0)`.

## 2. Shared helpers

```
// BPM lookup. Same in every use site; the asm is `cmp t, ev.tick ; jl stop`.
fn bpm_at(chart, t) -> f64:
    bpm = 120.0
    for ev in chart.bpm_events (in vector order):
        if t < ev.tick: break           // so events with ev.tick <= t are taken
        bpm = ev.bpm
    return bpm

// Interval band in ticks (1920 ticks per 4/4 measure).
fn step_of(bpm) -> i32:
    if bpm < 60.0:  return 60
    if bpm < 120.0: return 120
    if bpm < 240.0: return 240
    if bpm < 480.0: return 480
    if bpm < 960.0: return 960
    return 1920
// NaN: every comisd is unordered -> 1920.
// In the legacy hold/air-hold loops this is written as a divisor u in
// {32,16,8,4,2,1} with step = (int)(1920u / u). The result is identical.

// TIL lookup (DIFFTTL gate, air holds only)
fn til_speed_at(chart, timeline, t) -> f64:
    v = 1.0
    for e in chart.til_events (vector order):
        if e.timeline_id == timeline:
            if t < e.tick: break        // first matching event with tick > t stops the scan
            v = e.speed
    return v
// The tick is emitted iff v != 0.0 (ucomisd, so NaN counts as != 0 and is emitted).

fn has_air_child(n) -> bool: any c in n.children with c.kind == 7
// Only kind 7. AirHold (8), AirSlide (9), and AirCrush (10) children do not count.
```

`is_control(c)` = `c.long_attr in {3,4}` (asm: `attr-3 <= 1` unsigned).

`end` of a long note always means `begin.children.last()`, whatever its attr.

## 3. FUN_14004b1e0 (legacy)

```
fn build_legacy(chart, list: &Vec<Rc<Note>>, out):
    seen_ids: Vec<i32> = []                       // local to THIS call (per sibling list)
    for n in list (in order):
        match n.kind:
        1 | 3 | 4 | 7:
            NOTE(n)
        2 (ExTap):
            merged = false
            if chart.EXLONG || chart.xver > 0:    // xver>0 is impossible here (caller), so EXLONG only
                for h in list:                     // same sibling list, full scan, no early exit
                    if h.kind in {5,6} && h.long_attr == 1
                       && h.tick == n.tick && h.x == n.x && h.width == n.width
                       && h.id not in seen_ids:    // std::find (thunk 0x1400f11d0 -> 0x1400f0ec0)
                        seen_ids.push(h.id)
                        merged = true
            if !merged: NOTE(n)
            // When merged: no entry (the hold's begin entry is the combo).
        5 | 6 (Hold/Slide):
            if n.long_attr != 1 || n.children.is_empty(): (nothing)
            else:
                EMIT(n.tick, n.kind, 1, 0)
                end = n.children.last()
                air = has_air_child(end)
                cut = end.tick                    // value unused when !air
                if air:
                    // node before end; children[cnt-2] where cnt = children count as i32
                    // (control points count too); if cnt-2 < 0 (cnt==1) use the begin n
                    pe = (cnt >= 2) ? n.children[cnt-2] : n
                    cut = end.tick - step_of(bpm_at(chart, pe.tick))
                ticks = []
                prev = n
                for c in n.children:
                    if is_control(c): continue    // prev NOT updated
                    step = step_of(bpm_at(chart, prev.tick))     // bpm sampled once, at prev.tick
                    d = c.tick - prev.tick                        // i32
                    if !air || c.tick <= cut:                     // asm 14004b6ed..b6f8: jle -> this branch
                        cnt = (i32)trunc(ceil((f64)d / (f64)step)) - 1
                        if cnt < 0: cnt = 0                       // cmovs on the subtraction result
                        NOTE(c)                                   // c.kind, c.long_attr (2,5,6,...), flag 0
                    else:                                         // air && c.tick > cut
                        cnt = (i32)trunc((f64)d / (f64)step) - 1  // cvttsd2si, NO ceil
                        if cnt < 0: cnt = 0
                        // c itself is NOT emitted
                    for k in 1..=cnt:
                        ticks.push(prev.tick + (1920*k) / (1920/step))   // idiv; == prev.tick + k*step
                    prev = c
                // NOTE: in the else-branch, generated ticks are NOT compared against cut.
                if !chart.DIFFTTL || !air:
                    for t in ticks: EMIT(t, n.kind, 0, 1)
                // else (DIFFTTL && end has an Air child): ALL generated ticks of this
                // hold are dropped (asm 14004b870-14004b87f). No TIL lookup here.
        8 | 9 (AirHold/AirSlide):
            if n.long_attr != 1 || n.children.is_empty(): (nothing)
            else:
                ticks = []
                prev = n
                for c in n.children:
                    if is_control(c): continue
                    step = step_of(bpm_at(chart, prev.tick))
                    x = ceil((f64)(c.tick - prev.tick) / (f64)step) - 1.0
                    x = maxsd(x, 0.0)
                    cnt = (i32)trunc(x)
                    if cnt > 1:                                   // asm 14004ba95: cmp eax,1 ; jle skip
                        for k in 2..=cnt:                         // starts at 0xF00 = 2*1920: k=1 is SKIPPED
                            ticks.push(prev.tick + (1920*k) / (1920/step))
                    if c.long_attr == 2 || c.long_attr == 5:
                        NOTE(c)                                   // no cut logic; attr 6 is not emitted
                    prev = c
                for t in ticks:
                    if !chart.DIFFTTL || til_speed_at(chart, n.timeline, t) != 0.0:
                        EMIT(t, n.kind, 0, 1)
        10 (AirCrush):
            if n.long_attr != 1 || n.children.is_empty(): (nothing)
            elif n.interval == 0x7fffffff:
                EMIT(n.tick, 10, 2, 0)
            elif n.interval != 0:
                t = n.tick
                while t <= n.children.last().tick:               // inclusive
                    EMIT(t, 10, 2, 0)
                    t += n.interval                               // i32; a negative interval loops forever
            // interval == 0: nothing
        _: (nothing)
        // Always, for every note in every branch, including "nothing" and merged ExTap:
        build_legacy(chart, &n.children, out)                    // pre-order DFS
```

Effects of the recursion (both functions). It runs for every note with that note's own
children vector, so the ExTap merge scan and `seen_ids` work per sibling list:
- Hold/AirHold nodes (children with attr 2..6) hit the 5/6 or 8/9 case with attr != 1,
  so they emit nothing themselves. Their own children are processed, though: an Air
  (kind 7) attached to a hold end is emitted through recursion as `NOTE(air)`, and an
  AirHold begin (kind 8, attr 1) hanging under an Air produces its air-hold ticks
  through recursion.
- The AirHold begin node gets no entry of its own. Its children with attr 2 or 5 do.

## 4. FUN_14004beb0 (current)

```
fn build_current(chart, list, out):
    seen_ids = []                                 // per call
    for n in list:
        match n.kind:
        1 | 3 | 4 | 7:
            NOTE(n)
        2 (ExTap):
            merged = false
            if chart.EXLONG || chart.xver > 0:
                if !has_air_child(n):              // NEW: an ExTap with an Air child is never merged
                    for h in list: (same full scan, same conditions, same seen_ids push as legacy)
            if !merged: NOTE(n)
        5 | 6:
            if n.long_attr != 1 || n.children.is_empty(): (nothing)
            else:
                EMIT(n.tick, n.kind, 1, 0)
                end = n.children.last()
                air = has_air_child(end)
                cut = end.tick
                if air:
                    // children[cnt-2] is fetched (refcount only) but its tick is NOT used
                    cut = end.tick - step_of(bpm_at(chart, end.tick - 480))   // asm 14004c220: lea r8d,[r13-0x1e0]
                ticks = []
                prev = n
                for c in n.children:
                    if is_control(c): continue
                    if !air || c.tick <= cut:      // asm 14004c342-c34b
                        NOTE(c)
                    t = prev.tick
                    if t < c.tick:
                        loop {
                            t = t + step_of(bpm_at(chart, t))     // bpm re-sampled at every tick
                            if t < c.tick && t <= cut: ticks.push(t)   // cut applies even when !air (cut=end.tick then)
                            if !(t < c.tick): break
                        }
                    prev = c
                if !chart.DIFFTTL || !air:
                    for t in ticks: EMIT(t, n.kind, 0, 1)
                // else all of this hold's ticks are dropped (asm 14004c4e9-c4f7)
        8 | 9:
            if n.long_attr != 1 || n.children.is_empty(): (nothing)
            else:
                end = n.children.last()
                cut = end.tick
                if end.long_attr == 6:             // EndNoAction (asm 14004c659)
                    cut = end.tick - step_of(bpm_at(chart, end.tick - 480))
                    // children[cnt-2] fetched and discarded, as in the hold case
                ticks = []
                prev = n
                for c in n.children:
                    if is_control(c): continue
                    t = prev.tick + step_of(bpm_at(chart, prev.tick))   // first candidate, NEVER pushed
                    if t < c.tick:
                        loop {
                            t = t + step_of(bpm_at(chart, t))
                            if t < c.tick && t <= cut: ticks.push(t)
                            if !(t < c.tick): break
                        }
                    if c.long_attr == 2 || c.long_attr == 5:
                        NOTE(c)                    // no cut check on node emission
                    prev = c
                for t in ticks:
                    if !chart.DIFFTTL || til_speed_at(chart, n.timeline, t) != 0.0:
                        EMIT(t, n.kind, 0, 1)
        10: identical to legacy
        _: (nothing)
        build_current(chart, &n.children, out)     // always
```

The order of entries inside one hold is: the begin entry, then the node entries in
child order, then all generated ticks. The order is irrelevant after the sort.

## 5. Differences between legacy and current

1. **ExTap**: current skips merging (always emits the ExTap) when the ExTap has a kind-7
   child. Legacy has no such check. The rest of the merge is identical. Legacy only ever
   runs with xver < 1, so its merge in practice depends on EXLONG alone.
2. **Hold tick spacing**: legacy samples the BPM once at the segment start (`prev.tick`)
   and produces `prev + k*step` for `k = 1..ceil(d/step)-1`. Current walks
   `t += step_of(bpm_at(t))`, re-sampling the BPM at each generated tick, and keeps
   `t < c.tick`. With constant BPM inside a segment both produce the same set.
3. **Hold cut (end has an Air child)**: legacy uses
   `cut = end.tick - step(bpm_at(tick of children[cnt-2], or begin if cnt==1))`.
   Current uses `cut = end.tick - step(bpm_at(end.tick - 480))`.
4. **Hold ticks past the cut**: legacy does not filter generated ticks against `cut`.
   For a segment whose node is past the cut it uses `trunc(d/step)-1` (no ceil) instead
   of `ceil(d/step)-1`, and does not emit that node. Current filters every generated
   tick with `t <= cut` (cut is `end.tick` when there is no air) and uses one formula.
   Node emission (`!air || c.tick <= cut`) is the same in both.
5. **Air-hold first tick**: both skip the first tick after each node. Legacy runs
   k = 2..cnt with cnt = max(ceil(d/step)-1, 0). Current discards `prev+step` and starts
   pushing from the second step, re-sampling the BPM at each tick.
6. **Air-hold cut**: legacy has none. Current cuts at
   `end.tick - step(bpm_at(end.tick-480))` only when `end.long_attr == 6` (EndNoAction);
   otherwise the cut is `end.tick` (no effect because `t < c.tick` already).
7. Kinds 1/3/4/7, AirCrush, the DIFFTTL gates (hold: drop all ticks if DIFFTTL && end has
   an Air child; air hold: per-tick TIL speed != 0), recursion, and the entry layout are
   identical.

## 6. FUN_14004dcc0: sort

This is MSVC `std::sort` (introsort) over 16-byte entries with the comparator
`a.tick < b.tick` (signed int at +0). Insertion sort runs below 32 elements (0x200
bytes), the partition helper FUN_14004edf0 compares only +0, and heap sort
(FUN_14004fc80) is the fallback when the depth budget `(n>>1)+(n>>2)` runs out. The sort
is unstable. The player reads only `tick`, and Calculate Combo (§9) only counts the entries,
so any sort by tick gives the same result (no dedup).

## 7. Helpers called

- `thunk_FUN_1400f0ec0` (called as 0x1400f11d0): vectorized `std::find(begin, end, int)`
  over `seen_ids`. It returns `end` when the id is absent, so "not seen" means
  `== end`.
- `FUN_140009c70`: `vector<int>::_Emplace_reallocate` (push_back slow path).
  `FUN_14003cb70`: `vector<Entry16>::_Emplace_reallocate`. Neither affects the result.
- `ceil` = call 0x1402b7f3c (identified by Ghidra; consistent with usage).
- Caller's `FUN_140048b30(chart, tick) -> seconds` (not part of these builders):
  ```
  time = 0; last = 0; bpm = 120
  for ev in bpm_events: if tick < ev.tick: break
      time += ((ev.tick - last)/1920.0) / ((bpm*0.25)/60.0); bpm = ev.bpm; last = ev.tick
  return ((tick - last)/1920.0) / ((bpm*0.25)/60.0) + time
  ```

## 8. Not determined, or caveats

- The user-facing meaning of `chart+0x238` "DIFFTTL" is unknown. Its behavior here is
  exact: it drops all ticks of a ground hold whose end has an Air child, and it enables
  the per-tick TIL-speed != 0 filter for air-hold ticks. The string address is
  0x14038aac8.
- The upper 3 bytes of each entry (+0xD..+0xF) are uninitialized. They are never read.
- Edge cases preserved but not exercised: integer overflow in `1920*k` (legacy, k >
  ~1.1M), a negative AirCrush interval (infinite loop in the original), and children
  not sorted by tick (formulas apply as written; legacy may then emit ticks beyond the
  segment). A NaN BPM gives step 1920, and a NaN TIL speed still emits.
- The hold "end" is `children.last()` regardless of its attr. If the last child is a
  control point, it is still used for the cut and the air check.

## 9. Tools > Calculate Combo (FUN_1400e1880)

The handler of command 32938 (`research/out/decomp_calculate_combo.c`) builds the entries with the
same builder the player picks (legacy when `xver < 1` and `ForceFixedJudgment` is off), sorts
them with FUN_14004dcc0 and counts them by kind (+0x4), long_attr (+0x8) and flag (+0xC):

| kind | counts as |
|---|---|
| 1 TAP, 2 ExTAP, 4 DAMAGE | TAP |
| 3 FLICK | FLICK |
| 5 HOLD | TAP if long_attr is 1 (the begin), else HOLD; flag set: also HOLD inj |
| 6 SLIDE | TAP if long_attr is 1 (the begin), else SLIDE; flag set: also SLIDE inj |
| 7 AIR | AIR |
| 8 AIR-HOLD, 9 AIR-SLIDE, 10 AIR-CRUSH | AIR; flag set: also AIR inj |

TOTAL is the number of entries. "inj" is the number of ticks generated between the points of
a long note (`EMIT(t, n.kind, 0, 1)`), so AIR-CRUSH points (flag 0) never count there. The
text is string 387, then lines joined with `\r\n` (`DAT_1403484c8`; `)\r\n` is
`DAT_140393d68`):

```
Combo count calculation result
TOTAL: 60
------
TAP: 20
HOLD: 5 (inj: 4)
SLIDE: 6 (inj: 3)
AIR: 27 (inj: 0)
FLICK: 2
```

It is shown with `AfxMessageBox(text, MB_ICONINFORMATION)` (FUN_140100198, `0x40`). The
numbers above are the original's under Wine for `samples/sample.mgxc` (`research/wine/shots/calculate-combo-original.png`), and the port gives the
same. `margrete_edit::combo::combo_points` returns the entries and `ComboCount` counts them.
The port shows the title line as the prompt's message and the counts as its detail.
