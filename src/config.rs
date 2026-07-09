use clap::Parser;

/// An MCP server that lets AI agents play NetHack via a small action DSL.
#[derive(Parser, Debug, Clone)]
#[command(name = "nethack-mcp", version, about)]
pub struct Config {
    /// Command (with args) used to launch NetHack. Everything after the first
    /// token becomes an argument. Example: `nethack -u Agent`.
    #[arg(long, env = "NETHACK_CMD", default_value = "nethack")]
    pub nethack_cmd: String,

    /// Terminal width (columns) passed to NetHack via the pty.
    #[arg(long, env = "NETHACK_COLS", default_value_t = 80)]
    pub cols: u16,

    /// Terminal height (rows) passed to NetHack via the pty.
    #[arg(long, env = "NETHACK_ROWS", default_value_t = 24)]
    pub rows: u16,

    /// Optional file path to mirror the raw NetHack terminal stream to, so a
    /// human can `tail -f` it and watch the game. Disabled when empty.
    #[arg(long, env = "NETHACK_MIRROR")]
    pub mirror: Option<String>,

    /// Milliseconds to wait for NetHack to settle after sending actions before
    /// we snapshot the screen for the agent.
    #[arg(long, env = "NETHACK_SETTLE_MS", default_value_t = 250)]
    pub settle_ms: u64,

    /// Maximum number of actions allowed in a single `execute_actions` chunk,
    /// to prevent runaway loops.
    #[arg(long, env = "NETHACK_MAX_CHUNK", default_value_t = 64)]
    pub max_chunk: usize,

    /// NetHack player name (passed as `-u <name>`). Empty = let NetHack ask.
    #[arg(long, env = "NETHACK_PLAYER")]
    pub player: Option<String>,
}

impl Config {
    /// A sensible default config for spawning a fresh session from a tool
    /// call (rather than from parsed CLI args).
    pub fn default_for_spawn() -> Self {
        Self {
            nethack_cmd: "nethack".into(),
            cols: 80,
            rows: 24,
            mirror: None,
            settle_ms: 700,
            max_chunk: 64,
            player: None,
        }
    }

    /// Split the nethack command into program + args.
    pub fn nethack_argv(&self) -> Vec<String> {
        let mut parts: Vec<String> = self
            .nethack_cmd
            .split_whitespace()
            .map(String::from)
            .collect();
        if let Some(name) = &self.player {
            // Ensure a -u flag exists.
            if !parts.iter().any(|p| p == "-u") {
                parts.push("-u".into());
                parts.push(name.clone());
            }
        }
        parts
    }
}
