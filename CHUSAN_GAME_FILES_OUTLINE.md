# CHUNITHM (`chusan`) Game Files Outline & Lumina Implementation Audit

Complete inventory of the CHUNITHM Mate Plus (`SDHD` v2.55.0) game directory (`/home/polaris/Documents/Chunithm Mate Plus`), explaining what every directory and file type does in the arcade game, what Lumina currently reads or implements, and what remains untouched.

> **Legend**
> - **Implemented** — Parsed and actively rendered/played in Lumina's runtime or export pipeline.
> - **Partial** — Some files or fields are parsed/used; remaining files or features are listed explicitly.
> - **Inspector Only** — Can be opened/inspected in Lumina's `Tools > SurfRide (.srd) Previewer`, but not wired into gameplay/editor UI.
> - **Untouched** — Not read or used by Lumina at all.

---

## 1. Top-Level Directory Layout

| Path | What It Does in CHUNITHM | Lumina Status |
|---|---|---|
| `App/bin/` | Main arcade executables (`chusanApp.exe`, `amdaemon.exe`), middleware DLLs, firmware updaters, INI/JSON runtime configs, and launcher hooks. | **Untouched** (used only for offline reverse engineering; `JudgeTiming.ini` / `project.conf` not parsed at runtime). |
| `App/data/` | Core base game assets: `A000/` content catalog, `surfboard/` UI, `svo/` 3D note/field meshes, `acroarts/` VFX/counters, `dds/` note ribbons, `uvc/` UV animations, `sound/` SE/voice/BGM banks, `db/` binary lookup tables, `hard/` keychip stub. | **Partial** — Gameplay HUD, notes, stages, VFX, charts, BGM, and core hit SE are implemented; non-gameplay screens, voices, DB tables, movies, fonts, LED, and Emote data are untouched. |
| `options/` | Incremental content update packs (`A001`–`A011`, plus `AOO5` in this dump) that add/override entries from `App/data/A000/` by numeric ID. | **Partial** — `resolve_chunithm_roots` in [installation.rs](crates/chunithm/chunithm-game-data/src/installation.rs) scans `options/A<digits>` (`A001`..`A011`) for `stage`, `frame`, `namePlate`, `trophy`, `chara`, `skill`, `music`, `cueFile`, and `ddsImage`. Note: `options/AOO5` (letter `O` instead of `0`) is skipped by the `A<digits>` filter. |
| `amfs/` | Arcade cabinet non-volatile storage (`ICF1` image control file, `sysfile.dat` cabinet settings/bookkeeping, `emoney/` payment data). | **Untouched** (arcade cabinet hardware/storage only). |
| `chunithmunlocker-windows-amd64.exe`, `webpatcher-main/` | Third-party community unlocker & binary patcher tools bundled alongside the dump (not official SEGA game files). | **Untouched** (not applicable). |

---

## 2. `App/bin/` — Executables, DLLs, & Config Files

| File / Folder | What It Does in CHUNITHM | Lumina Status |
|---|---|---|
| `chusanApp.exe` | Main CHUNITHM game executable (Direct3D 9, SurfRide UI engine, AcroArts particle/3D engine, CRI Atom audio, chart/judgment/skill/gameplay state machines). | **Untouched at runtime** (reverse-engineered to match rendering, camera, HUD timeline, note geometry, and SE behavior). |
| `amdaemon.exe` | SEGA ALL.Net / Aime / bookkeeping / credit / e-money / network daemon. | **Untouched** (arcade service daemon). |
| `JudgeTiming.ini` | Master timing window tables (`TAP`, `EXT`, `HLD`, `SLD`, `FLK`, `AIR`, `AHD`, `ASL`, `ALD`, `DMG` for `EASY`/`HARD` modes in 60 fps frames: `FAST_MIS..LATE_MIS`, `FAST_JCR..LATE_JCR`, etc.). | **Untouched** — Lumina uses auto-play judgment triggers in preview/export rather than loading `JudgeTiming.ini`. |
| `project.conf` | Game version (`CHUNITHM NEW 2.55.0`), GameID (`SDHD`), option mount path, and dump/log paths. | **Untouched**. |
| `config_common.json`, `config_client.json`, `config_server.json`, `config_sp.json`, `config_cvt.json`, `config_hook.json*`, `segatools.ini*`, `port_setting*.reg` | `amdaemon` network/cabinet mode configs, Segatools hook settings, and serial port registry entries. | **Untouched** (arcade cabinet/launcher plumbing). |
| `cg.dll`, `cgD3D9.dll`, `d3d9.dll` | NVIDIA Cg shader compiler/runtime and D3D9 wrapper (`d3d9.dll` is DXVK/hooked). | **Untouched** (Lumina uses native WGPU + CPU rasterizer). |
| `emotedriver.dll` | M2 E-mote 2D skeletal live-portrait animation runtime (used for animated character/mate portraits). | **Untouched** — Lumina renders static character bust/icon `.dds` textures instead of E-mote rigs. |
| `aime_rw_adapterMD.dll`, `aime_firm/`, `fut_Nu_bd15093-06.exe`, `pxUpdateIoFirm.exe`, `hwvalue.exe`, `hid.dll`, `hidfix/` | Aime card reader, touch slider board (`BD15093-06`), LED/USB I/O firmware updaters, and hardware utilities. | **Untouched** (arcade hardware). |
| `thincahttpclient.dll`, `thincapayment2.dll`, `thincatcapclient.dll`, `ca.pem` | Japanese e-money (Thinca) payment client libraries and TLS CA bundle. | **Untouched** (arcade payment). |
| `chusanhook_x86.dll`, `chusanhook_x64.dll`, `inject_x86.exe`, `inject_x64.exe`, `launch.bat`, `launch.sh`, `debug-launch.sh`, `msvcp110.dll*`, `msvcr110.dll*`, `DEVICE/`, `appdata/`, `am_resources/`, `original_configs/`, `pfx/`, `tfps-res-pro/` | Segatools hooks, Wine prefix, logs, and runtime wrappers. | **Untouched**. |

---

## 3. `App/data/A000/` & `options/A*/` — Content Catalogs (59 Categories)

All game data packs share the same `<category>/<category><id>/<Category>.xml` structure. Below is every single directory in `App/data/A000/` (plus extra categories in `options/A001`–`A011`):

### 3.1 Implemented / Partially Implemented Categories

| Directory | Contents (`A000`) | What It Does in CHUNITHM | Lumina Implementation & Gaps |
|---|---|---|---|
| `music/` | 1,668 songs (`6,600 .c2s`, `1,670 .xml`, `1,668 .dds`) | Song metadata (`Music.xml`: title, artist, sort name, genre, jacket `.dds`, `cueFile` ID, default stage ID, World's End tag/stars, chart difficulty constants & `.c2s` paths) and chart files. | **Implemented** ([music.rs](crates/chunithm/chunithm-game-data/src/music.rs), [c2s.rs](crates/chunithm/chunithm-charting/src/c2s.rs), [shell/chart_browser_dialog.rs](crates/lumina/lumina-editor/src/shell/chart_browser_dialog.rs)). *Untouched fields*: `releaseTagName`, `worksName`, `rightsInfoName`, `disableFlag`, `lockType`, `enableFlag` per fumen, `firstLock`. |
| `cueFile/` | 1,689 items (`1,689 .xml`, `1,689 .acb`, `1,689 .awb`) | Per-song CRI Atom BGM containers (`.awb` holds HCA/ADX audio streams; `.acb` holds cue metadata, preview start/end loop points, and track gain). | **Partial** — Lumina resolves `musicXXXX.awb` and decodes stream 0 to cached WAV ([music_stream.rs](crates/chunithm/chunithm-audio/src/music_stream.rs), [shell.rs](crates/lumina/lumina-editor/src/shell.rs)). *Untouched*: `.acb` metadata (song preview slice timestamps, cue gain/AISAC) and `CueFile.xml`. |
| `stage/` | 122 stages (`244 .afb`, `123 .xml`, `122 .dds`) | 3D gameplay backgrounds (`st_*.afb`), stage-specific note highways (`nf_*.afb`), lane divider line color (`notesFieldLineColor`), and stage preview thumbnails (`.dds`). | **Implemented** ([catalog.rs](crates/chunithm/chunithm-game-data/src/catalog.rs), [assets/stage.rs](crates/chunithm/chunithm-rendering/src/assets/stage.rs)). *Untouched*: stage thumbnail `.dds` preview in preferences dropdown (only stage names are listed). |
| `chara/` | 2,456 characters (`2,457 .xml`) | Character definitions (`Chara.xml`: name, `works`, default `ddsImage` IDs for base + rank-up illustrations, default skill, illustrator credit). | **Partial** — Loads character name and default `ddsImage` ID ([catalog.rs](crates/chunithm/chunithm-game-data/src/catalog.rs)). *Untouched*: rank-up/alternate illustration slots (`addImages1..9`), `works` grouping, default skill link, illustrator/flavor text. |
| `ddsImage/` | 3,285 entries (`9,855 .dds`, `3,285 .xml`) | Three-size character art packs (`_00` full bust, `_01` medium/cut-in, `_02` small icon). | **Implemented** — Loads bust, cut-in, and icon `.dds` for selected character ([installation.rs](crates/chunithm/chunithm-game-data/src/installation.rs), [play_screen.rs](crates/chunithm/chunithm-interface/src/play_screen.rs)). |
| `skill/` | 26 skills (`27 .xml`, `26 .txt`) | Gameplay skills (`Skill.xml` + `SkillSort.xml` + `infoTxtFile` `.txt` with `$c[RRGGBBAA]` rich-text markup, version badge, limit count, and gameplay gauge/damage/score modifiers). | **Partial** — Parses `Skill.xml`, `SkillSort.xml`, and level-1 description `.txt` for HUD badge + pre-chart skill cut-in ([skills.rs](crates/chunithm/chunithm-game-data/src/skills.rs), [play_screen.rs](crates/chunithm/chunithm-interface/src/play_screen.rs)). *Untouched*: skill gameplay simulation (gauge boost, life/damage rules, score bonus, skill triggers mid-chart, skill levels > 1). |
| `frame/` | 7 frames (`8 .xml`, `7 .dds`) | Decorative border frame overlays around the play screen (`Frame.xml` + `.dds`). | **Implemented** — Scanned and selectable in preferences ([catalog.rs](crates/chunithm/chunithm-game-data/src/catalog.rs)). |
| `namePlate/` | 872 plates (`873 .xml`, `872 .dds`) | Player profile nameplate banners rendered in `L_Playing_player` (`NamePlate.xml` + `.dds`). | **Implemented** ([catalog.rs](crates/chunithm/chunithm-game-data/src/catalog.rs), [play_screen.rs](crates/chunithm/chunithm-interface/src/play_screen.rs)). |
| `trophy/` | 8,303 trophies (`8,305 .xml`, `87 .dds`, `1 .rbcmd`) | Player title/trophy plates (rarity `0..=10` text trophies plus 87 custom image trophies). | **Implemented** — Supports primary/secondary cycling, rarity plates, and dual-row `608×148` image trophies ([catalog.rs](crates/chunithm/chunithm-game-data/src/catalog.rs), [play_screen.rs](crates/chunithm/chunithm-interface/src/play_screen.rs)). |
| `avatarAccessory/` | 825 items (`1,650 .dds`, `826 .xml`) | 7-slot penguin avatar customization parts (Wear, Head, Face, Skin, Item L/R, Front, Back) + shop preview icons. | **Partial** — Only loads the 7 hardcoded default accessory IDs (`01100001`..`01700001`) in [catalog.rs](crates/chunithm/chunithm-avatar/src/catalog.rs). *Untouched*: `AvatarAccessory.xml` catalog scanning and user-selectable avatar customization across all 825 accessories. |

### 3.2 Completely Untouched `A000/` & `options/` Categories (49 Categories)

| Category | Contents (`A000` / `options`) | What It Does in CHUNITHM | Why Untouched / Notes |
|---|---|---|---|
| `font/` | 6 `.rfz` (`RFO_SEGAKAKUGOTHIC_DB_{14,18,24,32,60,240}pt.rfz`) | SEGA proprietary compressed raster/bitmap fonts (`SEGAKAKUGOTHIC DB`) used by SurfRide `T_*` text casts (`TextSlot` rendering). | **Untouched** — Lumina renders SurfRide text slots with system/bundled TrueType fonts via GPUI (`paint_surfride_text_slots`) instead of parsing `.rfz`. |
| `ddsFieldWall/` | 3 items (`3 .dds`, `3 .xml`) | Optional "Field Wall" darkening curtain textures positioned over the upper portion of the note highway (Play Option: Field Wall). | **Untouched** — Relevant gameplay play-option visual not yet wired. |
| `gauge/` | 3 items (`3 .xml`) | Clear gauge bar parameters (`gauge000031/32/34`: normal/course/hard gauge thresholds & colors). | **Untouched** — Lumina uses fixed clear-gauge fill math in [play_screen.rs](crates/chunithm/chunithm-interface/src/play_screen.rs). |
| `iniFile/` | 5 items (`5 .ini`, `5 .xml`) | Difficulty/variant judgment timing overrides (`JudgeTimingLv1/2/3.ini`, `JudgeTimingAir.ini`, `JudgeTimingLv2Air.ini`). | **Untouched**. |
| `systemVoice/` | 70 items (`70 .dds`, `71 .xml`) | Selectable announcer/character system voices (preview thumbnails + voice IDs mapped to `chu.acb` / voice banks). | **Untouched** — No announcer/system voice playback in Lumina. |
| `movie/` + `options/A010/Movie/` | 3 encrypted `.enc` videos (`MOVIE_Melodiniq.enc`, `MOVIE_Younithm.enc`, `5022.enc`) + `Movie.xml` | Attract-mode / OP / song BGA movies (encrypted CRI Sofdec2 `.usm` streams). | **Untouched** — No `.enc` decryption or video BGA playback. |
| `shader/` | `shadercollect.xml` | Precompiled shader collection manifest for D3D9/Cg. | **Untouched** (D3D9 specific). |
| `led/` | 17 items (`17 .led`, `17 .xml`) | Cabinet billboard/air-tower RGB LED light sequences (`CHU_LED_Billborad_*.led`). | **Untouched** (arcade cabinet LED hardware). |
| `emotedata/` | 3 `.emtbytes` (`yuni`, `navi`, `exyear`) | M2 E-mote animated live-2D character models (mascot/navigator rigs). | **Untouched** (requires E-mote runtime). |
| `emoteChara/`, `emoteScene/`, `emoteScript/`, `emoteTimelineDiff/`, `emoteTimelineMain/` | 7 / 89 / 246 / 168 / 264 `.xml` | M2 E-mote character choreography, dialogue scripts, and facial/pose animation timelines. | **Untouched**. |
| `mate/` | 3 items (`58 .txt` lipsync, `4 .xml`, `3 .dds`, `3 .emtbytes`) | CHUNITHM Mate (v2.55) mascot/companion E-mote characters, thumbnails, and lip-sync scripts. | **Untouched**. |
| `mapIcon/` | 84 items (`84 .dds`, `85 .xml`) | Player map icons (equipped icons displayed on World Map / online matching). | **Untouched**. |
| `ddsMap/` | 4 items (`4 .dds`, `4 .xml`) + more in `options/A001..A006, AOO5` | Background/tile artwork for World Map areas. | **Untouched**. |
| `map/`, `mapArea/`, `mapBonus/` (`options/A001..A006, AOO5`) | XML definitions | Progression maps, step distances, bonus conditions, and unlock rewards. | **Untouched** (progression/meta-game). |
| `course/`, `courseRule/` | 73 courses, 78 rules (`.xml`) | Class Emblem / Course Mode 3-song gauntlets and life/MISS rules. | **Untouched**. |
| `charaWorks/` | 204 items (`206 .xml`) | Franchise/IP groupings for character browser filtering. | **Untouched**. |
| `rightsInfo/` | 302 items (`302 .dds`, `303 .xml`) | Copyright notice banners displayed on song select/loading screens. | **Untouched**. |
| `linkedVerse/` | 14 items (`15 .xml`) | Linked VERSE gate/unlock mode event definitions. | **Untouched**. |
| `unlockChallenge/` (`options/A001`) | XML definitions | Unlock Challenge boss-track gate rules. | **Untouched**. |
| `symbolChat/` | 129 items (`130 .xml`) | Online matching quick-chat stamps/stickers. | **Untouched**. |
| `ticket/` | 24 items (`24 .png`, `25 .xml`) | Paid boost/ULTIMA/map tickets and artwork. | **Untouched**. |
| `avatarAccessoryGacha/`, `battleEvent/`, `battleRatingRange/`, `battleRules/`, `chargeItem/`, `cmission/`, `cmissionInfo/`, `cpu/`, `cpuMusicTable/`, `dailyBonus/`, `dailyBonusPreset/`, `event/`, `gameTable/`, `loginBonus/`, `loginBonusPreset/`, `loginChallenge/`, `present/`, `quest/`, `ranking/`, `releaseTag/`, `reward/`, `shop/`, `timeTable/`, `achievementPattern/` | 24 XML-only progression/event/online/economy catalogs | Arcade economy, online national matching, CPU rivals, login/daily bonuses, missions, quests, presents, shop, leaderboards, release version tags, and schedules. | **Untouched** (arcade progression/live-ops systems). |

---

## 4. `App/data/surfboard/` — SurfRide `.srd` UI Files (93 `.srd` + 371 `.dds` + 93 `.h`)

All **93 `.srd` files** can be opened and inspected in Lumina's `Tools > SurfRide (.srd) Previewer...` ([preview.rs](crates/chunithm/chunithm-surfride/src/preview.rs), [shell/surfride_preview_dialog.rs](crates/lumina/lumina-editor/src/shell/surfride_preview_dialog.rs)). Note that the `.h` files alongside each `.srd` are C++ enum headers generated by SEGA's SurfRide exporter (scene/layer/animation/cast IDs) and are not needed at runtime.

### 4.1 Wired Into Lumina's Gameplay HUD (`11 / 93` `.srd` files)

Loaded in [play_screen.rs](crates/chunithm/chunithm-interface/src/play_screen.rs):
1. `play/musicInfo/CHU_UI_Playing_00_v10.srd` — Top score/combo/clear-gauge bar, track/difficulty/jacket info card, `L_Playing_start` track-start banner, `L_Playing_finish` / Full Combo / All Justice / Clear end banners.
2. `play/musicInfoChara/CHU_UI_Playing_01_v10.srd` — Left character bust card (`L_Playing_character`), pre-chart skill activation cut-in (`L_Playing_skill_cutin`), and embedded skill badge reference (`L_SkillData`).
3. `common/playerData/CHU_UI_PlayerData_00_v10.srd` — Top-left player card (`L_Playing_player`: nameplate, level, rating with rainbow/color aura, team emblem, trophy, character icon).
4. `common/commonAvatar/CHU_UI_Common_Avatar_Position_00.srd` — Bottom-left penguin avatar (`L_Common_Avatar_00` / `L_Avatar_Position_00`: idle/fever aura, animated feet/body/accessories).
5. `common/trophyRank/CHU_UI_Character_title_rank_00_v10.srd` — Trophy rarity background plates & shimmer effect.
6. `common/versionLogo/CHU_UI_Common_VersionLogo_00.srd` — Version logo emblem.
7. `common/transition/CHU_UI_Transition_00_v10.srd` — Scene transition curtain animations.
8. `common/commonBackGround/CHU_UI_Common_BK_00_v11.srd` — Common UI background backdrop (used on result screen).
9. `play/result/CHU_UI_Result_00_v10.srd` — Post-chart result screen main layout, rank badge, score breakdown, character slide-in.
10. `play/result/CHU_UI_Result_01_v10.srd` — Result screen judgment detail / sub-panel elements.
11. `play/result/CHU_UI_Result_05_v10.srd` — Result screen clear/FC/AJ/award badges & overlays.

*(Partial gaps inside these 11 files: `C_ticket`, `C_emblem`, and `C_emote_body` casts are hidden; skill trigger mid-song banner animations and `CHU_UI_Result_02_v10.srd` multiplayer/online result overlays are not wired.)*

### 4.2 Inspector-Only / Not Wired Into Lumina Runtime (`82 / 93` `.srd` files)

| Group | `.srd` Files | What They Do in CHUNITHM |
|---|---|---|
| **Gameplay-Adjacent (Potentially Useful)** | `play/musicSupport/CHU_UI_Support_info_00_v10.srd`, `play/musicTutorial/CHU_UI_Tutorial_00_v10.srd`, `play/result/CHU_UI_Result_02_v10.srd`, `play/totalResult/CHU_UI_TotalResult_00_v10.srd`, `play/select/CHU_UI_Select_00_v10.srd`, `play/musicSort/CHU_UI_Sort_00_v12.srd`, `play/characterDetail/CHU_UI_Character_Detail_00_v10.srd`, `play/userBox/CHU_UI_Userbox_00_v10.srd`, `shader/CHU_UI_Shader_ExtParam_00_v12.srd` | Mid-play support/guide overlays, interactive tutorial UI, extra result panels, end-of-credit Total Result, Song Select wheel & sorting, Character Detail, UserBox customization, and SurfRide shader parameter definitions (`ExtParam`). |
| **Attract / Entry / Boot** | `advertise/CHU_UI_Advertise_00_v10.srd`, `advertiseInfo/CHU_UI_Advertise_common_00_v10.srd`, `avatarCutin/CHU_UI_Entry_AvatarCutIn_00.srd`, `entry/CHU_UI_Entry_00_v10.srd`, `entry/CHU_UI_LoginChallenge_00.srd`, `entryload/CHU_UI_Entry_load_00_v10.srd`, `initialize/CHU_UI_Initialize_00_v10.srd`, `loginbonus/CHU_UI_LoginBonus_00_v15.srd`, `musicRanking/CHU_UI_Ranking_00_v10.srd`, `nameentry/CHU_UI_NameEntry_00_v10.srd`, `error/CHU_UI_Error_00_v10.srd`, `system/CHU_UI_System_00_v10.srd`, `testMode/CHU_UI_TestMode_00_v10.srd` | Boot/init, attract screen, Aime login, login bonus/challenge, name entry, song rankings, error screens, operator Test Mode. |
| **Common Dialogs & Chrome** | `common/beltMessage/CHU_UI_Common_waiting_00_v10.srd`, `common/button/CHU_UI_Common_01_v10.srd`, `common/commonDialog/CHU_UI_Common_dialog_01_v10.srd`, `common/commonEmoneyDialog/CHU_UI_Common_dialog_Emoney_00.srd`, `common/commonGetDialog/CHU_UI_Common_Get_dialog_00.srd`, `common/commonPopup/CHU_UI_Common_Popup_00.srd`, `common/dailyBonus/CHU_UI_Common_DailyBonus_00.srd`, `common/movie/CHU_UI_Common_movie_00.srd`, `common/musicConfirmDialog/CHU_UI_OnlineMatching_Dialog_00.srd`, `common/netBattleConfirmDialog/CHU_UI_OnlineMatching_RankDialog_00.srd`, `common/sysDialog/CHU_UI_Common_dialog_00_v10.srd`, `common/sysInfo/CHU_UI_Common_00_v10.srd`, `common/time/CHU_UI_Time_00_v10.srd`, `common/tips/CHU_UI_Tips_dialog_00_v10.srd`, `common/transition/CHU_UI_LinkedVERSE_Transition_00.srd`, `common/transition/CHU_UI_MateGarden_Transition_00.srd` | Shared popups, timers, credit/network status bars, tips, item-get dialogs, e-money dialogs, and mode-specific transitions. |
| **List Selectors (Map / Skill / Ticket)** | `play/listSelect/CHU_UI_ListSelect_Common_00.srd`, `play/selectMap/*` (5 files), `play/selectSkill/*` (3 files), `play/selectTicket/*` (4 files) | Map, Skill, and Ticket selection carousels and confirmation modals. |
| **Course / Map / Duel / Quest / Mission / Continue** | `play/courseInfo/CHU_UI_CourseData_00_v11.srd`, `play/selectCourse/CHU_UI_CourseSelect_00_v11.srd`, `play/resultCourse/CHU_UI_CourseResult_00_v11.srd`, `play/mapInfo/CHU_UI_MapData_00_v11.srd`, `play/resultDuel/CHU_UI_Duel_00_v13.srd`, `play/resultQuest/CHU_UI_QuestResult_00_v12.srd`, `play/mission/CHU_UI_Mission_00.srd`, `play/playerInfo/CHU_UI_Player_00_v10.srd`, `play/gameContinue/CHU_UI_Continue_00_v10.srd`, `play/gameOver/CHU_UI_Gameover_00_v10.srd`, `play/taikaiPlay/CHU_UI_TournamentMode_00_v14.srd`, `play/unlockChallengeInfo/*` (2 files) | Course mode, World Map progress, Duel/Quest/Mission/Tournament UI, Unlock Challenge, Continue, and Game Over screens. |
| **Online Matching / National Battle** | `play/avatarAccessoryGacha/CHU_UI_OnlineMatching_AvatarGauge_00.srd`, `play/battleReward/CHU_UI_OnlineMatching_PlayReward_00.srd`, `play/netBattleNextMusic/CHU_UI_OnlineMatching_InfoNext_00.srd`, `play/netBattleVs/CHU_UI_OnlineMatching_VS_00.srd`, `play/result/CHU_UI_OnlineMatching_MidtermResult_00.srd`, `play/resultBattle/CHU_UI_OnlineMatching_Result_00.srd`, `play/resultBattleRank/CHU_UI_OnlineMatching_Result_01.srd` | 4-player online matching VS screens, midterm/final battle results, avatar gacha gauge, and rank points. |
| **Linked VERSE & Mate Garden** | `play/linkedVerse/*` (5 files), `play/mateGarden/*` (4 files) | Linked VERSE gate/navigation UI and CHUNITHM Mate Garden companion room UI. |
| **LED Preview Sheets** | `led/lightGate/CHU_LED_LightGate_00_v10.srd`, `led/touchSlider/CHU_LED_Slider_00_v10.srd` | SurfRide-driven light patterns rendered to the cabinet's touch slider & air-sensor LED strips. |

---

## 5. `App/data/svo/` — 3D Note & Playfield Meshes (457 `.svo` files)

| Prefix / File | Count | What It Does in CHUNITHM | Lumina Status |
|---|---|---|---|
| `chu_goalline_v10.svo` | 1 | 3D glowing judge line bar across the playfield. | **Implemented** ([assets/files.rs](crates/chunithm/chunithm-rendering/src/assets/files.rs), [assets/note_models.rs](crates/chunithm/chunithm-rendering/src/assets/note_models.rs)). |
| `chu_barline_{color}_v10.svo` | 10 | Measure barlines in 10 stage colors (`blue`, `green`, `navy`, `olive`, `orange`, `purple`, `red`, `skyblue`, `white`, `yellow`). | **Implemented** ([assets/note_models.rs](crates/chunithm/chunithm-rendering/src/assets/note_models.rs)). |
| `chu_notesfield_line_{color}_{02,04,08,16}_v10.svo` | 40 | Lane divider guides in 10 colors × 4 subdivision densities (`02`, `04`, `08`, `16` lanes). | **Partial** — Lumina loads only the `_04_` density (`10/40` files) and draws divider quads manually rather than switching between `02/04/08/16` guide densities from the Guide Line play option. |
| `ntt_tap_01..16.svo` | 16 | Red TAP note 3D meshes (widths 1–16 lanes). | **Implemented**. |
| `ntt_extap_01..16.svo` | 16 | Gold ExTAP note 3D meshes with sparkle/glow overlay (widths 1–16). | **Implemented** (paired with `ntt_extap_nml.uvc`). |
| `ntt_extap_noeff_01..16.svo` | 16 | Gold ExTAP meshes *without* the animated effect layer (used when ExTAP effects are disabled or simplified). | **Untouched**. |
| `ntt_flick_01..16.svo` | 16 | Blue/silver FLICK note 3D meshes (widths 1–16). | **Implemented**. |
| `ntt_hold_01..16.svo`, `ntt_holdend_01..16.svo` | 32 | Orange HOLD head & end cap 3D meshes (widths 1–16). | **Implemented**. |
| `ntt_slide_01..16.svo`, `ntt_slideend_01..16.svo`, `ntt_ahtapend_01..16.svo` | 48 | Blue SLIDE head, end cap, and Air-Hold/Slide end cap 3D meshes (widths 1–16). | **Implemented**. |
| `ntt_dmg_01..16.svo` | 16 | Dark-blue electric DAMAGE note 3D meshes (widths 1–16). | **Implemented** (paired with `ntt_dmg.uvc`). |
| `ntt_airup_01..16{,_pnk}.svo`, `ntt_airuptilt_01..16{,_pnk}.svo` | 64 | Green (and inverted pink `_pnk`) AIR-UP straight & tilted arrow meshes (widths 1–16). | **Implemented** (paired with `ntt_airup.uvc`). |
| `ntt_airdw_01..16{,_grn}.svo`, `ntt_airdwtilt_01..16{,_grn}.svo` | 64 | Magenta (and inverted green `_grn`) AIR-DOWN straight & tilted arrow meshes (widths 1–16). | **Implemented**. |
| `ntt_ahact_01..16.svo`, `ntt_ahsdw_01..16.svo` | 32 | Floating AIR-ACTION / AIR-HOLD action bars (`ntt_ahact`) and ground shadow projections (`ntt_ahsdw`, widths 1–16). | **Implemented** (paired with `ntt_ahact.uvc` and `ntt_ahsdw.uvc`). |
| `ntt_airladtop_01..16.svo`, `ntt_airlad_01..16.svo` | 32 | AIR-CRUSH (`AirLadder`) opaque head bar (`ntt_airladtop`) and translucent step bars (`ntt_airlad`) with dual-texture multiply aurora (`ntt_airlad.uvc`, widths 1–16). | **Implemented** (1:1 single-pass `TexturedDualMultiply` + opaque head bar). |
| `ntt_ahtap_01..16.svo` | 16 | Air-Hold ground tap/anchor bar meshes (widths 1–16). | **Untouched**. |
| `ntt_ahline.svo`, `ntt_ahline_pink.svo`, `ntt_ahlinetop.svo`, `ntt_ahlinetop_pink.svo` | 4 | 3D mesh versions of Air-Hold/Air-Slide vertical guide posts and top caps. | **Untouched** — Lumina renders vertical guide posts directly as textured quads using `App/data/dds/ntt_ahline*.dds`. |
| `ntt_ahroof_01..16{,_pink}.svo` | 32 | 3D mesh versions of Air-Hold/Air-Slide floating roof segments (widths 1–16, green & pink). | **Untouched** — Lumina builds dynamic curved roof ribbons directly using `App/data/dds/ntt_ahroof*.dds`. |
| `ntt_airarch_bar.svo` | 1 | Legacy/unused Air-Arch bar mesh. | **Untouched**. |
| `ntt_airladgrd_04.svo` | 1 | Legacy/unused Air-Ladder ground bar mesh (confirmed NOT instantiated by `AirLadderNote_v17::init` in `chusanApp.exe:0xc4fd40`). | **Untouched** (matches game). |

---

## 6. `App/data/acroarts/` — AcroArts `.afb` Scenes (63 `.afb` files)

| File(s) | Count | What They Do in CHUNITHM | Lumina Status |
|---|---|---|---|
| `CHU_EF_Tap_bomb_v10.afb`, `CHU_EF_Tap_reaction_v10.afb`, `CHU_EF_Tap_KeyBeam_v10.afb`, `CHU_EF_Tap_text_v10.afb` | 4 | Tap hit burst, slider reaction flash, vertical lane keybeam, and `JUSTICE CRITICAL / JUSTICE / ATTACK / MISS` floating judgment text. | **Implemented** ([assets/files.rs](crates/chunithm/chunithm-rendering/src/assets/files.rs), [assets/hit_effect_scenes.rs](crates/chunithm/chunithm-rendering/src/assets/hit_effect_scenes.rs)). |
| `CHU_EF_Tap_reaction_v20.afb`, `CHU_EF_Flick_reaction_v20.afb` | 2 | v20 alternate slider reaction effects (only used as fallback if `v10` is absent). | **Untouched at runtime** (`v10` always exists first in `App/data/acroarts/`). |
| `CHU_EF_Flick_bomb_v10.afb`, `CHU_EF_Flick_reaction_v10.afb` | 2 | Flick hit burst and reaction flash. | **Implemented**. |
| `CHU_EF_Slide_Keep_v10.afb` | 1 | Continuous sparkle loop while holding a Hold or Slide. | **Implemented**. |
| `chu_ef_exnt_nml.afb`, `chu_ef_exbg_{nml,down,center,horizontalLeft,horizontalRight,horizontalOut,rotLeft,rotRight}.afb` | 9 | ExTAP note-level starburst (`exnt`) and all 8 directional background curtain/streak effects (`exbg`). | **Implemented**. |
| `chu_ef_air_bomb_{01,02,03,04,06,08,16}.afb`, `chu_ef_airdown_bomb_{01..16}.afb` | 14 | Width-matched Air-Up and Air-Down burst effects. | **Implemented**. |
| `chu_ef_airhold_section_{01..16}.afb`, `CHU_EF_Airhold_Keep_v10.afb`, `CHU_EF_Airhold_Action_End_v10.afb`, `CHU_EF_Airhold_Float_v10.afb`, `CHU_EF_Airhold_Normal_End_v10.afb`, `CHU_EF_Airhold_Bounce_v10.afb`, `CHU_EF_AirBounce_KeyBeam_v10.afb`, `CHU_EF_AirBounce_BombFin_v10.afb`, `CHU_EF_Airhold_Sonicwave01_v10.afb`, `CHU_EF_Airhold_Success_v10.afb`, `CHU_EF_Airhold_Success_Goalline_v10.afb`, `CHU_EF_Tap_textAirAction_v10.afb` | 18 | Full Air-Hold, Air-Slide, and Air-Action ("Air-Bounce") VFX suite (floating ring, keep loop, section pulses, bounce text/keybeam/sonicwave, completion burst). | **Implemented**. |
| `chu_ef_airlad_bombfin.afb` | 1 | Air-Crush (`AirLadder`) hit burst effect. | **Implemented**. |
| `chu_ef_dmg_notes_lightning_v110.afb`, `chu_ef_dmg_notes_lightning_bg_v110.afb` | 2 | Damage note hit lightning foreground & background effects. | **Implemented**. |
| `chu_count_combo.afb`, `chu_count_chain.afb`, `chu_count_score.afb`, `chu_count_border.afb` | 4 | In-field central counter meshes & digit atlases (Combo, Chain, Score, Clear Border). | **Implemented** (loaded for central field counter display). |
| `chu_count_combo_s.afb`, `chu_count_score_s.afb`, `chu_count_border_s.afb` | 3 | Compact/small (`_s`) counter variants (used when Fast/Late or split field info mode is enabled). | **Untouched**. |
| `nf_gamecamera.afb` | 1 | Authoritative gameplay 3D camera rig (27.5° FOV, eye/target coordinates). | **Hardcoded equivalent** — Camera math in [raster.rs](crates/lumina/lumina-graphics/src/raster.rs) matches `nf_gamecamera.afb * 16.0`, but the `.afb` file itself is not parsed at runtime. |
| `ColorFilter120FPS.afb` | 1 | Post-processing color-grading / 120 fps tone filter scene. | **Untouched**. |
| `st_effect_use_list.afb` | 1 | Manifest/test AcroArts scene referencing shared stage effect assets. | **Untouched**. |

---

## 7. `App/data/dds/` (16 files) & `App/data/uvc/` (8 files)

### `App/data/dds/`
| File | What It Does in CHUNITHM | Lumina Status |
|---|---|---|
| `chu_notes_holdjoint_v10.dds` | Hold note body ribbon texture. | **Implemented**. |
| `chu_notes_slidejoint_v10.dds`, `chu_notes_slide_line_v10.dds`, `chu_notes_slidejoint_effect_v10.dds` | Slide ribbon body, glowing center guide line, and active-hold glow overlay. | **Implemented**. |
| `chu_notes_slide_line.dds` | Older (pre-v10) slide center line texture. | **Untouched** (`_v10` used instead). |
| `chu_notes_airhold_slidejoint_v10.dds` | Air-Hold / Air-Slide ribbon joint texture. | **Implemented**. |
| `ntt_ahline.dds`, `ntt_ahline_pink.dds`, `ntt_ahroof.dds`, `ntt_ahroof_pink.dds` | Green (normal) and pink (inverted/special) Air-Hold/Air-Slide vertical guide lines and floating roofs. | **Implemented**. |
| `ntt_ahline_sky.dds`, `ntt_ahroof_sky.dds` | Sky-blue Air-Hold/Air-Slide variant textures (used for specific color/mode variants). | **Untouched**. |
| `ntt_airlad_line.dds` | 16-row Air-Crush trace line color atlas (`64×64` RGBA8888). | **Implemented** (1:1 row mapping & half-width `31.36` / `15.68`). |
| `chu_notes_fieldjoint_v10.dds`, `chu_notes_fieldjoint_v10_white_BC1.dds` | Playfield rail/joint textures (used for field overlay/brightness variants). | **Untouched**. |
| `ntt_airtrain_04.dds` | Legacy/unused Air-Train note texture. | **Untouched**. |

### `App/data/uvc/`
| File | What It Does in CHUNITHM | Lumina Status |
|---|---|---|
| `ntt_extap_nml.uvc` | UV scroll animation for ExTAP sparkle overlay. | **Implemented**. |
| `ntt_dmg.uvc` | UV scroll animation for Damage note electricity. | **Implemented**. |
| `ntt_airup.uvc` | UV scroll animation for Air-Up arrows. | **Implemented**. |
| `ntt_ahact.uvc` | UV scroll animation for Air-Action bars. | **Implemented**. |
| `ntt_ahsdw.uvc` | UV scroll animation for Air-Hold ground shadows. | **Implemented**. |
| `ntt_airlad.uvc` | UV scroll animation for Air-Crush aurora (`ntt_airlad_effEx.dds`). | **Implemented**. |
| `chu_mark_number_v10.uvc`, `chu_mark_number_countup_v10.uvc` | UV frame/scroll animations for central field counter numbers (`chu_count_*`). | **Untouched** — Lumina sets digit UVs procedurally rather than driving them via `.uvc`. |

---

## 8. `App/data/sound/` — CRI Atom Audio Bank (`chu.acb` / `chu.awb` / `chu.acf`)

`chu.acb` (50 MB) + `chu.awb` (108 MB) contain **939 audio cues** (documented in `chu.h`), with global DSP/bus/AISAC routing in `chu.acf` (`chu_acf.h`).

### Implemented (`13 / 939` cues)
Decoded directly from `chu.acb` in [sound_bank.rs](crates/chunithm/chunithm-audio/src/sound_bank.rs) (with ADX decryption, CRI `Op 31` biquad EQ, CRI `Op 32` bandpass, and monophonic choke for Air-Crush):
- `se_touch_answer` (guide click)
- `se_touch_tap_jcritical_action` (Tap)
- `se_touch_chara_laser` (ExTap)
- `se_touch_flick_jcritical` (Flick)
- `se_touch_slide_jcritical` (Slide/Hold)
- `se_air_cut_up`, `se_air_cut_down` (Air Up / Down)
- `se_air_hold_in`, `se_air_hold_beat` (Air Hold / Air Action)
- `se_air_cut_break` (Air Crush)
- `se_touch_tap_attack_action`, `se_touch_tap_miss`, `se_touch_nontap_miss` (Attack / Miss)

### Untouched (`926 / 939` cues + `chu.acf`)
- **Alternate Tap/Judge/Append SE (`SE_TOUCH_*`: 49 total, 36 unused)** — Play Option alternate tap sound skins (`PlayOptionJudgeSeTap`), separate JUSTICE / ATTACK / CRITICAL sound variants, and hold/slide loop cues.
- **Skill / Result / UI SE (`SE_SKILL_*`: 15, `SE_RESULT_*`: 34, `SE_SELECT_*`: 32, `SE_SYSTEM_*`: 29, `SE_ENTRY_*`: 19, `SE_MAP_*`: 37, `SE_ONLINE_*`: 35, `SE_MATE_*`: 21, `SE_LVRS_*`: 13, `SE_COURSE_*`: 12, `SE_DUEL_*`: 10, `SE_ARS_*`: 7, etc.)** — Pre-chart skill cut-in activation SFX, Full Combo / All Justice / Clear fanfare, track-start stinger, and menu clicks are not played in Lumina.
- **Menu / Result BGM (`BGM_RESULT_*`: 12, `BGM_ENTRY_*`: 12, `BGM_TOTALRESULT_*`: 11, `BGM_LVRS_*`: 4, `BGM_ONLINE_*`: 3)** — Result screen plays silently instead of `BGM_RESULT_*`.
- **Voice Banks (`VO_LVRS_*`: 182, `VO_ONLINE_*`: 156, `VO_TUTORIAL_*`: 90, `VO_SYSTEM_*`: 57, `VO_CHAT_*`: 50)** — Announcer calls ("Full Combo!", "All Justice!", "New Record!", countdowns, tutorial narration, symbol-chat voices).
- **`chu.acf` / `chu_acf.h`** — CRI Atom global DSP bus routing, limiter/compressor settings, category ducking, and AISAC real-time control curves.

---

## 9. `App/data/db/` — Binary Database Tables (176 `.bin` + `ModelTableRecord.bin.json`)

**Status: 100% Untouched at runtime.** Lumina currently uses values reverse-engineered from `chusanApp.exe` and asset inspection instead of loading `App/data/db/*.bin` directly.

| Functional Group | Tables in `App/data/db/` | What They Define |
|---|---|---|
| **Play Options (34 tables)** | `PlayOption*TableRecord.bin` (`Speed`, `FieldColor`, `FieldWallPosition`, `GuideLine`, `GuideSound`, `NotesThickness`, `JudgePos`, `JudgeTimingOffset`, `PlayTimingOffset`, `JudgeSeTap`, `JudgeSound*`, `JudgeAppendSe`, `JudgeAttack/Critical/Justice`, `HardJudge`, `MirrorFumen`, `SkillSoundAction`, `TrackSkip`, `FieldInfo`, `Rating`, `PlayerLv`, etc.) | Every in-game gameplay customization option, step values, defaults, and labels. |
| **Scoring, Rating & Judging (12 tables)** | `RatingCalcTbl`, `RatingCalcValue`, `RatingColor`, `RatingCorrectionChange`, `RatingEffectColor`, `ScoreAward`, `ScoreGaugeNum`, `ScoreRank`, `NotesJudgeResult`, `NotesEffect`, `NotesCharaEffect`, `NotesSkillType`, `SkillCategory`, `TrophyRank` | Exact rating math breakpoints, rating aura color tiers, rank cutoffs (`SSS+`..`D`), gauge segment counts, and note-to-VFX/skill bindings. |
| **Asset & Engine Registries (12 tables)** | `AcroartsTableRecord`, `FieldLineFileTableRecord`, `FontTableRecord`, `LayerTableRecord`, `ModelSetTableRecord`, `ModelSortModeTableRecord`, `ModelTableRecord` (+ `.json`), `MotionTableRecord`, `SurfFileTableRecord`, `TextureTableRecord`, `EmoteDataTableRecord`, `MonitorFpsTableRecord` | Master ID-to-filename registries for `.afb`, `.svo`, `.srd`, `.dds`, `.rfz`, `.emtbytes`, and render layer ordering. |
| **Sound Tables (6 tables)** | `SoundAisac`, `SoundCh`, `SoundCue0`, `SoundCue1`, `SoundCueLabel`, `SoundCueSheet` | Audio channel limits/stop-before-play slots, cue sheet bindings, and AISAC curves. |
| **Song Select & Folders (13 tables)** | `MusicCustom`, `MusicDif`, `MusicFilter`, `MusicFolder*` (10 tables), `MusicLabel`, `CourseDif`, `CharaFilter*`, `MapFilter` | Difficulty colors, folder sort/filter rules, clear/combo/chain folder lamps. |
| **Tutorial (15 tables)** | `Tutorial*TableRecord.bin`, `TeachState`, `TeachType`, `Tips*` | Interactive tutorial phases, autoplay timings, penguin prompts, and loading-screen tips. |
| **Hardware, Cabinet & Network (70+ tables)** | `TouchSliderLed/PosX/PosY`, `TapeLed`, `PhotoSensor`, `UsbioPwm`, `Bd15093`, `FirmFile`, `Dipswitch`, `MachineType`, `SysButton`, `TestButton`, `Ts16Button`, `TestModeMessage`, `Collab*` (14 tables), `CommonDialog*` (7 tables), `Error*`, `Game*`, `BattleRank`, `MatchRankPoint`, `AvatarPoint`, `NameEntry`, `UserBox`, `JapanRegion`, `NetworkIcon`, etc. | Cabinet touch/IR/LED hardware calibration, operator test mode, local/online cab-to-cab matching, and arcade menus. |

---

## 10. High-Value Unimplemented Items (Prioritized for Lumina)

Excluding arcade-only hardware/live-ops systems (Aime, e-money, ALL.Net, USBIO LEDs, online matching, World Map progression), the remaining game files that directly impact **chart previewing, customization, and video export parity** are:

1. **Pre-chart / Result / Skill Audio (`App/data/sound/chu.acb`)**:
   - Play `SE_SKILL_*` during the pre-chart skill cut-in, `SE_RESULT_*` / `VO_SYSTEM_*` ("Full Combo", "All Justice", "Clear") on finish banners, and `BGM_RESULT_*` on the result screen.
   - Support selectable tap sound skins (`PlayOptionJudgeSeTap` -> alternate `SE_TOUCH_*` cues).
2. **Avatar Accessory Catalog (`A000/avatarAccessory/` + `options/A001/avatarAccessory/`)**:
   - Scan all 825+ `AvatarAccessory.xml` items instead of only loading the 7 hardcoded default accessories (`01100001`..`01700001`), letting users customize Wear/Head/Face/Skin/Item/Front/Back in Preferences.
3. **Guide Line Density & Field Wall Play Options (`svo/chu_notesfield_line_*_{02,04,08,16}_v10.svo` & `A000/ddsFieldWall/`)**:
   - Support switching between 2/4/8/16 lane guide densities and rendering the configurable Field Wall curtain overlay.
4. **Authentic Game Fonts (`A000/font/*.rfz`)**:
   - Decode SEGA's `RFO_SEGAKAKUGOTHIC_DB_*.rfz` bitmap fonts so SurfRide `T_*` text slots (song title, artist, player name, skill description) match cabinet typography identically instead of using fallback TrueType fonts.
5. **Option Pack Folder Matching (`options/AOO5`)**:
   - `resolve_chunithm_roots` in [installation.rs](crates/chunithm/chunithm-game-data/src/installation.rs) currently only scans `options/A<digits>`, skipping `options/AOO5` (if present with letter `O`) or non-numeric option folders.
6. **Direct `.acb` Metadata for `cueFile/`**:
   - Read `cueFile/*.acb` for official song preview loop timestamps and per-song BGM gain rather than assuming raw stream 0 at unity gain.
7. **Compact Field Counters & Fast/Late (`acroarts/chu_count_*_s.afb`) + `dds/ntt_ahline_sky.dds` / `ntt_ahroof_sky.dds` + `svo/ntt_extap_noeff_*.svo`**:
   - Support the smaller counter mode, sky-blue air-hold variant, and no-effect ExTAP toggle.
8. **Optional DB Table Parsing (`App/data/db/*.bin`)**:
   - Reading `RatingColorTableRecord.bin`, `ScoreRankTableRecord.bin`, `SoundChTableRecord.bin`, and `PlayOption*TableRecord.bin` directly would eliminate hardcoded constants if newer game versions change table values.
