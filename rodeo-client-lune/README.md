# rodeo-client-lune

Lune client for [rodeo](https://github.com/rodeo-rbx/rodeo). Connects to a `rodeo serve` and drives Roblox Studio from a Lune script: open Studios, switch modes, run Luau on any DOM and collect its output and return value, and run multiplayer tests.

## Install

```
pesde add rvy/rodeo
```

The package is released with rodeo and shares its version. It needs the `rodeo` CLI on `PATH`, since the client reaches the serve through a `rodeo` subprocess. It also refuses to connect when the serve is a different rodeo build from that `rodeo`; `RODEO_SKIP_VERSION_CHECK=1` overrides this.

## Usage

```luau
-- with a `pkg` alias for ./lune_packages in .luaurc
local rodeo = require("@pkg/rodeo")

-- Waits until the serve is reachable (30s by default). With no `port`, it
-- uses RODEO_PORT, then 44872: the same serve `rodeo run` would use.
local client = rodeo.connect({})
local studio = client.getLocalStudio().openFile("game.rbxl", { background = true })

local r = studio.runCode({ source = "return game.PlaceId", showReturn = true })
print(r.ok, r["return"])

-- A play test, then a run on its client DOM
studio.setMode("test")
if studio.clientDom then
	local c = studio.clientDom.runCode({ source = "return game.Players.LocalPlayer.Name", showReturn = true })
	print(c["return"])
end
studio.setMode("edit")

studio.close()
client.close()
```

## API

`rodeo.connect(opts)` takes `{ host?, port?, rodeoBin?, readyTimeoutMs?, readyPollMs? }`, which can be empty but not nil. It waits for the serve and returns a `RodeoClient`:
- `runCode(opts)` runs across every connected DOM, routed by `mode`, `domKind` and `context`
- `getState()`, `getDoms()`, `getDom(domId)`, `listProcesses()`, `kill(executionId)`, `listBackends(kind?)`
- `getLocalStudio()` and `getBackend(idOrName)` return a `StudioBackend`
- `close()`

`StudioBackend.open(opts?)`, `.openPlace({ placeId, ... })` and `.openFile(path, opts?)` launch a Studio. Their options are `fflags`, `background`, `profile`, `showWidgets`, `detached` and `timeoutMs`. Each returns a `Studio`:
- `runCode(opts)` runs among this Studio's DOMs, switching its mode as needed
- `editDom`, `serverDom` and `clientDom` are `Dom`s you can run on directly
- `setMode(mode, { timeoutMs? })` enters `edit`, `run`, `test` or `play` and waits for the DOMs that mode implies
- `getMode()`, `getDoms()`, `save()`, `close()`
- `startMultiplayerTest({ timeoutMs? })` returns a `MultiplayerTestServer`. That is a `Dom` with `connectClient({ timeoutMs? })`, which adds a player and returns its client `Dom` (which has `disconnect()`), and `close()`, which ends the test

A `Dom`'s own `runCode(opts)` runs on that one DOM, so only `context` applies.

`runCode` options mirror `rodeo run`: `source` or `file`, `context`, `adapters`, `showReturn`, `returnFile`, `reloadRequires`, `scriptArgs`, `profile` and `logFilter`, plus `mode` and `domKind` on the routed calls. It returns `{ ok, output, exitCode, executionId, error }` and the script's return value, parsed from JSON. Read the return value as `result["return"]`, since `return` is a keyword.

Every call that waits on Studio (`open*`, `setMode`, `startMultiplayerTest`, `connectClient`) waits indefinitely unless `timeoutMs` is passed.

Players join a multiplayer test one at a time through `connectClient`, and on some Studio versions (seen on 0.726) adding a player to a running test crashes the Studio server. [rodeo-client-ts](../rodeo-client-ts) can instead start the test with its players already in it.

See [`src/init.luau`](src/init.luau) for the full type surface.
