<p align="center">
  <img src="assets/plugin/logo.png" width="200" />
</p>

# rodeo

[![Latest release](https://img.shields.io/github/v/release/rodeo-rbx/rodeo?include_prereleases&label=latest)](https://github.com/rodeo-rbx/rodeo/releases)
[![Latest stable](https://img.shields.io/github/v/release/rodeo-rbx/rodeo?label=stable)](https://github.com/rodeo-rbx/rodeo/releases)

`rodeo` is a CLI for Roblox Studio, with access to the full Studio runtime plus a standard library for the host machine.

- Run code in any Studio mode (edit, run, play test, multiplayer test) at any identity: plugin, server, client, or the command bar
- Read and write host files, spawn processes, and pipe stdin/stdout, like any other language runtime
- Run Lune or Lute scripts with Roblox APIs via adapters
- Inspect and change a running play test's live module state
- Open a published place by ID or a local `.rbxl`, run a script in it, and save it back
- Run rodeo code without Studio on [ree](https://github.com/rodeo-rbx/roblox-engine-emulator), an emulated Roblox engine
- Bake Studio-only data into your repo: values (CFrames, buffers, …) as `.luau` modules, instances as `.rbxm`, `EditableImage`s as PNG, `EditableMesh`es as glTF or OBJ
- Export models as glTF/GLB, with their hierarchy, PBR textures, skinned rigs and animations, and import glTF scenes back as Models
- Load PNG, JPEG, glTF and OBJ files from disk into `EditableImage`s and `EditableMesh`es, with no upload
- Capture high-resolution viewport renders, as any device-simulator preset (phones, tablets, consoles, VR) or a custom size up to 7680×4320
- Capture microprofiler dumps
- Launch Studio with FFlag overrides, inline or from a JSON file
- Script Studio from Lune or TypeScript with [rodeo-client-lune](rodeo-client-lune) and [rodeo-client-ts](rodeo-client-ts), including multiplayer tests with several clients

> **Status:** macOS is fully supported, Windows works but may have some bugs, and Linux support via Vinegar is coming soon.

## Examples

### Open a place, run a script, close it

`--place` opens a place ID or a local file, runs the script against it, and closes it when done.

```bash
$ rodeo run --place 1234567890 --show-return --source "return game.Workspace.Name"
"Workspace"

$ rodeo run --place ./game.rbxl script.luau

# rodeo opens Studio in the background by default; --focus brings it to the front
$ rodeo run --place ./game.rbxl --focus script.luau
```

### Keep the place open

`--detach` leaves the Studio open after the run.

```bash
$ rodeo serve                 # terminal 1

$ rodeo run --place 1234567890 --detach --source "print('studio is up')"
studio is up

$ rodeo run --show-return --source "return game.PlaceId"
1234567890
```

### Pipe stdio between the terminal and Studio

Scripts read the terminal's stdin and write to its stdout.

```lua
-- greet.luau
local io = require("@rodeo/io")
local stream = require("@rodeo/stream")

local name = stream.read(io.stdin)
stream.write(io.stdout, `hello, {name}\n`)
```

```bash
$ echo "frank" | rodeo run greet.luau
hello, frank
```

### Run code on any DOM, at any identity, in any Studio mode
- `--mode edit|run|test|play`
- `--dom edit|server|client`
- `--context plugin|server|client|mcp|cmd`

| Flags | Runs (mode, DOM, identity) |
|-------|----------------------------|
| *(none)* | edit DOM, plugin identity (default) |
| `--mode edit` | edit DOM, plugin identity, after ending a running run/test/play session |
| `--context mcp` | edit DOM, StudioMCP identity (needs Studio's MCP server) |
| `--context cmd` | edit DOM, command-bar identity, for Studios launched with rodeo |
| `--mode run --context server` | run mode, server DOM, server identity |
| `--mode test --context server` | play test, server DOM, server identity |
| `--mode test --context client` | play test, client DOM, client identity |
| `--mode test --dom edit` | edit DOM, plugin identity, while a play test runs |
| `--mode play --context server` | multiplayer test, server DOM, server identity |
| `--mode play --dom client` | multiplayer test, client DOM, client identity |

A server/client run needs `--mode` — `--context server` alone resolves to edit mode (which has no server DOM) and errors, rather than silently transitioning the studio.

`--context` composes with `--dom-id <id>` to run at a chosen context on one
exact DOM (e.g. `--dom-id <id> --context mcp`). `--dom-id` / `--studio-id`
accept a unique id prefix (from `rodeo state`).

```bash
$ rodeo run --mode run --context server --show-return --source "return game:GetService('RunService'):IsRunning()"
true
```

### Access live module state in a play test

`--mode test --context client` runs at client identity in a play test. Instance requires resolve to the same modules your running game code is using, so you can mutate state in one run and read it back in the next.

```bash
$ rodeo run --mode test --context client --source '
local m = require(game.ReplicatedStorage.Counter)
m.value += 1
print("value is now", m.value)'
value is now 1

$ rodeo run --mode test --context client --show-return --source "return require(game.ReplicatedStorage.Counter).value"
1
```

Pass `--reload-requires` for the opposite: rodeo re-evaluates the require tree so the run gets its own freshly-initialized copies, isolated from the game's state.

### Export and import models

```bash
$ rodeo run --source '
local roblox = require("@rodeo/roblox")
roblox.exportInstances("map.rbxm", { workspace.Map })'

$ rodeo run --source '
local roblox = require("@rodeo/roblox")
local roots = roblox.importInstances("map.rbxm")
print(roots[1].ClassName, roots[1].Name)'
Model Map
```

`exportEditableScene` writes glTF/GLB instead, for Blender and other 3D tools, and returns a warning for each feature it approximated or dropped. `importEditableScene` brings a glTF scene back as one Model.

```bash
$ rodeo run --source '
local roblox = require("@rodeo/roblox")
roblox.exportEditableScene("chair.glb", { workspace.Chair })'

$ rodeo run --source '
local roblox = require("@rodeo/roblox")
local scene = roblox.importEditableScene("chair.glb")
scene.roots[1].Parent = workspace'
```

### Bake data into your source tree

`roblox.bake` writes a value to a `.luau` module. Roblox types round-trip through their constructors and buffers through `buffer.fromstring`, so the file is valid Luau you can `require` from other code — this is how you precompute runtime-only data (animation lengths, generated lookup tables) and commit it.

```bash
$ rodeo run --source '
local roblox = require("@rodeo/roblox")
local heights = buffer.create(6)
buffer.writeu16(heights, 0, 1000)
buffer.writeu16(heights, 2, 2000)
buffer.writeu16(heights, 4, 1500)
roblox.bake("dump.luau", {
	coins = 120,
	spawn = workspace.Map.Spawn.CFrame,
	heights = heights,
})'
```

```lua
-- dump.luau
return {
	["coins"] = 120,
	["heights"] = buffer.fromstring("\xE8\x03\xD0\x07\xDC\x05"),
	["spawn"] = CFrame.new(0, 5, 0, 0, 0, -1, 0, 1, 0, 1, 0, 0),
}
```

`--return dump.luau` does the same for a script's return value, once, when the run ends. A `--return` path that doesn't end in `.luau` is written as JSON.

### Run without Studio, on ree

`--ree` runs the script in [ree](https://github.com/rodeo-rbx/roblox-engine-emulator), an emulated Roblox engine, instead of a Studio. rodeo starts `ree` for that one run and answers the script's `@rodeo/*` calls itself: no serve, no Studio, no plugin install.

```bash
$ rodeo run --ree --show-return --source "print('hello') return workspace.Name"
hello
"Workspace"

# a server, with the project's Rojo roots mounted
$ rodeo run --ree="--roots game/shared;game/src" --context server test.luau
```

- ree is an edit session by default; `--context server` or `--context client` makes it a running server or client. Each run gets a new ree process, so nothing carries over between runs.
- A server alone has no players. `--ree="--run-context loopback"` makes a server and a client in one process, as a Studio play test has, and the script runs on the side its context names (`--context server`, `--context client`, or `--mode run --context plugin` for plugin code on the server). Add ree's `--boot-place-scripts` to have the place's own scripts run beside it.
- As in a Studio playtest, a server's or client's code runs as a game script, and `--mode test --context plugin` runs it as plugin code. rodeo runs ree's harness as a plugin (`--identity 5`), which needs a ree from upstream's 145639e on.
- The run's code in ree is the plugin's own, so `@rodeo/fs`, `io`, `stream`, `process`, return values and the Lune and Lute adapters work as in Studio. What needs an engine service works where ree emulates it: a member it does not emulate answers nil, and rodeo names it on stderr.
- Viewport captures, the device simulator, `roblox.importInstances` / `exportInstances`, `--context mcp|cmd`, `--place`, `--save` and `--profile` need a Studio.
- A script's waits on its own clock (`task.wait`, a Heartbeat) take no real time, and its waits on the host (a file, stdin) take none of its own. A run gets 3600 virtual seconds; `RODEO_REE_SECONDS` sets that.
- ree's own options go after an `=`, as one string: `--ree="--roots game/shared;game/src --offline"`. It is split into words and handed to `ree run` as they are; quotes keep a word with spaces together (`--ree="--roots 'my game/src'"`), and a backslash is itself. A script's `@rodeo run` directive can carry the same.
- `ree` is found through `RODEO_REE`, else on PATH, and must have the host call: a build of [rodeo-rbx/roblox-engine-emulator](https://github.com/rodeo-rbx/roblox-engine-emulator) (`cargo build --release`), which has no releases of its own; upstream's releases have no host call.

## State

`rodeo state` shows what's connected right now as tables joined by a short studio id: the studios split by origin, their DOMs, and the runs executing on them.

```bash
$ rodeo state
LOCAL
 ID        MODE  SOURCE_PATH    WORKING_PATH                    STATUS
 68298c7b  edit  ./MyGame.rbxl  .rodeo/.temp/rodeo-<uuid>.rbxl  connected

UPLOADED
 ID        MODE  PLACE           STATUS
 9aec44bb  test  Place1 (12345)  connected

DOMS
 ID        KIND    STUDIO    USER
 2a32ef67  edit    9aec44bb  -
 f37d718d  server  9aec44bb  -
 b8f11a11  client  9aec44bb  revvy02 (902015375)

RUNS
 ID            STATE    MODE  KIND    CONTEXT  DOM       STUDIO
 b0ec4d9a103b  running  test  client  client   b8f11a11  9aec44bb
```

- **LOCAL**: Studios opened from a place file, showing the file you asked for and the working copy Studio actually has open.
- **UPLOADED**: Studios opened from a place id.
- **DOMS**: one row per DataModel, linked to its studio. Client DOMs show the player.
- **RUNS**: each run joined to the DOM and studio it runs on, with its resolved route.

Scope a run to a studio with `--studio-id <id>`. `rodeo kill <id>` takes either a run id or a studio id, and `rodeo save <studio-id>` commits a Studio's place back to its source file. Ids change each launch, so read them from `rodeo state` rather than hardcoding. Add `--json` for the raw snapshot.

Every command resolves its port as `--port`, then `RODEO_PORT`, then 44872. Serves on different ports are independent — each installs its own plugin file — so projects can pin a rodeo version and a port together in `.mise.toml` and run different versions side by side.

## Docs

**[rodeo-rbx.github.io/rodeo](https://rodeo-rbx.github.io/rodeo/)**

- [CLI reference](https://rodeo-rbx.github.io/rodeo/cli/)
- [@rodeo standard library](https://rodeo-rbx.github.io/rodeo/getting-started/runtime-usage/)

## Companion tools

- **[rbx-microprofiler](https://github.com/rodeo-rbx/rbx-microprofiler)** — view + diff Roblox microprofiler dumps captured via `rodeo run --profile`.

## Agentic workflows

rodeo is a CLI first tool. Coding agents are trained heavily on the terminal, e.g. spawning processes, piping stdio, running several at once, and rodeo is a Roblox Luau runtime built to be driven that way. `rodeo run` behaves like any other language runtime: it reads stdin, streams stdout as the script runs, takes arguments, returns a value, and exits with a status code. An agent can start many runs at once, keep long-lived ones in the background, and compose them with ordinary shell tooling.

This is the direction Anthropic points to in [Code execution with MCP](https://www.anthropic.com/engineering/code-execution-with-mcp): calling tools one at a time — each a round trip that loads definitions up front and passes every intermediate result back through the model's context — doesn't scale, while having the model write and execute code instead is faster and dramatically cheaper (they measure up to ~98% less context overhead). A tool call blocks the agent loop until it returns; a process the agent launches keeps running concurrently and streams as it goes. `rodeo` is that process: the complete Studio runtime, in every execution context, behind a single command.
