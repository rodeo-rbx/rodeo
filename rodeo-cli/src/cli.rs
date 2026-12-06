use crate::util::config;
use clap::builder::styling::{AnsiColor, Effects, Styles};
use clap::{Parser, Subcommand, ValueEnum};

/// Routing flag enums. Each maps to its lowercase wire string via `as_str`;
/// `shared::target::RouteSpec` does the actual defaults + validation.
#[derive(Copy, Clone, Debug, ValueEnum)]
#[value(rename_all = "lowercase")]
pub enum ModeArg { Edit, Run, Test, Play }

#[derive(Copy, Clone, Debug, ValueEnum)]
#[value(rename_all = "lowercase")]
pub enum DomKindArg { Edit, Server, Client }

#[derive(Copy, Clone, Debug, ValueEnum)]
#[value(rename_all = "lowercase")]
pub enum ContextArg { Plugin, Server, Client, Mcp, Cmd }

/// What `rodeo setup` does about the Studio skills in the project's skill
/// folders.
#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "lowercase")]
pub enum StudioSkills {
    /// Say which are missing or differ from the latest, and ask before
    /// installing and replacing them. Outside a terminal it only says.
    Ask,
    /// Install the missing ones and replace the ones that differ, without
    /// asking.
    Update,
    /// Leave them alone, and ask GitHub nothing.
    Skip,
}

impl ModeArg {
    pub fn as_str(self) -> &'static str {
        match self { Self::Edit => "edit", Self::Run => "run", Self::Test => "test", Self::Play => "play" }
    }
}
impl DomKindArg {
    pub fn as_str(self) -> &'static str {
        match self { Self::Edit => "edit", Self::Server => "server", Self::Client => "client" }
    }
}
impl ContextArg {
    pub fn as_str(self) -> &'static str {
        match self { Self::Plugin => "plugin", Self::Server => "server", Self::Client => "client", Self::Mcp => "mcp", Self::Cmd => "cmd" }
    }
}

const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Yellow.on_default().effects(Effects::BOLD))
    .usage(AnsiColor::Yellow.on_default().effects(Effects::BOLD))
    .literal(AnsiColor::Red.on_default().effects(Effects::BOLD))
    .placeholder(AnsiColor::Yellow.on_default());

#[derive(Parser)]
#[command(name = "rodeo", about = "Command-line interface for Roblox Studio")]
#[command(version = rodeo_proto::BUILD_ID, styles = STYLES)]
pub struct Cli {
    /// Enable debug output
    #[arg(short, long, global = true)]
    pub verbose: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Start persistent server (no Studio launch — use `run --place` for that)
    Serve {
        /// Master port. Resolution: this flag, then RODEO_PORT, then 44872.
        /// The studio backend listens on port + 1. With --studio, the studio
        /// backend's own port instead (default: --master-port + 1)
        #[arg(long, env = "RODEO_PORT")]
        port: Option<u16>,

        /// Run as master only (central orchestrator)
        #[arg(long, conflicts_with = "studio_mode")]
        master: bool,

        /// Run as studio backend only (connects to master)
        #[arg(long = "studio", conflicts_with = "master")]
        studio_mode: bool,

        /// Master host to connect to (for --studio)
        #[arg(long = "master-host", default_value = "localhost")]
        master_host: String,

        /// Master port to connect to (for --studio). Resolution: this flag,
        /// then RODEO_PORT, then 44872.
        #[arg(long = "master-port", env = "RODEO_PORT")]
        master_port: Option<u16>,

        /// Parent PID — exit when this process dies
        #[arg(long)]
        ppid: Option<u32>,
    },

    /// Run a script in Studio
    Run {
        /// Path to the script to execute, or '-' for stdin
        script: Option<String>,

        /// Execute source code passed as string. Hyphen-leading values are
        /// legal — Luau hotcomments (`--!native`, `--!optimize 2`) start
        /// scripts, and clap would otherwise reject them as flags.
        #[arg(short, long, allow_hyphen_values = true)]
        source: Option<String>,

        /// Path to sourcemap.json for instance resolution
        #[arg(long)]
        sourcemap: Option<String>,

        /// Run code written for another Luau runtime: its standard library
        /// requires (lune: @lune/*; lute: @lute/*, @std/*, @batteries/*) reach
        /// that runtime, which rodeo runs alongside the script. Repeatable.
        #[arg(long = "adapter", value_name = "ADAPTER", value_parser = adapter_parser())]
        adapters: Vec<String>,

        /// Path to file for execution output (prints/logs)
        #[arg(long)]
        output: Option<String>,

        /// Path to file for return value JSON
        #[arg(long = "return")]
        return_file: Option<String>,

        /// Print return value to stdout
        #[arg(long)]
        show_return: bool,

        /// Studio mode to run in (auto-transitions Studio, ending a running
        /// session of another kind first). Defaults to edit; never inferred from
        /// --context/--dom, so a server/client run must pass --mode explicitly
        /// (e.g. --mode run --context server). An explicit --mode edit ends a
        /// running session first; omit --mode (e.g. --dom edit) to leave it
        /// running.
        #[arg(long, value_enum, help_heading = "Targeting")]
        mode: Option<ModeArg>,

        /// Which DOM receives the script: edit, server, or client (usually
        /// inferred). `edit` targets the edit DOM even while a session runs.
        #[arg(long = "dom", value_name = "DOM", value_enum, help_heading = "Targeting")]
        dom_kind: Option<DomKindArg>,

        /// Identity level the code executes at: plugin, server (server-runtime
        /// identity), client (client-runtime identity), mcp (Studio MCP's
        /// execute_luau identity — any DOM, needs Studio's MCP server), or
        /// cmd (command bar via the launch bootstrap's bridge — edit DOM of
        /// a rodeo-launched Studio, no MCP server needed).
        #[arg(long, value_enum, help_heading = "Targeting")]
        context: Option<ContextArg>,

        /// Run the script in ree, the emulated Roblox engine
        /// (roblox-engine-emulator), instead of a Studio: ree is started for
        /// this one run, with no Studio and no serve. The script and its
        /// @rodeo/* calls work as in Studio; what ree does not emulate
        /// reports itself. --context server|client makes it a server or a
        /// client (default: an edit session). ree's own options go after
        /// an `=`, as one string that is split into words (quotes keep a
        /// word with spaces together) and handed to `ree run` as they are:
        /// --ree="--roots game/shared;game/src".
        #[arg(long, value_name = "OPTIONS", num_args = 0..=1, default_missing_value = "", require_equals = true, allow_hyphen_values = true, help_heading = "Targeting")]
        ree: Option<String>,

        /// Scope routing to one studio by id (from `rodeo state`; unique prefix ok).
        #[arg(long = "studio-id", help_heading = "Targeting", conflicts_with = "place")]
        studio_id: Option<String>,

        /// Disable warning output
        #[arg(long)]
        no_warn: bool,

        /// Disable error output
        #[arg(long)]
        no_error: bool,

        /// Disable info output
        #[arg(long)]
        no_info: bool,

        /// Disable print statements
        #[arg(long)]
        no_print: bool,

        /// Disable all output
        #[arg(long)]
        no_output: bool,

        /// Re-evaluate instance requires instead of reusing the VM's require
        /// cache. By default a require resolves to the live module the game is
        /// already using, unless the module's source changed since it was
        /// first required; this gives the run its own fresh copies of all of
        /// them.
        #[arg(long)]
        reload_requires: bool,

        /// Removed in 1.3.0: caching is the default now. Present only to fail
        /// loudly — a silently-flipped default would mean runs quietly reading
        /// different module state than before.
        #[arg(long = "cache-requires", hide = true)]
        cache_requires_removed: bool,

        /// Script arguments (passed after --)
        #[arg(last = true)]
        script_args: Vec<String>,

        /// Parent PID — exit when this process dies
        #[arg(long)]
        ppid: Option<u32>,

        #[command(flatten)]
        server: ServerArgs,

        #[command(flatten)]
        place: PlaceArgs,

        #[command(flatten)]
        fflags: FflagArgs,
    },

    /// Show the canonical rodeo state: studios, their DOMs, and runs
    State {
        /// Print the raw state snapshot as JSON
        #[arg(long)]
        json: bool,

        #[command(flatten)]
        server: ServerArgs,
    },

    /// Kill a run or close a Studio by id
    Kill {
        /// Run ID or Studio ID (from `rodeo state`; prefixes accepted).
        /// Killing a Studio fails its active runs as disconnected.
        id: String,

        #[command(flatten)]
        server: ServerArgs,
    },

    /// Save the Studio place
    Save {
        /// Studio ID to save (from `rodeo state`; prefixes accepted).
        /// Defaults to the only connected Studio.
        id: Option<String>,

        /// Copy saved file to this output path (overrides the default of
        /// copying back to the launch's SOURCE_PATH)
        #[arg(long)]
        out: Option<String>,

        #[command(flatten)]
        server: ServerArgs,
    },

    /// Generate type definitions, configure .luaurc, and install the rodeo
    /// skill into the project's .claude/skills and .agents/skills folders (those
    /// that exist), replacing a copy for an older rodeo. Also compares those
    /// folders' Studio skills with the latest on GitHub
    Setup {
        /// The Studio skills (the rbx-* folders: Roblox's Studio Assistant
        /// skills, adapted for use outside Studio) in the project's skill
        /// folders, compared with the latest in rodeo's repository on GitHub
        #[arg(long, value_enum, value_name = "WHAT", default_value = "ask")]
        studio_skills: StudioSkills,
    },


    /// Internal: master server process
    #[command(name = "__master", hide = true)]
    InternalMaster {
        #[arg(long)]
        port: u16,
        /// Parent PID — exit when this process dies
        #[arg(long)]
        ppid: Option<u32>,
    },

    /// Internal: studio backend process
    #[command(name = "__studio-backend", hide = true)]
    InternalStudioBackend {
        /// Local port for plugin WebSocket connections
        #[arg(long)]
        port: u16,
        /// Master host to connect to
        #[arg(long)]
        master_host: String,
        /// Master port to connect to
        #[arg(long)]
        master_port: u16,
        /// Parent PID — exit when this process dies
        #[arg(long)]
        ppid: Option<u32>,
    },

    /// Internal: canonical JSON-RPC 2.0 client over NDJSON on stdin/stdout.
    /// Spawned by language wrappers (rodeo-client-ts, rodeo-client-luau).
    #[command(name = "__spawn_canonical_client", hide = true)]
    SpawnCanonicalClient {
        /// Master host
        #[arg(long, default_value = "localhost")]
        host: String,
        /// Master port. Resolution: this flag, then RODEO_PORT, then 44872.
        #[arg(long, env = "RODEO_PORT")]
        port: Option<u16>,
    },
}

/// The port a `serve --studio` backend listens on: `--port` when typed on the
/// command line, otherwise master port + 1, where a full serve puts its studio
/// backend and where that serve's plugin connects. The parsed `--port` can't
/// be used as-is: the flag also reads RODEO_PORT, which names the master's
/// port, so `serve --studio` used to try to bind the master's port (issue #7).
pub fn studio_backend_port(serve: &clap::ArgMatches, port: Option<u16>, master_port: u16) -> u16 {
    match (serve.value_source("port"), port) {
        (Some(clap::parser::ValueSource::CommandLine), Some(port)) => port,
        _ => master_port.saturating_add(1),
    }
}

/// Shared args for connecting to a running rodeo server
#[derive(clap::Args, Clone)]
pub struct ServerArgs {
    /// Host of running server
    #[arg(long, default_value = "localhost")]
    pub host: String,

    /// Master port of the running server. Resolution: this flag, then
    /// RODEO_PORT, then 44872.
    #[arg(long, env = "RODEO_PORT", default_value_t = config::SERVE_PORT)]
    pub port: u16,
}

/// Shared args for launching Studio/Player and targeting DOMs
#[derive(clap::Args, Clone, Default)]
pub struct PlaceArgs {
    /// Launch Studio: empty (no value), place ID (number), or file path (.rbxl/.rbxlx)
    #[arg(long = "place", num_args = 0..=1, default_missing_value = "", help_heading = "Launch")]
    pub place: Option<String>,

    /// Pin the run to a specific DOM by id (from `rodeo state`; unique prefix
    /// ok). Only --context may accompany it — no mode/dom routing.
    // Conflicts with --place like --studio-id: the run executes in the pinned
    // DOM, so a --place launch would open a Studio only to close it unused.
    #[arg(long = "dom-id", help_heading = "Targeting", conflicts_with = "place")]
    pub dom_id: Option<String>,

    /// Universe ID (resolved from place ID if omitted)
    #[arg(long = "place.universe", value_name = "UNIVERSE_ID", help_heading = "Launch")]
    pub place_universe: Option<u64>,

    /// Bring Studio to the front on launch (default: background). Studio only
    /// takes keyboard focus when it opens on the display you are working on;
    /// on another display it is raised there and your focus stays put
    #[arg(long)]
    pub focus: bool,

    /// Keep Studio/Player running after rodeo exits
    #[arg(long = "detach", help_heading = "Launch")]
    pub detached: bool,

    /// Allow-list of Studio dock widgets to keep visible; everything else
    /// (panels, ribbon, command bar) is hidden. `none` hides all; a comma list
    /// keeps those (aliases: output, explorer, properties, editor, toolbox,
    /// assistant, ribbon, commandbar, rodeo (this serve's own panel); or a raw panel ID). Restored on exit.
    #[arg(long = "show-widgets", value_name = "WIDGETS", help_heading = "Launch")]
    pub show_widgets: Option<String>,

    /// Enable microprofiler auto-capture and collect dumps (optional: output directory)
    #[arg(long = "profile", num_args = 0..=1, default_missing_value = "", help_heading = "Profiling")]
    pub profile: Option<String>,

    /// Save Studio place on exit, optionally to a specific path. With
    /// --studio-id/--dom-id instead of --place, saves that Studio after a
    /// successful run, like `rodeo save <id> [--out <path>]`
    #[arg(long, num_args = 0..=1, default_missing_value = "")]
    pub save: Option<String>,
}

impl PlaceArgs {
    /// Convert to PlaceTarget. Returns Ok(None) if no launch requested.
    ///
    /// A file path is resolved to an absolute path against the run client's cwd
    /// — the serve that opens the place may run in a different directory, so a
    /// relative path would otherwise be resolved against the serve's cwd (wrong
    /// file, or a fresh place). Canonicalize also fails fast if the file is
    /// missing rather than silently launching an empty place.
    pub fn to_target(&self) -> anyhow::Result<Option<crate::studio_backend::PlaceTarget>> {
        use crate::studio_backend::PlaceTarget;
        let Some(val) = self.place.as_deref() else {
            return Ok(None);
        };
        if val.is_empty() {
            Ok(Some(PlaceTarget::Empty))
        } else if let Ok(pid) = val.parse::<u64>() {
            Ok(Some(PlaceTarget::PlaceId {
                place_id: pid,
                universe_id: self.place_universe,
            }))
        } else {
            let abs = std::fs::canonicalize(val)
                .map_err(|e| anyhow::anyhow!("place file '{val}' not found: {e}"))?;
            if !abs.is_file() {
                anyhow::bail!("place path '{val}' is not a file, expected an .rbxl/.rbxlx place");
            }
            Ok(Some(PlaceTarget::File(abs.to_string_lossy().into_owned())))
        }
    }
}

/// A `--fflag.override` value must be `Key=Value`. Checked when the command
/// parses, where a mistake fails it: the serve applies overrides at launch and
/// could only skip a malformed one in its own log.
/// `--adapter` accepts the adapters embedded at build time.
fn adapter_parser() -> clap::builder::PossibleValuesParser {
    clap::builder::PossibleValuesParser::new(crate::commands::process_source::adapters::names())
}

fn parse_fflag_override(s: &str) -> Result<String, String> {
    match s.split_once('=') {
        Some((key, _)) if !key.trim().is_empty() => Ok(s.to_string()),
        _ => Err(format!("expected KEY=VALUE, got '{s}'")),
    }
}

/// Shared args for FFlag configuration
#[derive(clap::Args, Clone, Default)]
pub struct FflagArgs {
    /// Set FFlag override (Key=Value, repeatable)
    #[arg(long = "fflag.override", value_name = "KEY=VALUE", help_heading = "FFlags", value_parser = parse_fflag_override)]
    pub fflag_override: Vec<String>,

    /// Load FFlag overrides from a JSON file
    #[arg(long = "fflag.file", value_name = "PATH", help_heading = "FFlags")]
    pub fflag_file: Option<String>,
}

#[cfg(test)]
mod port_resolution_tests {
    use super::*;

    // One test body: RODEO_PORT is process-global, so the cases must not
    // interleave with each other.
    #[test]
    fn port_resolves_flag_then_env_then_default() {
        std::env::remove_var("RODEO_PORT");
        match Cli::try_parse_from(["rodeo", "state"]).unwrap().command {
            Commands::State { server, .. } => assert_eq!(server.port, config::SERVE_PORT),
            _ => unreachable!(),
        }

        std::env::set_var("RODEO_PORT", "46123");
        match Cli::try_parse_from(["rodeo", "state"]).unwrap().command {
            Commands::State { server, .. } => assert_eq!(server.port, 46123),
            _ => unreachable!(),
        }
        match Cli::try_parse_from(["rodeo", "serve"]).unwrap().command {
            Commands::Serve { port, master_port, .. } => {
                assert_eq!(port, Some(46123));
                assert_eq!(master_port, Some(46123));
            }
            _ => unreachable!(),
        }
        match Cli::try_parse_from(["rodeo", "__spawn_canonical_client"]).unwrap().command {
            Commands::SpawnCanonicalClient { port, .. } => assert_eq!(port, Some(46123)),
            _ => unreachable!(),
        }

        // The flag wins over the env var.
        match Cli::try_parse_from(["rodeo", "state", "--port", "46200"]).unwrap().command {
            Commands::State { server, .. } => assert_eq!(server.port, 46200),
            _ => unreachable!(),
        }

        // `serve --studio`: RODEO_PORT names the master, so the backend
        // listens one above it unless --port is typed.
        assert_eq!(serve_studio_port(&["--studio"]), 46124);
        assert_eq!(serve_studio_port(&["--studio", "--master-port", "46200"]), 46201);
        assert_eq!(serve_studio_port(&["--studio", "--port", "46300"]), 46300);
        std::env::remove_var("RODEO_PORT");
        assert_eq!(serve_studio_port(&["--studio"]), config::SERVE_PORT + 1);
        assert_eq!(serve_studio_port(&["--studio", "--port", "0"]), 0);
    }

    /// The port `rodeo serve <args>` gives its studio backend in --studio mode.
    fn serve_studio_port(args: &[&str]) -> u16 {
        use clap::{CommandFactory, FromArgMatches};
        let matches = Cli::command()
            .try_get_matches_from(["rodeo", "serve"].iter().chain(args))
            .unwrap();
        match Cli::from_arg_matches(&matches).unwrap().command {
            Commands::Serve { port, master_port, .. } => studio_backend_port(
                matches.subcommand_matches("serve").unwrap(),
                port,
                master_port.unwrap_or(config::SERVE_PORT),
            ),
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod fflag_override_tests {
    use super::*;

    fn parse(value: &str) -> Result<(), String> {
        Cli::try_parse_from(["rodeo", "run", "--source", "return 1", "--fflag.override", value])
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    #[test]
    fn accepts_key_value() {
        assert!(parse("EnableLoadModule=true").is_ok());
        assert!(parse("FIntFoo=5").is_ok());
        assert!(parse("FStringBar=").is_ok());
    }

    #[test]
    fn rejects_values_without_a_key() {
        for bad in ["EnableLoadModule", "=true", " =1"] {
            let err = parse(bad).expect_err(bad);
            assert!(err.contains("expected KEY=VALUE"), "{bad}: {err}");
        }
    }
}

#[cfg(test)]
mod ree_flag_tests {
    use super::*;

    fn run(argv: &[&str]) -> (Option<String>, Option<String>, bool) {
        match Cli::try_parse_from(argv).unwrap().command {
            Commands::Run { ree, script, show_return, .. } => (ree, script, show_return),
            _ => unreachable!(),
        }
    }

    // ree's options start with `--` as rodeo's own do, so they are a value
    // of --ree only after an `=`: what follows a bare --ree stays rodeo's.
    #[test]
    fn ree_takes_its_options_after_an_equals_and_nothing_else() {
        assert_eq!(run(&["rodeo", "run", "x.luau"]), (None, Some("x.luau".into()), false));
        assert_eq!(run(&["rodeo", "run", "--ree", "x.luau"]), (Some(String::new()), Some("x.luau".into()), false));
        assert_eq!(run(&["rodeo", "run", "--ree", "--show-return", "x.luau"]), (Some(String::new()), Some("x.luau".into()), true));
        assert_eq!(
            run(&["rodeo", "run", "--ree=--roots game/shared;game/src", "--show-return", "x.luau"]),
            (Some("--roots game/shared;game/src".into()), Some("x.luau".into()), true)
        );
        assert!(Cli::try_parse_from(["rodeo", "run", "--ree", "--roots game/src", "x.luau"]).is_err());
    }
}
