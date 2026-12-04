--!strict
-- StudCraft Import: a Roblox Studio plugin that builds a GUI exported by StudCraft.
--
-- In StudCraft (or headless): run the command `studcraft.export.roblox` on a frame and save its
-- `json` result as a file (e.g. ShopGui.json). In Studio: Plugins tab -> StudCraft -> Import GUI,
-- pick the file. The GUI is built in StarterGui (a GUI with the same name is replaced) as one undo
-- step. Only GUI classes are created, so an export file can never add scripts to a place.
--
-- Install: copy this file to %LOCALAPPDATA%\Roblox\Plugins and restart Studio (studio-plugin/README.md).

local ChangeHistoryService = game:GetService("ChangeHistoryService")
local HttpService = game:GetService("HttpService")
local Selection = game:GetService("Selection")
local StarterGui = game:GetService("StarterGui")
local StudioService = game:GetService("StudioService")

local FORMAT, VERSION = "studcraft.roblox-gui", 1

-- The only classes an export may create.
local ALLOWED = {
	ScreenGui = true, Frame = true, TextLabel = true, TextButton = true, ImageLabel = true,
	ImageButton = true, ScrollingFrame = true, CanvasGroup = true, UICorner = true, UIStroke = true,
	UIGradient = true, UIPadding = true, UIListLayout = true, UIGridLayout = true, UIScale = true,
	UIAspectRatioConstraint = true, UISizeConstraint = true, UITextSizeConstraint = true,
}

-- A JSON value from the export as a Roblox value (see crates/studcraft-export/src/json.rs).
local function decode(v: any): any
	if type(v) ~= "table" then
		return v
	end
	local t = v[1]
	if t == "Color3" then
		return Color3.new(v[2], v[3], v[4])
	elseif t == "UDim" then
		return UDim.new(v[2], v[3])
	elseif t == "UDim2" then
		return UDim2.new(v[2], v[3], v[4], v[5])
	elseif t == "Vector2" then
		return Vector2.new(v[2], v[3])
	elseif t == "Enum" then
		return (Enum :: any)[v[2]][v[3]]
	elseif t == "ColorSequence" then
		local keys = {}
		for i = 2, #v do
			local k = v[i]
			table.insert(keys, ColorSequenceKeypoint.new(k[1], Color3.new(k[2], k[3], k[4])))
		end
		return ColorSequence.new(keys)
	elseif t == "NumberSequence" then
		local keys = {}
		for i = 2, #v do
			table.insert(keys, NumberSequenceKeypoint.new(v[i][1], v[i][2]))
		end
		return NumberSequence.new(keys)
	elseif t == "Font" then
		return Font.new("rbxasset://fonts/families/" .. v[2] .. ".json", (Enum.FontWeight :: any)[v[3]], (Enum.FontStyle :: any)[v[4]])
	end
	error("unknown value type " .. tostring(t))
end

-- Builds one instance and its children; `report` collects what could not be set.
local function make(node: any, parent: Instance?, report: { string }): Instance?
	if not ALLOWED[node.class] then
		table.insert(report, "skipped class " .. tostring(node.class))
		return nil
	end
	local inst = Instance.new(node.class)
	inst.Name = tostring(node.name)
	for key, raw in node.props or {} do
		local ok, err = pcall(function()
			(inst :: any)[key] = decode(raw)
		end)
		if not ok then
			table.insert(report, ("%s.%s: %s"):format(inst.Name, key, tostring(err)))
		end
	end
	for _, child in node.children or {} do
		make(child, inst, report)
	end
	inst.Parent = parent
	return inst
end

-- Builds an export document (the decoded JSON) in StarterGui. Returns the GUI and the report.
local function build(doc: any): (Instance?, { string })
	local report = {}
	if type(doc) ~= "table" or doc.format ~= FORMAT then
		return nil, { "not a StudCraft GUI export" }
	end
	if (tonumber(doc.version) or 0) > VERSION then
		return nil, { "made by a newer StudCraft; update this plugin" }
	end
	if type(doc.gui) ~= "table" or doc.gui.class ~= "ScreenGui" then
		return nil, { "the export has no ScreenGui" }
	end
	local gui = make(doc.gui, nil, report)
	if gui then
		local old = StarterGui:FindFirstChild(gui.Name)
		if old then
			old:Destroy()
		end
		gui.Parent = StarterGui
	end
	return gui, report
end

local function importFile()
	local ok, file = pcall(function()
		return StudioService:PromptImportFile({ "json" })
	end)
	if not ok or not file then
		return
	end
	local decoded, doc = pcall(function()
		return HttpService:JSONDecode((file :: any):GetBinaryContents())
	end)
	if not decoded then
		warn("StudCraft: the file is not valid JSON")
		return
	end
	local recording = ChangeHistoryService:TryBeginRecording("StudCraft import")
	local gui, report = build(doc)
	if recording then
		ChangeHistoryService:FinishRecording(recording, Enum.FinishRecordingOperation.Commit)
	end
	for _, line in report do
		warn("StudCraft: " .. line)
	end
	if gui then
		Selection:Set({ gui })
		print(("StudCraft: built StarterGui.%s (%d warnings)"):format(gui.Name, #report))
	end
end

-- `plugin` exists only when Studio loads this file as a plugin; elsewhere (tests) only `build` runs.
local host: Plugin? = plugin
if host then
	local toolbar = host:CreateToolbar("StudCraft")
	local button = toolbar:CreateButton("StudCraftImport", "Build a GUI exported by StudCraft (JSON file) in StarterGui", "rbxasset://textures/ui/GuiImagePlaceholder.png", "Import GUI")
	button.ClickableWhenViewportHidden = true
	button.Click:Connect(importFile)
end

return build
