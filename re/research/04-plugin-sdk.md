# 04 - Margrete plugin SDK

Repos (org MargreteSDK): https://github.com/MargreteSDK/MargretePluginSample (sample) and the SDK header repo (listed via `gh repo list MargreteSDK`).
Saved: header `raw/sdk_hdr/include/MargretePlugin.h` (12.8 KB, COM-style interfaces with GUIDs, stdcall exports,
MargretePluginGetInfo / MargretePluginCommandCreate), sample `raw/sdk/` (DllMain.cpp/.h, MargretePluginCommandImpl.cpp/.h).
Plugin API surface seen in sample: chart->createNote, MP_NOTEINFO setInfo, appendChild, chart->appendNote,
undoBuffer->beginRecording()/commitRecording(), findEventBpm/createEvent/appendEvent, ctx->update().
Manual page: raw/site/text/margrete__extention__plugin.txt. Read the header file for exact signatures.
