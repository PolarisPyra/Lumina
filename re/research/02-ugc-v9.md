# 02 - UMIGURI .ugc (@VER 9)

Official spec (Japanese) by inonote: https://gist.github.com/inonote/5c01e73781cab17765a1d93641d52298
Saved in full: `raw/ugc_v9_gist.md` (read this file for the authoritative header/note syntax; ~11 KB).
Secondary: PenguinTools reader/writer `raw/penguin/UgcParser*.cs`, `UgcChartWriter.cs`, `UmiguriParserCommon.cs`, doc `raw/penguin/fmt_ugc.md`
(https://github.com/Foahh/PenguinTools).
Also MargreteOnline parsers: https://github.com/inonote/MargreteOnline/tree/main/src/chart/parser

Summary from the gist/Penguin: header lines start with `@` (@VER 9, @TITLE, @BPM, @BEAT, @TICKS, @TIL, @SPDMOD, @USETIL, @FLAG ...);
note lines `bar'tick` + type letter + params; position x is base62 (offset 16), width base36; `:` (gist) or `>` (Penguin writer) child separator.
Note: Penguin writes `>` for child lines where the gist uses `:`; verify with an actual Margrete-exported file.
Not confirmed: complete type-letter table must be read from the gist file (not re-transcribed here).
