-- MargretePluginSample as a Lua extension: the command of the DLL sample from the Margrete
-- plugin SDK (MargretePluginCommandImpl.cpp), call for call.
--
-- Copy this file and MargretePluginSample.ini into <app dir>/plugins, then enable it under
-- Extentions > Manage Extentions.

local command = {}

function command.invoke(ctx)
	local doc = ctx:getDocument()
	local chart = doc:getChart()
	local undoBuffer = doc:getUndoBuffer()

	local currentTick = ctx:getCurrentTick()

	undoBuffer:beginRecording()

	-- insert slide with air
	do
		local slideBegin, slideStep, slideEnd, air =
			chart:createNote(), chart:createNote(), chart:createNote(), chart:createNote()

		local noteInfo = {
			type = mp.NOTETYPE_SLIDE,
			longAttr = mp.NOTELONGATTR_BEGIN,
			x = 4,
			width = 4,
			tick = currentTick,
			timelineId = 0,
		}
		slideBegin:setInfo(noteInfo)

		noteInfo.longAttr = mp.NOTELONGATTR_STEP
		noteInfo.x = 8
		noteInfo.tick = currentTick + 480
		slideStep:setInfo(noteInfo)

		noteInfo.longAttr = mp.NOTELONGATTR_END
		noteInfo.x = 6
		noteInfo.tick = currentTick + 480 * 2
		slideEnd:setInfo(noteInfo)

		noteInfo.type = mp.NOTETYPE_AIR
		noteInfo.direction = mp.NOTEDIR_UPLEFT
		air:setInfo(noteInfo)

		-- put air into slideEnd
		slideEnd:appendChild(air)

		-- put slide children into slideBegin
		slideBegin:appendChild(slideStep)
		slideBegin:appendChild(slideEnd)

		-- put slideBegin into the chart
		chart:appendNote(slideBegin)

		-- put air-crush; the C++ sample reuses its struct, so the AIR direction carries over
		local airCrushBegin, airCrushEnd = chart:createNote(), chart:createNote()

		noteInfo.type = mp.NOTETYPE_AIRCRUSH
		noteInfo.longAttr = mp.NOTELONGATTR_BEGIN
		noteInfo.x = 2
		noteInfo.width = 4
		noteInfo.height = 100
		noteInfo.tick = currentTick + 1440
		noteInfo.optionValue = 480 -- interval
		noteInfo.timelineId = 0
		airCrushBegin:setInfo(noteInfo)

		noteInfo.longAttr = mp.NOTELONGATTR_END
		noteInfo.tick = noteInfo.tick + 480
		noteInfo.x = 6
		noteInfo.width = 8
		noteInfo.height = 0
		noteInfo.timelineId = 0
		airCrushEnd:setInfo(noteInfo)

		airCrushBegin:appendChild(airCrushEnd)
		chart:appendNote(airCrushBegin)
	end

	-- insert bpm event
	do
		local bpmInfo = { tick = currentTick, bpm = 240.0 }

		local bpm = chart:findEventBpm(bpmInfo.tick)
		if bpm then -- if a bpm event exists on the tick we want to put
			bpm:setInfo(bpmInfo)
		else -- otherwise create
			bpm = chart:createEvent(mp.EVENT_BPM)
			bpm:setInfo(bpmInfo)
			chart:appendEvent(bpm)
		end
	end

	undoBuffer:commitRecording()

	ctx:update()

	ctx:messageBox("Inserted some objects!", "MargretePluginSample")

	return true
end

return command
