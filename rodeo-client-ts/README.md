# rodeo-client-ts

TypeScript client for [rodeo](https://github.com/rodeo-rbx/rodeo). Connects to a `rodeo serve` and drives Roblox Studio from code: open Studios, switch modes, run Luau on any DOM and collect its output and return value, and run multiplayer tests with several players. rodeo's own test suite is written with it.

## Install

It isn't published to npm. It runs on [Bun](https://bun.sh): its entry point is TypeScript source, and it starts `rodeo` with Bun's `spawn`. Add it from a checkout of this repository:

```bash
bun add file:../rodeo/rodeo-client-ts
```

It needs the `rodeo` CLI on `PATH`, since the client reaches the serve through a `rodeo` subprocess. It also refuses to connect when the serve is a different rodeo build from that `rodeo`; `RODEO_SKIP_VERSION_CHECK=1` overrides this.

## Usage

```ts
import { RodeoClient } from "@rodeo/client";

// Waits until the serve is reachable (30s by default). With no url, it uses
// RODEO_PORT, then 44872: the same serve `rodeo run` would use.
const client = await RodeoClient.connect();
const studio = await (await client.getLocalStudio()).openFile("game.rbxl", { background: true });

const r = await studio.runCode({ source: "return game.PlaceId", showReturn: true });
console.log(r.ok, r.return);

// A multiplayer test that starts with two players
const server = await studio.startMultiplayerTest(2);
for (const player of server.getPlayers()) {
  const p = await player.runCode({ source: "return game.Players.LocalPlayer.Name", showReturn: true });
  console.log(p.return);
}
await server.close();

await studio.close();
await client.close();
```

## API

`RodeoClient.connect(url?, { readyTimeoutMs?, readyPollMs? })` waits for the serve and returns a `RodeoClient`. `url` is `host:port`. The client has:
- `runCode(opts)` runs across every connected DOM, routed by `mode`, `domKind` and `context`
- `getState()`, `getDoms()`, `getDom(domId)`, `listProcesses()`, `kill(executionId)`, `listBackends(kind?)`
- `getLocalStudio()` and `getBackend(idOrName)` return a `StudioBackend`
- `close()` stops the client's `rodeo` subprocess; call it when you're done, such as in a test's teardown

`StudioBackend.open(opts?)`, `.openPlace({ placeId, ... })` and `.openFile(path, opts?)` launch a Studio. Their options are `fflags`, `background`, `profile`, `showWidgets`, `detached` and `timeoutMs`. Each returns a `Studio`:
- `runCode(opts)` runs among this Studio's DOMs, switching its mode as needed
- `editDom`, `serverDom` and `clientDom` are `Dom`s you can run on directly
- `setMode(mode, { timeoutMs? })` enters `edit`, `run`, `test` or `play` and waits for the DOMs that mode implies
- `getMode()`, `getDoms()`, `save()`, `close()`
- `startMultiplayerTest(numPlayers, { timeoutMs? })` returns a `MultiplayerTestServer`. That is a `Dom` with `getPlayers()`, which returns the players it started with as `MultiplayerTestClient`s (each has `disconnect()`), `connectClient({ timeoutMs? })`, which adds one more, and `close()`, which ends the test

A `Dom`'s own `runCode(opts)` runs on that one DOM, so only `context` applies.

`runCode` options mirror `rodeo run`: `source` or `file`, `context`, `adapters`, `showReturn`, `returnFile`, `reloadRequires`, `scriptArgs`, `profile` and `logFilter`, plus `mode` and `domKind` on the routed calls. It resolves to `{ ok, output, exitCode, return, executionId, error }`, where `return` is the script's return value parsed from JSON.

Every call that waits on Studio (`open*`, `setMode`, `startMultiplayerTest`, `connectClient`) waits indefinitely unless `timeoutMs` is passed.

Give `startMultiplayerTest` the number of players up front rather than adding them later with `connectClient`: on some Studio versions (seen on 0.726) adding a player to a running test crashes the Studio server.

See [`src/client.ts`](src/client.ts) and [`src/run.ts`](src/run.ts) for the full types.
