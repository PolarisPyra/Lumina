#!/usr/bin/env python3
import os
import sys
import tempfile
import zipfile
import UnityPy

WANTED = {
    "tex_tap_texturesheet",
    "tex_tap_texturesheet_1",
    "tex_tap_flare",
    "judge_perfect",
    "miku",
    "mask_2dmode_floor_grd",
    "bg_2dmode_window_nml",
    "bg_2dmode_window_mirror",
    "tex_2dmode_jacket_nml_main",
    "tex_2dmode_jacket_mirror_main",
    "mask_2dmode_jacket_nml_main",
    "mask_2dmode_jacket_mirror_main",
    "tex_2dmode_jacket_nml_l",
    "tex_2dmode_jacket_mirror_l",
    "tex_2dmode_jacket_nml_r",
    "tex_2dmode_jacket_mirror_r",
    "mask_2dmode_jacket_nml_r",
    "mask_2dmode_jacket_mirror_r",
    "bg_2dmode_default",
    "lane_base",
    "lane_line",
    "judgeLine",
    "simultaneousLine",
    "longNoteLine_0",
    "longNoteLine_1",
    "traceLine_eff_0",
    "traceLine_eff_1",
    "traceLine_eff_2",
    "traceLine_eff_3",
    "notes_normal",
    "notes_flick",
    "notes_crtc",
    "notes_long",
    "notes_trace_long",
    "notes_trace_flick",
    "notes_trace_long_crtc",
    "notes_friction_among_long",
    "notes_friction_among_crtcl",
    "notes_friction_among_flick",
    "notes_flick_arrow_06",
    "notes_flick_arrow_06_diagonal",
    "notes_flick_arrow_crtcl_06",
    "notes_flick_arrow_crtcl_06_diagonal",
    "hud_bg_scoreGauge",
    "hud_bg_lifeGauge",
    "hud_gauge_base_h16_dbl",
    "hud_bar_lifeGauge_gn",
    "hud_gauge_bar_ingame_freeLive_s",
    "hud_icon_heart_gn",
    "hud_btn_stop",
    "hud_meter_mark",
    "hud_S",
    "hud_A",
    "hud_B",
    "hud_C",
    "hud_score_S",
    "hud_score_A",
    "hud_score_B",
    "hud_score_C",
    "hud_score_D",
    "hud_txt_scoreRank_ingame_wh",
    "hud_txt_combo_pr",
    "hud_eff_combo",
}
for i in range(10):
    WANTED.add(f"hud_number_48px_{i}_wh")
    WANTED.add(f"hud_number_48px_shadow_{i}")
    WANTED.add(f"hud_number_combo_ap_154px_{i}_rbw")

ALIASES = {}
for w in WANTED:
    ALIASES[w.lower()] = w
    if w.startswith("hud_"):
        ALIASES[w[4:].lower()] = w


def unpack_apk_data(apk_path: str, data_dir: str) -> None:
    with zipfile.ZipFile(apk_path) as azf:
        for info in azf.infolist():
            if info.is_dir():
                continue
            if info.filename.startswith("assets/bin/Data/"):
                rel = info.filename[len("assets/bin/Data/"):]
                dst = os.path.join(data_dir, rel)
                os.makedirs(os.path.dirname(dst), exist_ok=True)
                with azf.open(info) as src_f, open(dst, "wb") as dst_f:
                    while True:
                        chunk = src_f.read(1024 * 1024)
                        if not chunk:
                            break
                        dst_f.write(chunk)


def extract_from_unity(path: str, out_dir: str, found: set[str]) -> None:
    env = UnityPy.load(path)
    for obj in env.objects:
        if obj.type.name not in ("Texture2D", "Sprite"):
            continue
        try:
            data = obj.read()
            name = getattr(data, "m_Name", None) or getattr(data, "name", "")
            if not name:
                continue
            canon = ALIASES.get(name.lower())
            if canon and canon not in found:
                img = data.image
                if img is not None:
                    img.save(os.path.join(out_dir, f"{canon}.png"))
                    found.add(canon)
        except Exception:
            pass


def main() -> None:
    if len(sys.argv) != 3:
        print("Usage: extract_sekai.py <xapk-or-apk-or-dir> <output-dir>", file=sys.stderr)
        sys.exit(2)
    src, out_dir = sys.argv[1], sys.argv[2]
    os.makedirs(out_dir, exist_ok=True)
    found: set[str] = set()

    lower = src.lower()
    if lower.endswith(".xapk"):
        with tempfile.TemporaryDirectory() as td:
            data_dir = os.path.join(td, "Data")
            os.makedirs(data_dir, exist_ok=True)
            with zipfile.ZipFile(src) as zf:
                for member in zf.namelist():
                    if member.lower().endswith(".apk"):
                        apk_path = zf.extract(member, td)
                        unpack_apk_data(apk_path, data_dir)
            extract_from_unity(data_dir, out_dir, found)
    elif lower.endswith(".apk"):
        with tempfile.TemporaryDirectory() as td:
            data_dir = os.path.join(td, "Data")
            os.makedirs(data_dir, exist_ok=True)
            unpack_apk_data(src, data_dir)
            extract_from_unity(data_dir, out_dir, found)
    else:
        extract_from_unity(src, out_dir, found)

    print(f"Extracted {len(found)}/{len(WANTED)} textures into {out_dir}")


if __name__ == "__main__":
    main()
