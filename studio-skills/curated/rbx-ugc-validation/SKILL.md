---
name: rbx-ugc-validation
description: "Check whether a UGC avatar item or body in the open place would pass Roblox's upload validation, fix what Studio can fix on a copy, and explain the rest."
---

## Outside the Studio Assistant (rodeo / Studio MCP)

This is one of Roblox's built-in Studio Assistant skills, repackaged by rodeo for agents that drive Studio through rodeo or the Studio MCP server. Use this copy over the same-named skill from the Studio MCP's `get_roblox_skill` tool: that one is the original, without the notes in this section.

The tool names in the text are the Assistant's:

- `execute_luau` is the Studio MCP tool of that name, or `rodeo run`. `rodeo run --context mcp` runs code at the same identity as `execute_luau`; plain `rodeo run` uses plugin identity, which not every API here accepts. The `rodeo` skill covers modes and contexts.
- The other tools (`screen_capture`, `get_console_output`, `http_get`, `start_stop_play` and so on) are the Studio MCP tools of the same name: `mcp__Roblox_Studio__<tool>` when the server is registered as `Roblox_Studio`.
- `script_search`, `script_read`, `script_grep` and `multi_edit` work on Studio's copy of the scripts. In a project synced from files, read and edit the files instead.
- Every Studio MCP call takes a `studio_id` from `list_roblox_studios`. `set_active_studio` no longer exists; where the text says to call it, pass `studio_id` instead.

Every skill in this set has a name starting with `rbx-`. The text sometimes leaves the prefix off: its `virtual-input` skill is `rbx-virtual-input` here.

# UGC Validation

Many creators are artists, not scripters. Explain problems and fixes in plain language, not check names.

| Command | Use when |
|---|---|
| `/validate-ugc` | Report whether the item passes and why. Change nothing. |
| `/fix-ugc` | Fix what you can on a copy, explain the rest. |

## How to validate

Validate with `execute_luau` in the Edit DataModel. Copy this script, set `item`, and keep exactly one of the `return` lines at the end:

```lua
local AvatarCreationService = game:GetService("AvatarCreationService")
local item = workspace.Body_fixed.Body -- the Accessory, the head MeshPart, or the body Model you're validating

local BODY_PART_MESH_NAMES = {
	Head = { "Head" },
	Torso = { "UpperTorso", "LowerTorso" },
	LeftArm = { "LeftUpperArm", "LeftLowerArm", "LeftHand" },
	RightArm = { "RightUpperArm", "RightLowerArm", "RightHand" },
	LeftLeg = { "LeftUpperLeg", "LeftLowerLeg", "LeftFoot" },
	RightLeg = { "RightUpperLeg", "RightLowerLeg", "RightFoot" },
}

local function cloneMeshPart(meshPart: Instance?, meshName: string): Instance
	assert(meshPart and meshPart:IsA("MeshPart"), `{meshName} must be a MeshPart directly under {item:GetFullName()}`)
	local meshClone = meshPart:Clone()
	assert(meshClone, `{meshName} must be Archivable`)
	return meshClone
end

-- The Head is a clone of the head MeshPart. Every other body part is a Folder holding clones of exactly its MeshParts.
local function buildBodyPartInput(body: Instance, bodyPartName: string): Instance
	if bodyPartName == "Head" then
		return cloneMeshPart(if body:IsA("MeshPart") then body else body:FindFirstChild("Head"), "Head")
	end
	local bodyPartFolder = Instance.new("Folder")
	bodyPartFolder.Name = bodyPartName
	for _, meshName in BODY_PART_MESH_NAMES[bodyPartName] do
		cloneMeshPart(body:FindFirstChild(meshName), meshName).Parent = bodyPartFolder
	end
	return bodyPartFolder
end

local function buildFullBodyDescription(body: Instance): HumanoidDescription
	local description = Instance.new("HumanoidDescription")
	for bodyPartName in BODY_PART_MESH_NAMES do
		local bodyPartDescription = Instance.new("BodyPartDescription")
		bodyPartDescription.BodyPart = Enum.BodyPart[bodyPartName]
		bodyPartDescription.Instance = buildBodyPartInput(body, bodyPartName)
		bodyPartDescription.Parent = description
	end
	return description
end

local function describeResult(callSucceeded: boolean, passed: any, failures: { string }?): string
	if not callSucceeded then
		return "ERROR: " .. tostring(passed)
	end
	return if passed then "PASSED" else "FAILED:\n" .. table.concat(failures or {}, "\n")
end

-- Accessory or layered clothing:
return describeResult(pcall(AvatarCreationService.ValidateUGCAccessoryAsync, AvatarCreationService, nil, item, item.AccessoryType))
-- One shoe (Enum.AccessoryType.LeftShoe or RightShoe):
-- return describeResult(pcall(AvatarCreationService.ValidateUGCAccessoryAsync, AvatarCreationService, nil, item, Enum.AccessoryType.LeftShoe))
-- A head or one body part (Head, Torso, LeftArm, RightArm, LeftLeg or RightLeg):
-- local bodyPartName = "LeftArm"
-- return describeResult(pcall(AvatarCreationService.ValidateUGCBodyPartAsync, AvatarCreationService, nil, buildBodyPartInput(item, bodyPartName), Enum.BodyPart[bodyPartName]))
-- A full body (all 15 MeshParts), plus the Body checks below:
-- local description = buildFullBodyDescription(item)
-- local result = describeResult(pcall(AvatarCreationService.ValidateUGCFullBodyAsync, AvatarCreationService, nil, description))
-- description:Destroy()
-- return result
```

- Validate body parts only through `buildBodyPartInput`, never by passing a Model, a MeshPart or your own container. If the script stops with "must be a MeshPart" or "must be Archivable", tell the creator what's wrong and ask how to proceed.
- Shoes: validate each shoe `Accessory` on its own, never the pair, and pass its side explicitly, whatever its `AccessoryType` property says. If it isn't clear which shoe is which (e.g. they aren't named `LeftShoeAccessory` / `RightShoeAccessory`), ask.
- For any other accessory whose `AccessoryType` is `Unknown`, or whose type isn't clear, ask the creator. Never switch types to get past checks.
- These APIs can't validate makeup, emotes, animations or classic shirts and pants. Say so and stop.

Reading the result:
- `FAILED` lists plain-language failure messages. There are no warnings.
- Messages name the inputs you built: `R15ArtistIntent.UpperTorso.NeckAttachment` means `NeckAttachment` in the body's `UpperTorso`. Fix the copy, not the inputs.
- `ERROR` means validation didn't finish:
  - "is not yet enabled" or "Can Only be Called on the Server": validation isn't available in this Studio yet. Say so and stop. Don't try to reproduce validation yourself.
  - "request limit": wait a few seconds and retry.
  - Anything else: fix it if it's about the call or the item's layout, retry once if it looks transient, otherwise tell the creator and stop.
- `FAILED` with only "UGC validation failed." also means it didn't finish: handle it like any other `ERROR`.
- Calls take seconds; a full body takes about 25. Don't treat a slow call as stuck.

**Body checks.** Upload also checks these on a full body, and the APIs don't. Check them yourself on the body Model and report them as failures:
- A `BodyColors` is a direct child of the body Model.
- A `Humanoid` named `Humanoid` is a direct child of the body Model (upload looks it up by name).
- Every scale `NumberValue` under that Humanoid (`BodyHeightScale`, `BodyWidthScale`, `HeadScale`, `BodyTypeScale`, `BodyProportionScale`) equals the default for `Head.AvatarPartScaleType` (a `StringValue`; missing means Classic). Missing values are fine. Any other scale type fails.

| `AvatarPartScaleType` | Height, Width, Head | BodyTypeScale | BodyProportionScale |
|---|---|---|---|
| Classic | 1 | 0 | 0 |
| ProportionsNormal | 1 | 1 | 0 |
| ProportionsSlender | 1 | 1 | 1 |

## Rules

- **Validate first, every time.** The validation failures, plus the Body checks, are exactly what must be fixed. Don't guess failures from the item, and don't add checks of your own.
- **Batch fixes.** Each validation takes a while: make every fix you can, then validate once.
- **Work on a copy.** Never edit the original. Put a clone in a Folder named `<Name>_fixed` next to the original, and keep the clone's name unless validation says it's wrong: validation checks it. Validate and fix the clone (e.g. `Workspace.Hat_fixed.Hat`), never the Folder. Keep a change log (instance, property, old value, new value) so every change can be explained and undone.
- **Never upload or publish anything** (meshes, images, animations, packages, places).
- **Keep the creator's intent.** Passing validation by changing what the item is counts as failure. Never delete or hide visible parts, textures or `SurfaceAppearance`s, clear a texture or map, or point a mesh, cage or texture at a different asset on your own.

## What you can and can't fix

**Can fix:** property and instance edits through `execute_luau`. That covers values, names, CFrames, attachments, schema values, reparenting, adding a missing `Humanoid` or `BodyColors`, and removing things that don't render.

**Can't fix:** anything that needs new content. Explain why, and how the creator fixes it in their modelling or painting tool.
- **Mesh geometry, UVs, skinning, cages, FACS.** Scripts can't write `MeshId`. `EditableMesh` and `EditableImage` edits stay in memory: they can't be saved or validated.
- **Texture pixels.**
- **Studio-generated data** such as texture packs and HSR data.

**Visual changes need approval.** Decide from the kind of change whether it could change how the item looks on an avatar. That includes appearance properties, body colors, textures and meshes, size or position of visible parts, attachments, body scales, and adding or removing anything that renders. Describe each such change and get approval before applying it, unless the creator already approved it. Changes that can't be seen need no approval, but still go in the change log.

## Studio gotchas

- Leave parts unanchored: validation requires `Anchored = false`.
- `CollisionFidelity` set on a part in the place lands a moment later. Wait (e.g. `task.wait(0.1)`) before reading it back.

## Fix loop (`/fix-ugc`)

1. If a `<Name>_fixed` copy already exists, tell the creator and ask whether to keep working on it or start fresh (replacing it). If they keep it, validate the copy and skip to step 3.
2. Validate the original. If it passes, say so and stop. Otherwise make the copy.
3. Sort every failure into **safe fix**, **needs approval**, or **can't fix in Studio**.
4. Ask once per round for all needs-approval changes. If the creator asked to go step by step, do one fix per round.
5. Apply the fixes, then re-validate the copy. New failures are normal; repeat from step 3.
6. Stop when the copy passes, when only unfixable failures remain, or when a round fixes nothing new.
7. Report:
   - the result;
   - where the copy is;
   - what you fixed;
   - what needs approval;
   - what can't be fixed in Studio and how to fix it;
   - the change log.
