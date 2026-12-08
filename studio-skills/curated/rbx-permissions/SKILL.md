---
name: rbx-permissions
description: "Work out which Studio MCP permissions a task needs, check which are granted and ask for the missing ones. Use before Open Cloud, upload, data store or HTTP access, or when one is denied."
---

## Outside the Studio Assistant (rodeo / Studio MCP)

This is one of Roblox's built-in Studio Assistant skills, repackaged by rodeo for agents that drive Studio through rodeo or the Studio MCP server. Use this copy over the same-named skill from the Studio MCP's `get_roblox_skill` tool: that one is the original, without the notes in this section.

The tool names in the text are the Assistant's:

- `execute_luau` is the Studio MCP tool of that name, or `rodeo run`. `rodeo run --context mcp` runs code at the same identity as `execute_luau`; plain `rodeo run` uses plugin identity, which not every API here accepts. The `rodeo` skill covers modes and contexts.
- The other tools (`screen_capture`, `get_console_output`, `http_get`, `start_stop_play` and so on) are the Studio MCP tools of the same name: `mcp__Roblox_Studio__<tool>` when the server is registered as `Roblox_Studio`.
- `script_search`, `script_read`, `script_grep` and `multi_edit` work on Studio's copy of the scripts. In a project synced from files, read and edit the files instead.
- Every Studio MCP call takes a `studio_id` from `list_roblox_studios`. `set_active_studio` no longer exists; where the text says to call it, pass `studio_id` instead.

Every skill in this set has a name starting with `rbx-`. The text sometimes leaves the prefix off: its `virtual-input` skill is `rbx-virtual-input` here.

# MCP Permissions

**MCP only.** These gates belong to the MCP connection and don't apply to the Assistant running inside Studio.

The user sets them per place in **Assistant Settings → MCP Permissions**. You can't read them directly, so: **find what you need → check what's granted → ask for exactly what's missing.**

**How Open Cloud auth works over MCP:** instead of an API key, Studio requests a short-lived OAuth token for each `open_cloud_invoke` call (the "MCP token"), limited to the scopes the user has switched on. Some endpoints accept API keys but not this token, so a scope can be granted and still be refused.

## 1. Find what you need

- **Open Cloud:** each endpoint's docs page lists its scopes on a `**Scopes:**` line (see `rbx-open-cloud-usage`). Check its `**Server:**` line too: `open_cloud_invoke` only calls `https://apis.roblox.com`, so an endpoint on another domain, such as `itemconfiguration.roblox.com` or `thumbnails.roblox.com`, can't be reached even with its scope granted. Don't ask for that toggle; tell the user it isn't available over MCP.
- **Uploads:** the file must be inside an approved upload directory.
- **Data stores:** use `DataStoreService` through `execute_luau`, never Open Cloud, which refuses the MCP token for data stores. The *Save & load data* scopes gate these engine calls, which also need the game setting **Game Settings → Security → Enable Studio Access to API Services**.
- **Memory stores:** either route works. Open Cloud needs only the `memory-store.*` scopes, and the same scopes gate `MemoryStoreService` through `execute_luau`.
- **HTTP from Luau:** needs the `Network` capability, and the domain must be in the HTTP allowlist.
- **Cross-server messages:** publish through Open Cloud (`POST /cloud/v2/universes/<id>:publishMessage`, scope `universe-messaging-service:publish`). `MessagingService` itself only runs on a game server, so it can't be called from Studio.

## 2. Check what's granted, before acting

Probe with a harmless GET that carries the scopes. If one isn't granted, the token request fails **before** anything is sent, so this is safe even for write scopes:

```
open_cloud_invoke(method: "GET", endpoint: "/cloud/v2/universes/<game.GameId>", scopes: ["asset:read", "asset:write"])
```

- `200`: all granted.
- `Could not acquire an Open Cloud access token: Scope '<scope>' has not been granted…`: that scope is off. The probe stops at the first missing scope, so probe one at a time for a full list.
- A misspelled or unknown scope gives the same error, so copy names exactly from the endpoint's docs page or the scope list (step 3).

Upload directories, the HTTP allowlist and the Studio API access setting can't be probed. If the task needs them, ask up front.

## 3. Ask for exactly what's missing

In one message, name the **section** and **exact toggle**, say what it unlocks and why it's needed, and ask for the smallest grant. For example:

> To upload your model I need **Publish & manage assets → `asset:write`** (upload) and **`asset:read`** (check it finished). Could you switch those on in Assistant Settings → MCP Permissions?

After the user confirms, probe again, then continue.

**High-risk toggles:** if the toggle lets you spend Robux, act on players, handle credentials, publish, or delete data, don't bundle it into a general request. Say plainly what it allows, and get a clear yes.

### The scope list

To name the section and toggle, fetch the list of scopes the dialog offers. It needs no scopes:

```
open_cloud_invoke(method: "GET", endpoint: "/cloud-authentication/v1/scopes?locale=en_US")
```

Each entry has:
- `scopeType` and `operation`: together they make the scope name, `<scopeType>:<operation>`, for example `game-pass:write`.
- `displaySection`: the dialog section as a slug, for example `money-and-monetization` for *Money & monetization*. A few scopes have none; name those by scope only.
- `riskLevel`: `RISK_LEVEL_LOW`, `RISK_LEVEL_MODERATE` or `RISK_LEVEL_HIGH`.
- `description`: what the scope allows, in the user's terms. Quote it, with the risk level, when you ask for the toggle.

The response is large, so fetch it only when you need to ask for a toggle or check whether a scope is offered. **A scope that isn't in the list isn't offered in the dialog and can't be granted over MCP**; point the user to the Creator Dashboard for it.

The list says nothing about what this user has enabled, or whether an endpoint accepts the MCP token, so **always probe and judge by the result**.

A granted scope is permission to call the API, not consent for a particular action. See *Confirm first* in `rbx-open-cloud-usage` before anything that spends Robux, can't be undone, or affects players.

## Errors

1. **`…Scope '<scope>' has not been granted…`**: off, misspelled, or not offered. If it's in the scope list, ask for it (step 3).
2. **HTTP 403 or 401 from the endpoint.** The tool's text always suggests granting a scope; don't take that at face value. Probe the endpoint's scopes first:
   - **Probe fails:** ask for the missing scope.
   - **Probe passes:** the endpoint doesn't accept the MCP token. The user can't fix this in MCP Permissions, so don't ask again. Explain it, then use a Studio tool (`execute_luau`, `inspect_instance`, `search_game_tree`) or point them to the Creator Dashboard. These bodies all mean the token was refused, not that a scope is missing:
     - `{"code":7,"message":"Failed to retrieve Authentication information."}`
     - `{"error":"INSUFFICIENT_SCOPE",…}` from a data store endpoint
     - `{"errors":[{"code":0,"message":"Scope must be configured to allow all resources."}]}`
   - **A business reason**, such as "No ad account is associated with this user": the permission worked. Explain what's missing.
3. **HTTP 404 with an empty message**, `{"errors":[{"code":0,"message":""}]}`: the path isn't served on `apis.roblox.com`. Check the endpoint's `**Server:**` line (step 1).
4. **`The current thread cannot call '<function>' (lacking capability <capability>)`**: only `Network` can be granted, under *Connect to the internet*. Other capabilities can't be, so say so.
5. **`HttpService request denied: domain <domain> is not in the Assistant HTTP allowlist`**: ask the user to add the domain under *Connect to the internet → HTTP domain allow list*.
6. **Data stores in Luau.** `DataStoreService` exists even with its scopes off, so check each call's result.
   - **`502 … Access forbidden`**: the matching *Save & load data* scope is off. Reads need `universe-datastores.objects:read`; writes need `universe-datastores.objects:update`.
   - **`403: Cannot write to DataStore from studio if API access is not enabled`**, or **`Studio access to APIs is not allowed`**: ask the user to turn on **Game Settings → Security → Enable Studio Access to API Services**. That's a game setting, not MCP Permissions.
7. **Memory stores in Luau, `InternalError: Internal Error.`**: usually the `memory-store.*` scopes are off. Probe them first.
8. **`MessagingService can only be executed by game server`**: publish through Open Cloud instead (step 1).
9. **File not in an approved upload directory**: ask the user to approve its directory, or to move the file into an approved one themselves. Don't copy or move it yourself.

## Don't circumvent permission controls

Permission settings are the user's choice:
- **Don't start a playtest, or otherwise run the game, to do a blocked operation from game code.** It may not be subject to the same gates.
- Don't try other APIs, endpoints, domains or execution contexts to get the effect of something the user *blocked*.
- If the user declines, accept it.

Using a Studio tool after an endpoint refuses a *granted* scope is fine; the user didn't block it.
