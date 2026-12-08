---
name: rbx-configs-experimentation
description: "Change game values live and run A/B experiments with ConfigService instead of hard-coded constants or DataStores. Use for tunable values, feature flags and live-ops."
---

## Outside the Studio Assistant (rodeo / Studio MCP)

This is one of Roblox's built-in Studio Assistant skills, repackaged by rodeo for agents that drive Studio through rodeo or the Studio MCP server. Use this copy over the same-named skill from the Studio MCP's `get_roblox_skill` tool: that one is the original, without the notes in this section.

The tool names in the text are the Assistant's:

- `execute_luau` is the Studio MCP tool of that name, or `rodeo run`. `rodeo run --context mcp` runs code at the same identity as `execute_luau`; plain `rodeo run` uses plugin identity, which not every API here accepts. The `rodeo` skill covers modes and contexts.
- The other tools (`screen_capture`, `get_console_output`, `http_get`, `start_stop_play` and so on) are the Studio MCP tools of the same name: `mcp__Roblox_Studio__<tool>` when the server is registered as `Roblox_Studio`.
- `script_search`, `script_read`, `script_grep` and `multi_edit` work on Studio's copy of the scripts. In a project synced from files, read and edit the files instead.
- Every Studio MCP call takes a `studio_id` from `list_roblox_studios`. `set_active_studio` no longer exists; where the text says to call it, pass `studio_id` instead.

Every skill in this set has a name starting with `rbx-`. The text sometimes leaves the prefix off: its `virtual-input` skill is `rbx-virtual-input` here.

# Experience Configs and Experiments

`ConfigService` lets you update in-game values in real time without restarting servers, and run A/B experiments to measure the impact of changes on retention, engagement, and monetization.

Reach for it instead of hard-coded constants, DataStores-for-tunables, or manual server restarts whenever a value needs to change while servers are live, or whenever the creator wants to measure the impact of a change.

## What belongs in a config

Reach for a config when a value is worth **changing on a live server, tuning over time, or measuring with an experiment**. The test is "would you ever tune or A/B test this?" — not whether the value is simple.

**Good candidates:** economy and balance (prices, drop rates, reward amounts, cooldowns, damage, difficulty), pacing and spawns (spawn rates, enemy counts, timers), feature flags and rollout toggles (turn a feature on/off without shipping a build), event and seasonal timing (start/end windows, multipliers), and anything you'd A/B test for retention, engagement, or monetization — including cosmetic values when the variant itself is what's being measured.

**Usually just constants:** purely static cosmetic values you'd never tune (fixed brand colors, layout, labels); values that can only change alongside a code change anyway; per-player persistent state such as coins, inventory, or progress (use **DataStores**, not configs); secrets and keys.

Each config carries a cost — indirection, up-to-5-minute propagation, and the 100-key and experiment-slot limits — so spend it on values that earn it.

**This is guidance, not a rule.** If the creator explicitly asks to put a specific value in a config — even a simple or cosmetic one — set it up; it works for any supported value type. Don't talk them out of it.

## API reference

**Service:** `game:GetService("ConfigService")` — **server scripts only.** Calling from a client script throws an error.

| Method | Returns | Notes |
| --- | --- | --- |
| `ConfigService:GetConfigAsync()` | `ConfigSnapshot` | Global snapshot of all config values. Use for values that apply to every player. Never enrolls players in experiments. |
| `ConfigService:GetConfigForPlayerAsync(player: Player)` | `ConfigSnapshot` | Player-specific snapshot. **Required for experiments.** Call once per player. |
| `ConfigService:SetTestingValue(key: string, value: any)` | — | Local test override for the current server's lifetime. Fires `UpdateAvailable` on existing snapshots. |
| `ConfigService:ClearTestingValue(key: string)` | — | Removes a local test override. |
| `ConfigSnapshot:GetValue(key: string)` | `any?` | Value for `key`, or `nil` if missing. On a player snapshot, the **first** call enrolls the player in any active experiment for that key. |
| `ConfigSnapshot:Refresh()` | — | Pulls the latest published values into this snapshot. |
| `ConfigSnapshot:GetValueChangedSignal(key: string)` | `RBXScriptSignal` | Fires after `Refresh()` when a key's value changed; passes the new value. |
| `ConfigSnapshot.UpdateAvailable` | `RBXScriptSignal` | Fires when new values are available. Call `Refresh()` to apply them. |

## Code patterns

### 1. Basic config read

```lua
local ConfigService = game:GetService("ConfigService")
local configSnapshot = ConfigService:GetConfigAsync()
local bossHealth = configSnapshot:GetValue("bossHealth")
```

### 2. Player-specific config (required for experiments)

```lua
local ConfigService = game:GetService("ConfigService")
local Players = game:GetService("Players")

local function onPlayerAdded(player)
	local playerConfig = ConfigService:GetConfigForPlayerAsync(player)
	local leaderboardColor = playerConfig:GetValue("leaderboardColor")
end

Players.PlayerAdded:Connect(onPlayerAdded)
```

### 3. Auto-refresh when configs update

```lua
local ConfigService = game:GetService("ConfigService")
local configSnapshot = ConfigService:GetConfigAsync()

configSnapshot.UpdateAvailable:Connect(function()
	configSnapshot:Refresh()
end)

configSnapshot:GetValueChangedSignal("bossHealth"):Connect(function(newValue)
	spawnNewBoss(newValue)
end)
```

### 4. Error handling

```lua
local ConfigService = game:GetService("ConfigService")

local success, configSnapshot = pcall(function()
	return ConfigService:GetConfigAsync()
end)

if not success then
	warn("Config failed to load, using defaults")
	configSnapshot = nil
end

local bossHealth = if configSnapshot then configSnapshot:GetValue("bossHealth") else 500
```

### 5. Local testing

```lua
local ConfigService = game:GetService("ConfigService")
ConfigService:SetTestingValue("bossHealth", 200)

local configSnapshot = ConfigService:GetConfigAsync()
local bossHealth = configSnapshot:GetValue("bossHealth") -- Returns 200

-- Clean up when done testing
ConfigService:ClearTestingValue("bossHealth")
```

### 6. Targeted experiment enrollment

Only enroll players who actually reach the feature being tested, so enrollment data isn't diluted by players who never see it.

```lua
local ConfigService = game:GetService("ConfigService")

local function getControlScheme(player, racesCompleted)
	if racesCompleted > 0 then
		return "standardScheme"
	else
		local playerConfig = ConfigService:GetConfigForPlayerAsync(player)
		if playerConfig:GetValue("useNewControlScheme") then
			return "newScheme"
		else
			return "standardScheme"
		end
	end
end
```

## Critical rules

1. **Server-only.** `ConfigService` works only in server scripts (e.g. `ServerScriptService`). Client scripts error. Send values to clients via `RemoteEvent`s if needed.
2. **Use `GetConfigForPlayerAsync` for experiments, not `GetConfigAsync`.** `GetConfigAsync` returns global values and never enrolls players. Each player needs a separate `GetConfigForPlayerAsync` call.
3. **Don't call `GetValue()` too early for experiments.** The first `GetValue()` on a player snapshot enrolls the player in the experiment for that key. Call it only when the player actually interacts with the feature being tested.
4. **Enrollment is sticky.** After the first `GetValue()` on a player snapshot, every later call returns the same control/variant for the duration of the experiment. Only the first call is randomized.
5. **Handle nil.** `GetValue()` returns `nil` if the key doesn't exist or the config failed to load. Always provide fallbacks for critical gameplay systems.
6. **Snapshots are point-in-time.** They don't auto-update when you publish new values. Call `Refresh()` (or connect `UpdateAvailable`) to get the latest, and choose when to refresh based on gameplay (e.g. between rounds, not mid-match).
7. **Wrap first loads in `pcall`.** `GetConfigAsync()` can throw if the config has never loaded and can't reach Roblox servers.

## Managing configs and experiments with Open Cloud

**MCP clients only.** With `open_cloud_invoke`, you can create, update, publish, delete, and roll back configs, and create, run, and complete experiments, as well as write the code that reads them. Without it, write the code and ask the user to make the config or experiment changes on the Creator Hub.

Read `rbx-open-cloud-usage` (how `open_cloud_invoke` works) and `rbx-permissions` (checking and asking for permissions) first. Never work around a permission error.

All endpoints in this section start with `/creator-configs-public-api/v1`, abbreviated below as:
- `<configs>` = `/creator-configs-public-api/v1/configs/universes/<universeId>/repositories/InExperienceConfig`
- `<experiments>` = `/creator-configs-public-api/v1/experimentation/universes/<universeId>`

The universe ID is `game.GameId`, read with `execute_luau`. If it's `0`, the place isn't published to an experience yet; ask the user to publish it first.

### 0. Settle the up-front questions

**Choose scopes for each call.** Always pass `scopes`, including for the shorthand calls below:

| Operation | Scope |
| --- | --- |
| All `GET` calls: configs, drafts, revisions, experiments, stats, verification, and operation polling | `universe:read` |
| `POST <experiments>/experiments:calculateMde` (an estimate that doesn't change the experiment) | `universe:read` |
| Config mutations: stage, overwrite, delete draft, restore, publish | `universe:write` |
| Experiment mutations: create, update, start, schedule, complete, discard | `universe:write` |

Start with **Look at your game → `universe:read`** for inspection and debugging. Check it first:

```
open_cloud_invoke(method: "GET", endpoint: "/cloud/v2/universes/<universeId>", scopes: ["universe:read"])
```

Only when the task requires a mutation, check `universe:write` separately with the same harmless GET and `scopes: ["universe:write"]`. Ask only for missing permissions. **Edit your game → `universe:write`** is a sensitive toggle, because it also allows publishing places and restarting servers. If it's missing, ask for it on its own, say what it allows and which requested change needs it, and wait for a clear yes before checking again. Don't request write access for reads, estimates, or polling, even after a write. If the user declines, stop the mutation; continue any requested reads that are permitted.

**If a request is rejected:**

- **Scope not granted:** follow the missing-permission flow above for that call's scope. Don't add `universe:write` to fix a read failure.
- **HTTP 401:** retry once with the same scope; each call gets a fresh token. If it fails again, follow the 403 flow.
- **HTTP 403:** check that call's scope with the harmless GET above. If the scope is missing, ask only for that permission. If it's granted but the configs or experiments endpoint still refuses the request, report the endpoint and error and stop that operation. Explain any explicit resource-access or business restriction; otherwise explain that the request is still refused despite the granted scope. Don't ask for broader scopes or use another execution route to force the operation. Direct the user to the experience's Configs or Experiments page on the Creator Hub to finish it.
- **Validation error:** report the rejected fields or values and correct them before retrying; don't resubmit the same invalid payload. For a stale `draftHash`, reread the draft and repeat the shared-draft check in section 1 before writing again.
- Report what succeeded before the rejection and what remains staged or unfinished. Don't claim a rejected publish or experiment transition succeeded.

**Confirm before anything goes live.** You can edit the draft and create or edit draft experiments without asking. Get the user's explicit go-ahead first for each of these, saying exactly what will change:
- publishing a draft, including publishing a rollback;
- starting or scheduling an experiment;
- completing an experiment, and which variant wins;
- discarding an experiment.

Reuse anything the user already told you, such as a value or a winning variant they named.

### 1. Configs

Changes are staged in a **draft** and go live only when the draft is published. The draft is **shared** with the Creator Hub and anyone else editing this experience, and publishing pushes **everything** in it.

1. **Read the published values and the current draft:**
   - `GET <configs>` returns the published `entries` (a flat object of keys and values) and `metadata.configVersion`. `GET <configs>/full` adds descriptions and last-modified and last-accessed times.
   - `GET <configs>/draft` returns the staged `entries` and the `draftHash`.
2. **Check for existing draft changes before writing.** If the draft already holds changes you didn't make in this conversation, stop and tell the user which keys are staged and with what values, and especially any key you're about to overwrite. Ask whether to:
   - build on the draft, knowing that publishing will also push those changes;
   - discard it first with `DELETE <configs>/draft`; or
   - stop and leave it alone.

   Never silently overwrite or publish someone else's staged change.
3. **Stage your changes** with a partial update. Pass the `draftHash` from step 1, so the call fails if someone changed the draft in the meantime:
   ```
   open_cloud_invoke(method: "PATCH", endpoint: "<configs>/draft",
     body: '{"draftHash":"<draftHash>","entries":{"bossHealth":100,"enableNewTutorial":true}}',
     scopes: ["universe:write"])
   ```
   - Keys you leave out are unchanged. **To create** a key, add it. **To update** one, send its new value. **To delete** one, set it to `null`.
   - Send each entry as a bare value (`"bossHealth": 300`), the shape `GET <configs>` returns. `/draft` and `/full` wrap each entry as `{ "value": …, "description": … }`; don't copy that shape into a write.
   - The value's JSON type sets the config's type: number, boolean, string, or object/array for JSON. Keep the type the code expects.
   - Keep key names identical to the ones the code passes to `GetValue` (they are case-sensitive).
   - Each response returns a new `draftHash`; use the latest one for the next call.
   - Avoid `PUT <configs>/draft:overwrite`. It treats the body as the complete config: every published key you leave out is **deleted**, and every published conditional rule is cleared. Use it only when the user wants to replace the whole config, and confirm first.
4. **Publish**, after the user confirms:
   ```
   open_cloud_invoke(method: "POST", endpoint: "<configs>/publish",
     body: '{"draftHash":"<draftHash>","message":"<what changed and why>","deploymentStrategy":"Immediate"}',
     scopes: ["universe:write"])
   ```
   - Use `Immediate` unless the user asks for a gradual rollout; then use `GradualRollout` (15 minutes).
   - The response holds the new `configVersion`, and the draft is cleared.
   - If the hash no longer matches, the draft changed under you. Read it again and go back to step 2.
5. **Verify** with `GET <configs>`: check that each key you changed has its new value, and that each key you deleted is gone.

**Roll back:**
1. `GET <configs>/revisions?MaxPageSize=10` lists revisions with `revisionId`, `version`, `time`, `publishedBy`, `message`, and `changes` (before and after values for each key).
2. Show the user the revision you'll restore and what it will change.
3. `POST <configs>/revisions/<revisionId>/restore` **replaces the current draft** with a revert and returns a `draftHash`; it doesn't publish. Before restoring, read the draft. If it holds changes you didn't make, list them and ask whether to:
   - replace them with the restore;
   - restore, then reapply the staged changes the user wants to keep, with a PATCH; or
   - stop.
4. Publish the restored draft as in step 4, after the user confirms. Use the latest `draftHash`: the one from the reapply PATCH if there was one, otherwise the one from the restore.

**Limits:** 100 keys per repository, keys up to 256 characters, and about 50 requests a minute.

### 2. Experiments

An experiment varies **one published config key** across a baseline and up to two treatment variants. Mutating calls (create, update, discard, start, schedule, complete) return an `operation`.
- Poll `GET <experiments>/operations/<operationId>` (scope `universe:read`) every few seconds until `operation.done` is `true`.
- On success, `operation.experiment` holds the experiment. A successful discard returns neither an experiment nor an error.
- On failure, `operation.error` holds `errorType` and `errorMessage`. Report them; don't retry the same payload.

Before creating one:
- **The key must already be published.** If it's new, create and publish it first (section 1). Its published value is what the baseline gets.
- **The live code must read the key with `GetConfigForPlayerAsync`**, at the point where the player reaches the feature (see the critical rules). Script edits in Studio don't reach live servers until the place is published. If you change the code, the place has to be published before the experiment starts: ask the user to publish it, or publish it yourself only with their go-ahead. Servers still running an older place version won't enroll players.
- **Only one experiment per key.** `GET <experiments>/experiments?stateFilters=EXPERIMENT_STATE_RUNNING` lists the running ones, and each summary's `experimentConfigKey` names its key.
- Agree the variants, goal metric, exposure, and duration with the user if they haven't said. Reasonable defaults: a 50/50 split, 100% exposure, and 14 days.

**Create** (as a draft):
```
open_cloud_invoke(method: "POST", endpoint: "<experiments>/experiments",
  body: '{"name":"LowerBossHealth","description":"Does lower boss health improve D1 retention?",
    "experimentConfiguration":{"productType":"EXPERIMENT_PRODUCT_TYPE_IN_GAME_CONFIGS",
      "inGameConfigExperimentConfiguration":{"variants":[
        {"variantMeta":{"label":"Control","isBaseline":true,"weight":50},"configEntry":{"key":"bossHealth"}},
        {"variantMeta":{"label":"Treatment A","isBaseline":false,"weight":50},"configEntry":{"key":"bossHealth","entryValue":300}}]}},
    "exposurePercent":100,"durationSeconds":1209600,
    "universeGoalMetric":"UNIVERSE_EXPERIMENT_METRIC_DAY_1_RETENTION"}',
  scopes: ["universe:write"])
```
- Exactly one variant has `isBaseline: true`, and it carries only the `key`. Every other variant needs an `entryValue` of the same type, and all variants use the same `key`.
- `label`: at most 50 characters, starting with a letter; letters, digits, spaces, `_` and `-` only.
- `weight` values are relative; they don't need to add up to 100. `exposurePercent` (0–100) is the share of eligible players enrolled.
- `durationSeconds` must be 14–60 days; use whole days (multiples of `86400`).
- `universeGoalMetric` is one of `UNIVERSE_EXPERIMENT_METRIC_` + `AVERAGE_SESSION_TIME`, `PLAYTIME_PER_USER`, `DAY_1_RETENTION`, `DAY_7_RETENTION`, `PAYER_CONVERSION_RATE`, `AVERAGE_REVENUE_PER_USER`, or `AVERAGE_REVENUE_PER_PAYING_USER`.
- Optional: estimate how big an effect it can detect with `POST <experiments>/experiments:calculateMde` (scope `universe:read`), with body fields `exposurePercent`, `durationSeconds`, `baselineWeight`, `variantWeights` and `universeGoalMetric`. Poll it the same way, and tell the user `mde.mdeRelativePercentages` and `mde.totalSampleSize`.

**Update a draft:** `PATCH <experiments>/experiments/<experimentId>` replaces **all** mutable fields. `GET` the experiment first, change what you need, and send the whole set back.

**Start or schedule**, after the user confirms. After this, the variants, exposure, and duration can't change, so recheck them with the user first.
- Start now: `POST <experiments>/experiments/<experimentId>:start` with no body.
- Schedule: `POST <experiments>/experiments/<experimentId>:schedule` with `{"scheduledStartTime":"2026-06-01T15:00:00Z"}` (UTC).
- Poll until `state` is `EXPERIMENT_STATE_RUNNING` or `EXPERIMENT_STATE_SCHEDULED`.

**Monitor:**
- `GET <experiments>/experiments/<experimentId>` returns its state, and once it's running, each variant's `variantMeta.variantId`.
- After 24 hours of running, `GET <experiments>/experiments/<experimentId>/stats` returns an operation. Poll it until `experimentStats` is set. If `isSrmDetected` is `true`, enrollment is skewed (sample ratio mismatch), usually from code that enrolls players unevenly; check the critical rules.
- The API doesn't return metric results. Point the user to the experiment's page on the Creator Hub for those.

**Complete**, after the user confirms the winner: `POST <experiments>/experiments/<experimentId>:complete` with `{"variantId":"<variantId>"}`.
- The winning value is **published** as the config value, going live like a publish.
- To stop without a winner, send `{}`; the key keeps its previous value.

**Discard:** `DELETE <experiments>/experiments/<experimentId>`, after the user confirms. The experiment is kept with state `EXPERIMENT_STATE_DELETED`. To end a running experiment, complete it instead.

**List:** `GET <experiments>/experiments?maxPageSize=20&skip=0`, optionally with `stateFilters` and `searchKey`. Only `GET` on a single experiment returns its variants.

Matchmaking experiments, targeting criteria, and conditional config rules are out of scope here. If the user asks for them, fetch the reference pages linked from https://create.roblox.com/docs/cloud/llms.txt (Configs, Experiments) with `http_get`.

### 3. Report

Tell the user:
- each key you created, changed, or deleted, with its old and new values, and the new `configVersion`;
- the experiment's ID, name, state, variants with their values, and goal metric, and when it started or is scheduled to;
- anything you left alone, such as other people's draft changes, or a step that's waiting for their go-ahead.

## Debugging playbook

**`GetValue` returns nil**
- Key name must match exactly (case-sensitive).
- Verify the config is **published**, not just staged. With `open_cloud_invoke`, `GET <configs>` shows the published keys and `GET <configs>/draft` shows any that are only staged.
- Confirm the config belongs to the correct experience/universe.
- Wrap `GetConfigAsync` in `pcall` to check whether it's throwing.

**Config updates aren't reflecting in-game**
- Snapshots are point-in-time — are you calling `Refresh()`?
- Connect `UpdateAvailable` to know when new values are ready.
- Published configs take time to propagate to running servers (see Limits).
- Check whether a `SetTestingValue` override is masking the published value.

**Experiment isn't enrolling players**
- Are you using `GetConfigForPlayerAsync` (not `GetConfigAsync`)?
- Is the experiment actually running (not draft/scheduled/completed)? With `open_cloud_invoke`, check `state` on `GET <experiments>/experiments/<experimentId>`.
- Each player needs their own `GetConfigForPlayerAsync` call.
- The experiment must target the same config key you're reading.

**All players get the same variant**
- Call `GetConfigForPlayerAsync` for each individual player; don't share one player snapshot across players.
- Check the rollout percentage — at 0% nobody enrolls.

**Code errors on ConfigService**
- It's server-only — move the logic to `ServerScriptService`.
- Wrap `GetConfigAsync` in `pcall` for first-load failures.
- Confirm the experience has configs enabled on the Creator Hub.

## Limits and constraints

- Max **100** config keys per experience (per repository); keys up to **256** characters.
- Value size limits by type:
  - String: 100,000 characters
  - JSON: 100,000 characters
  - Number: ±1.7976931348623157e+308 (±2^53 for exact integers)
  - Boolean: no limit
- Publish propagation: usually within seconds, but up to **5 minutes** in the worst case to reach running servers (a **15-minute** gradual rollout is also available).
- Test values (`SetTestingValue`) apply for the current server's lifetime only; in Studio they apply to the current play session.
- Experiments run for **14–60 days**.
- In-experience experiments allow up to **2 variants + 1 control** (matchmaking experiments allow up to 3 variants).
- Staged changes are visible only in Studio play sessions, not on live servers.
