# Extensions

Margrete 1.9.3 loads plugins: Windows x64 DLLs with a COM-style interface
(`research/research/04-plugin-sdk.md`). A Linux process cannot load them, so the port loads Lua 5.3
scripts in their place. The folder, the description files, the settings key, the menu and
dialog 570 stay as in Margrete. Only the DLL becomes a Lua file, and the SDK's interfaces become
Lua objects with the same method names.

Code: `margrete_extension` (catalog, Lua host, edit session), `margrete_app::shell::extensions`
(loading, menu commands, message boxes) and `margrete_app::shell::extension_dialog` (dialog 570).
The SDK sample, ported call for call, is in `samples/extensions/`.

## Installing

An extension is two files with the same name in `<app dir>/plugins`:

- `Name.ini` describes it. Every `*.ini` in the folder lists one extension, whether or not its
  Lua file exists.
- `Name.lua` is the script. It takes the place of `Name.dll`.

`<app dir>` is the folder of the program, or `MARGRETE_APP_DIR` when that is set.

Extentions > Manage Extentions lists the extensions. Checking one and pressing Confirm loads it.
A loaded extension stays loaded until the program ends, as in Margrete. The names of the enabled
extensions are stored in Settings > `Plugins`, each followed by `;`.

### The description file

The format is Margrete's: one section per language, read the way `GetPrivateProfileStringW` reads
it. The port reads `[en_US]`.

```ini
[en_US]
title=MargretePluginSample
desc=First line\nSecond line
dev=inonote
```

- `title` is shown in the dialog. The menu uses it when the script gives no `commandName`.
- `desc` is shown in the dialog. Each `\n` becomes a line break.
- `dev` is shown in the dialog.

Section and key names ignore ASCII case. Values are trimmed, and one pair of matching quotes
around a value is removed. A file that starts with a UTF-16 LE byte order mark is read as UTF-16
(Margrete's sample is saved this way). Any other file is read as UTF-8.

## The script

The script runs once when it is loaded. It must return a table:

```lua
return {
	commandName = "Insert a slide", -- optional; the menu falls back to the title
	invoke = function(ctx)
		-- ctx is the IMargretePluginContext
	end,
}
```

`invoke` runs each time its menu entry is chosen. Its return value is ignored, as in Margrete.
Each extension has its own Lua state, so globals persist between runs of the same extension. The
safe standard libraries are open, all but `debug`, the same set Script SLIDE gets. The global
`mp` holds the SDK constants.

Objects received in one `invoke` stop working when it returns. Using one later raises "the command
this object belongs to has returned".

### Objects and methods

The method names are the SDK's. Methods are called with `:`. Getters return their value and
setters return whether they succeeded, in place of the SDK's `HRESULT` and out-parameters. Indices
start at 0, as in the SDK.

| Object | Methods |
|---|---|
| context (`ctx`) | `getDocument()`, `getCurrentTick()`, `update()`, `messageBox(text, caption?)` |
| document | `getChart()`, `getUndoBuffer()` |
| undo buffer | `beginRecording()`, `commitRecording()`, `discardRecording()`, `undo()`, `redo()`, `canUndo()`, `canRedo()`, `isRecording()` |
| chart | `createNote()`, `getNotesCount()`, `getNote(i)`, `appendNote(note)`, `deleteNote(note)`, `offsetNotes(ticks)`, `createEvent(type)`, `appendEvent(event)`, `deleteEvent(event)`, `findEventTimelineSpeed(tick, timelineId)`, `findEventNoteSpeedModifier(tick)`, `findEventBpm(tick)`, `findEventBeatChange(bar)` |
| note | `getId()`, `getInfo()`, `setInfo(info)`, `getChildrenCount()`, `getChild(i)`, `getParent()`, `appendChild(note)`, `deleteChild(note)`, `clone()`, `replaceWith(note, sortParent?)`, `copyInfoTo(note)`, `getBaseNote()`, `offsetChild(ticks)`, `flipH(recursive?)` |
| event | `getId()`, `getType()`, `getInfo()`, `setInfo(info)`, `replaceWith(event)`, `copyInfoTo(event)` |

The `find…` methods and `getParent` return `nil` when there is nothing to return.

### Info tables

`getInfo` returns a table and `setInfo` takes one. A missing field reads as 0.

| Info | Fields |
|---|---|
| note (`MP_NOTEINFO`) | `type`, `longAttr`, `direction`, `exAttr`, `variationId`, `x`, `width`, `height`, `tick`, `timelineId`, `optionValue` |
| `TimelineSpeed` event | `timelineId`, `tick`, `speed` |
| `NoteSpeedModifier` event | `tick`, `speed` |
| `Bpm` event | `tick`, `bpm` |
| `BeatChange` event | `bar`, `beatsPerBar`, `beatUnit` |

### Constants

The `mp` table holds these SDK constants, with the SDK's names minus the `MP_` prefix:

- `NOTETYPE_TAP`, `EXTAP`, `FLICK`, `DAMAGE`, `HOLD`, `SLIDE`, `AIR`, `AIRHOLD`, `AIRSLIDE`,
  `AIRCRUSH` and `CLICK`.
- `NOTELONGATTR_NONE`, `BEGIN`, `STEP`, `CONTROL`, `CURVE_CONTROL`, `END` and `END_NOACT`.
- `NOTEDIR_NONE`, `AUTO`, `UP`, `DOWN`, `CENTER`, `LEFT`, `RIGHT`, `UPLEFT`, `UPRIGHT`,
  `DOWNLEFT`, `DOWNRIGHT`, `ROTATE_LEFT`, `ROTATE_RIGHT`, `INOUT` and `OUTIN`.
- `NOTEEXATTR_NONE`, `INVERT`, `HAS_NOTE` and `EXJDG`.
- `OPTIONVALUE_AIRCRUSH_TRACELIKE` and `OPTIONVALUE_AIRCRUSH_HEADONLY`.
- `EVENT_TIMELINESPEED`, `EVENT_NOTESPEEDMODIFIER`, `EVENT_BPM` and `EVENT_BEATCHANGE`.

The values of the `NOTE…` constants are the SDK's numbers. The `EVENT_…` values are the names
`createEvent` takes and `getType` returns: `"TimelineSpeed"`, `"NoteSpeedModifier"`, `"Bpm"` and
`"BeatChange"`.

## Differences from the plugin SDK

Each difference is either something a Lua script cannot do, or a check the port adds so that a
script cannot leave the chart in a state the editor cannot hold.

| Area | Margrete plugin | Lua extension | Reason |
|---|---|---|---|
| Module | `Name.dll`, exports `MargretePluginGetInfo` and `MargretePluginCommandCreate` | `Name.lua` returns `{ invoke, commandName }` | A Linux process cannot load Windows DLLs |
| SDK version | the loader refuses an unsupported SDK version ("This SDK version is not supported") | no check | A script has no compiled-in SDK version |
| Window handle | `getMainWindowHandle` for `MessageBoxW` and other Win32 calls | no window handle; `ctx:messageBox(text, caption)` | Scripts cannot make Win32 calls |
| Message boxes | shown while the command runs | queued and shown one after another once `invoke` returns | gpui shows prompts from the event loop; the command runs on it |
| `update` | redraws the view | does nothing | The view is drawn from the chart once the command returns |
| Event creation | `createEvent` takes the event's GUID | takes a name from `mp.EVENT_…` | Lua has no GUIDs; the names read better |
| Event type | the interface tells the kind | `event:getType()` added | Lua objects have no interface to query |
| `setInfo` on a note | takes any values | refuses a type or direction the chart cannot hold, with an error | The port's model stores them as enums |
| `appendNote`, `appendChild` | take any note | refuse a note that is already attached, has invalid info, or would form a loop; `appendChild` also refuses a top-level note | Avoids trees the editor cannot hold; Margrete checks none of this |
| `deleteChild` | detaches the child | also clears the child's parent link | So the child can be appended again |
| `undo`, `redo` while recording | applied | refused (return `false`) | The port's history has no step to apply mid-recording |
| Recording left open at return | stays open; the user's next edits join it | committed when `invoke` succeeded, discarded when it raised an error | The port's history has no open steps between commands |
| Changes outside a recording | applied without undo | become their own undo step | The port's history replays steps by note position; an unrecorded change could make an earlier step land on the wrong notes |
| Event order | not traced | each event list is sorted by position when the command returns | The rest of the editor expects sorted lists |
| Object ids | ids of the document | ids numbered per invocation | The chart model has no object ids |
| Errors | the DLL's code runs in the process unchecked | a Lua error stops the command; the changes it made are kept, an open recording is discarded, and a box shows the error | Errors must not crash the editor |
| Load error | "Failed to load plugin" with the `LoadLibraryW` error code as `0x%08X` | the same text with the Lua error in place of the code | A Lua error has no code |
| Description encoding | a file without a UTF-16 mark is read in the ANSI code page | read as UTF-8 | Linux has no ANSI code page |
| Folder order | the order `FindFirstFileW` returns, which on NTFS is by name ignoring case | sorted by name ignoring ASCII case | Linux folders have no fixed order |
| Language | the section of the UI language | always `[en_US]` | The port is in English only |

## Dialog 570

Manage Extentions is dialog 570 (`CDialogManagePlugins`). The layout comes from the dialog
resource in dialog units. These parts are not measured against the original under Wine and may
differ:

- The colors.
- The row height of the list (17 px).
- The tab order: the port's Tab moves between the list, Confirm and Cancel, and skips the
  read-only name, developer and description boxes.

## Screenshots

The port's shots use the sample in a scratch app folder. The clicks open the menu and the
dialog, choose and check the sample, confirm, then run it:

```sh
mkdir -p target/test-scratch/app/plugins
cp samples/extensions/MargretePluginSample.* target/test-scratch/app/plugins/
MARGRETE_APP_DIR=$PWD/target/test-scratch/app research/wine/shot-port.sh click:429,38 shot:ext-menu \
    click:478,88 screen:ext-dialog click:480,281 click:404,281 screen:ext-checked click:751,567 \
    click:429,38 shot:ext-menu2 click:478,59 screen:ext-message
rm -r target/test-scratch/app
```
