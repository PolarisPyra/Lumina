# Margrete 1.9.3 — Course rule file (`.ugr`)

Tools > Create Course (dialog 500) exports a UMIGURI course: three tracks played in a row
with a shared LIFE gauge. The writer is `FUN_14002ef90`, the handler of the dialog's Export
button; the dialog's defaults come from `FUN_14002e5d0`. Both are in
`research/out/decomp_ugr.c`, their helpers in `research/out/decomp_ugr_helpers.c` (`research/README.md`,
"Course export", shows how to regenerate them). The port's writer is
`margrete_format::ugr`.

## Encoding

The save dialog's filter is `UMIGURI Course Rule File (*.ugr)|*.ugr||`. The file is opened
as a `CStdioFile` with flags `0x1001` (create, write) and no binary flag, so it is in text
mode: every `\n` becomes `\r\n` on disk. The text is UTF-8 without a byte order mark.

Each line is a key and its values separated by tabs. Real numbers go through the C++
stream's default format, which is `printf("%g")`: six significant digits, no trailing zeros,
scientific notation below 1e-4 and from 1e6 up.

## Lines

In the order written. Lines marked "if set" are left out otherwise.

| Line | Values |
|---|---|
| `VERSION 2` | Always 2. |
| `CRSID id` | `CRS` and a new GUID (`CoCreateGuid`): `Data1`, `Data2` and `Data3` in lowercase hexadecimal, the eight bytes of `Data4` in uppercase. A new ID on every export. |
| `GROUP class` | The Class combo (1060): `1` to `5`, `INF` (∞) or `SP` (Special). |
| `TITLE name` | The course name, "My Course" by default. |
| `LIFE n` | The starting LIFE, 10 by default. |
| `DAMAGE cond n` | Which judgments take LIFE away (combo 1068): `M` MISS, `A` ATTACK and MISS, `J` JUSTICE, ATTACK and MISS; then how much, 1 by default. |
| `HEAL n` | The LIFE given back after each track, 0 by default. |
| `HEALJDG n cond` | The LIFE a judgment gives back, 0 by default, and which judgments do (combo 1071): `A` ATTACK, JUSTICE and J-CRITICAL, `J` JUSTICE and J-CRITICAL, `C` J-CRITICAL. |
| `TRACK i CHART path diff` | Track `i` (0 to 2) plays one chart, "Select one chart". |
| `TRACK i LEVEL level` | Track `i` plays a random song of a level, "Select random by level" (dialog 581). |
| `TRACK i RANDOM path diff` | Track `i` plays one of several charts, "Select random from selected charts" (dialog 583): one line per chart. |
| `NODUP TRUE` | If set: random tracks never pick the same song twice. |
| `REWRITE SPEED x` | If set (dialog 584): the forced note speed. |
| `REWRITE FIELDWALL TRUE` | If set (dialog 584), followed by `FIELDWALL INIT`, `FAR`, `NEAR`, `STEP_S` and `STEP_F`, one real each. |
| `REWRITE SKILL name` | If set (dialog 584): the forced skill. |
| `HIDERECORD TRUE` | If set: random tracks hide the player's records. |

A track's difficulty `diff` is `BAS`, `ADV`, `EXP`, `MAS`, `WE` or `ULT`.

## Verification

`crates/margrete-format/tests/data/course.ugr` was exported by the original under Wine;
`crates/margrete-format/tests/ugr.rs` builds the same course and checks that the port writes
the same bytes.
