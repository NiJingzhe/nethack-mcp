//! The MCP server surface. Exposes a small set of tools to the agent:
//!
//! - `execute_actions`: parse & run an action chunk, return the new state.
//! - `get_state`: snapshot the current LLM-friendly game state.
//! - `get_map`: full ASCII screen (for when the nearby window isn't enough).
//! - `get_inventory`: open the inventory menu and return its text.
//! - `send_keys`: escape hatch — send raw keystrokes.
//! - `dsl_reference`: return the DSL cheat sheet.

use std::sync::{Arc, Mutex};

use rmcp::{
    handler::server::{tool::ToolRouter, wrapper::Parameters},
    schemars, ServerHandler,
};
use rmcp::{tool, tool_router, Json};
use serde::Serialize;

use crate::config::Config;
use crate::dsl;
use crate::nethack_cmd;
use crate::session::Session;
use crate::state::GameState;

pub struct NethackServer {
    session: Arc<Mutex<Option<Session>>>,
    max_chunk: usize,
}

impl NethackServer {
    pub fn new(_cfg: &Config) -> anyhow::Result<Self> {
        // The agent starts the game itself via the `start_game` tool. We only
        // carry over max_chunk from the CLI config as a default.
        Ok(Self {
            session: Arc::new(Mutex::new(None)),
            max_chunk: _cfg.max_chunk,
        })
    }

    /// Run a closure with the current session (if any) under a short-lived
    /// lock. Returns an error string if no game is running.
    fn with_session<R>(&self, f: impl FnOnce(&Session) -> R) -> Result<R, String> {
        let g = self.session.lock().map_err(|e| e.to_string())?;
        match g.as_ref() {
            Some(s) => Ok(f(s)),
            None => Err("no game running — call `start_game` first".into()),
        }
    }
}

// ---------- Typed tool outputs (rmcp requires `outputSchema` root = object) --

#[derive(Serialize, schemars::JsonSchema)]
pub struct ExecuteActionsOutput {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<GameState>,
    #[schemars(schema_with = "crate::schema::unsigned_integer")]
    pub bytes_written: usize,
    /// Full screen text after the actions executed.
    pub map: String,
}

#[derive(Serialize, schemars::JsonSchema)]
pub struct GetStateOutput {
    pub state: GameState,
}

#[derive(Serialize, schemars::JsonSchema)]
pub struct GetInventoryOutput {
    pub inventory_text: String,
    pub state: GameState,
}

#[derive(Serialize, schemars::JsonSchema)]
pub struct SendKeysOutput {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[schemars(schema_with = "crate::schema::unsigned_integer")]
    pub bytes_written: usize,
    pub state: GameState,
    /// Full screen text after the keys were sent.
    pub map: String,
}

#[derive(Serialize, schemars::JsonSchema)]
pub struct TextOutput {
    pub text: String,
}

#[derive(Serialize, schemars::JsonSchema)]
pub struct StartGameOutput {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[schemars(schema_with = "crate::schema::u16_integer")]
    pub cols: u16,
    #[schemars(schema_with = "crate::schema::u16_integer")]
    pub rows: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mirror: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player: Option<String>,
    pub nethack_cmd: String,
    /// Initial screen text after the game launches.
    pub map: String,
}

#[derive(Serialize, schemars::JsonSchema)]
pub struct PickCharacterOutput {
    pub ok: bool,
    pub auto: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub race: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alignment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub state: GameState,
    /// Last screen dump after character selection (for debugging menus).
    pub screen: String,
}

#[tool_router(server_handler)]
impl NethackServer {
    #[tool(
        name = "start_game",
        description = "(Re)launch the NetHack process with a fresh PTY session. Use this at the \
        very start, or to restart after death/quit. Any previous session is killed first. The \
        `mirror` path, if set, receives a live copy of the raw NetHack terminal stream so a human \
        can `tail -f` it and watch the game."
    )]
    async fn start_game(
        &self,
        Parameters(p): Parameters<StartGameParams>,
    ) -> Json<StartGameOutput> {
        // Kill any existing session.
        if let Ok(mut g) = self.session.lock() {
            if g.is_some() {
                *g = None; // drops the old Session → kills child
            }
        }
        // Build a config from defaults + the agent's overrides.
        let mut cfg = Config::default_for_spawn();
        cfg.nethack_cmd = p.nethack_cmd.unwrap_or_else(|| cfg.nethack_cmd);
        if let Some(cols) = p.cols {
            cfg.cols = cols;
        }
        if let Some(rows) = p.rows {
            cfg.rows = rows;
        }
        cfg.player = p.player.or(cfg.player);
        cfg.mirror = p.mirror;
        cfg.settle_ms = p.settle_ms.unwrap_or(cfg.settle_ms);
        cfg.max_chunk = p.max_chunk.unwrap_or(cfg.max_chunk);

        match Session::spawn(&cfg) {
            Ok(s) => {
                let cols = s.cols() as u16;
                let rows = s.rows() as u16;
                // Wait for the initial screen to render.
                std::thread::sleep(std::time::Duration::from_millis(800));
                let map = s.screen_text();
                let mut g = self.session.lock().expect("session mutex");
                *g = Some(s);
                Json(StartGameOutput {
                    ok: true,
                    error: None,
                    cols,
                    rows,
                    mirror: cfg.mirror,
                    player: cfg.player,
                    nethack_cmd: cfg.nethack_cmd,
                    map,
                })
            }
            Err(e) => Json(StartGameOutput {
                ok: false,
                error: Some(e.to_string()),
                cols: 0,
                rows: 0,
                mirror: cfg.mirror,
                player: cfg.player,
                nethack_cmd: cfg.nethack_cmd,
                map: String::new(),
            }),
        }
    }

    #[tool(
        name = "execute_actions",
        description = "Run a chunk of NetHack actions written in the action DSL and return the \
        resulting game state. Actions are separated by `;` or newlines. Quoted strings may contain \
        semicolons. \
        IMPORTANT: `move <dir> [n]` means WALK that many single-tile steps in the given compass \
        direction (default 1) — it is NOT a path-to-destination command. The hero steps one tile \
        at a time and will stop early if blocked. Example: `move n; move n; wait 3; wield a; \
        quaff b; fight e; descend`."
    )]
    async fn execute_actions(
        &self,
        Parameters(params): Parameters<ExecuteActionsParams>,
    ) -> Json<ExecuteActionsOutput> {
        let actions = match dsl::parse_chunk(&params.actions, self.max_chunk) {
            Ok(a) => a,
            Err(e) => {
                let state = self.with_session(|s| s.snapshot()).ok();
                let map = self.with_session(|s| s.screen_text()).unwrap_or_default();
                return Json(ExecuteActionsOutput {
                    ok: false,
                    error: Some(format!("parse error: {e}")),
                    state,
                    bytes_written: 0,
                    map,
                });
            }
        };

        // Process actions. Pickup and farlook need screen-dependent prompt
        // handling. Other actions are encoded and sent in batches for
        // efficiency.
        let settle = self
            .with_session(|s| s.settle)
            .unwrap_or(std::time::Duration::from_millis(700));
        let mut bytes_written = 0usize;
        let mut batch = Vec::new();
        let mut had_error: Option<String> = None;
        let mut last_observation: Option<String> = None;

        for action in &actions {
            if matches!(action, dsl::Action::Pickup | dsl::Action::FarLook(_)) {
                // Flush pending batch first.
                if !batch.is_empty() {
                    if let Err(e) = self.with_session(|s| s.execute(&batch)) {
                        had_error = Some(format!("execution error: {e}"));
                        break;
                    }
                    bytes_written += batch.len();
                    batch.clear();
                }

                match action {
                    dsl::Action::Pickup => {
                        // Interactive pickup — returns the menu screen.
                        match self.with_session(|s| handle_pickup(s, settle)) {
                            Ok(Ok(menu)) => {
                                // If a "Pick up what?" menu is showing,
                                // return it to the model so it can choose
                                // items.
                                if menu.to_ascii_lowercase().contains("pick up what") {
                                    had_error = Some(format!("PICKUP_MENU:\n{menu}"));
                                    break;
                                }
                            }
                            Ok(Err(e)) => {
                                had_error = Some(format!("pickup error: {e}"));
                                break;
                            }
                            Err(e) => {
                                had_error = Some(format!("pickup error: {e}"));
                                break;
                            }
                        }
                        bytes_written += 1; // the `,` key
                    }
                    dsl::Action::FarLook(target) => {
                        match self.with_session(|s| handle_farlook(s, target, settle)) {
                            Ok(Ok((_screen, n, observation))) => {
                                bytes_written += n;
                                if !observation.is_empty() {
                                    last_observation = Some(observation);
                                }
                            }
                            Ok(Err(e)) => {
                                had_error = Some(format!("farlook error: {e}"));
                                break;
                            }
                            Err(e) => {
                                had_error = Some(format!("farlook error: {e}"));
                                break;
                            }
                        }
                    }
                    _ => unreachable!(),
                }
            } else {
                batch.extend(nethack_cmd::encode(action));
            }
        }

        // Flush remaining batch.
        if had_error.is_none() && !batch.is_empty() {
            if let Err(e) = self.with_session(|s| s.execute(&batch)) {
                had_error = Some(format!("execution error: {e}"));
            }
            bytes_written += batch.len();
        }

        let mut state = self.with_session(|s| s.snapshot()).ok();
        if let (Some(state), Some(observation)) = (state.as_mut(), last_observation) {
            if state.message.trim().is_empty() {
                state.message = observation;
            }
        }
        let map = self.with_session(|s| s.screen_text()).unwrap_or_default();
        match &had_error {
            Some(e) => Json(ExecuteActionsOutput {
                ok: false,
                error: Some(e.clone()),
                state,
                bytes_written,
                map,
            }),
            None => Json(ExecuteActionsOutput {
                ok: true,
                error: None,
                state,
                bytes_written,
                map,
            }),
        }
    }

    #[tool(
        name = "get_state",
        description = "Snapshot the current LLM-friendly game state: message line, hero vitals, \
        visible monsters/items (full level), terrain features (only within the `nearby` radius \
        of the hero), a small ASCII `nearby` window centered on the hero, and `moves` — for each \
        of the 8 compass directions, how many contiguous walkable tiles extend from the hero \
        before an obstacle. Prefer this over `get_map`."
    )]
    async fn get_state(&self) -> Json<GetStateOutput> {
        match self.with_session(|s| s.snapshot()) {
            Ok(state) => Json(GetStateOutput { state }),
            Err(e) => {
                let mut state = GameState::default();
                state.message = e;
                Json(GetStateOutput { state })
            }
        }
    }

    #[tool(
        name = "get_map",
        description = "Return the full NetHack terminal screen as plain text (cols x rows). Use \
        sparingly — prefer `get_state`'s `nearby` window for tactical decisions."
    )]
    async fn get_map(&self) -> Json<TextOutput> {
        match self.with_session(|s| s.screen_text()) {
            Ok(text) => Json(TextOutput { text }),
            Err(e) => Json(TextOutput { text: e }),
        }
    }

    #[tool(
        name = "get_inventory",
        description = "Open the inventory screen (`i`) and return its text. NetHack keeps the menu \
        open; follow up with `execute_actions` `cancel` (or `more`) to close it."
    )]
    async fn get_inventory(&self) -> Json<GetInventoryOutput> {
        let res = self.with_session(|s| {
            let _ = s.write_bytes(&[b'i']);
            std::thread::sleep(std::time::Duration::from_millis(200));
            let inventory_text = s.screen_text();
            let state = s.snapshot();
            (inventory_text, state)
        });
        match res {
            Ok((inventory_text, state)) => Json(GetInventoryOutput {
                inventory_text,
                state,
            }),
            Err(e) => {
                let mut state = GameState::default();
                state.message = e;
                Json(GetInventoryOutput {
                    inventory_text: String::new(),
                    state,
                })
            }
        }
    }

    #[tool(
        name = "send_keys",
        description = "Escape hatch: send raw keystrokes directly to NetHack. Accepts a plain \
        string written byte-for-byte. Prefer the DSL's `raw` action when possible."
    )]
    async fn send_keys(&self, Parameters(p): Parameters<SendKeysParams>) -> Json<SendKeysOutput> {
        let bytes = p.keys.into_bytes();
        let n = bytes.len();
        match self.with_session(|s| {
            s.write_bytes(&bytes)?;
            std::thread::sleep(std::time::Duration::from_millis(200));
            let state = s.snapshot();
            let map = s.screen_text();
            Ok::<_, std::io::Error>((state, map))
        }) {
            Ok(Ok((state, map))) => Json(SendKeysOutput {
                ok: true,
                error: None,
                bytes_written: n,
                state,
                map,
            }),
            Ok(Err(e)) => Json(SendKeysOutput {
                ok: false,
                error: Some(e.to_string()),
                bytes_written: 0,
                state: GameState::default(),
                map: String::new(),
            }),
            Err(e) => Json(SendKeysOutput {
                ok: false,
                error: Some(e),
                bytes_written: 0,
                state: GameState::default(),
                map: String::new(),
            }),
        }
    }

    #[tool(
        name = "dsl_reference",
        description = "Return a reference document describing every action DSL verb and its \
        arguments, plus the NetHack glyph legend."
    )]
    async fn dsl_reference(&self) -> Json<TextOutput> {
        Json(TextOutput {
            text: dsl_reference_text(),
        })
    }

    #[tool(
        name = "pick_character",
        description = "Drive NetHack's character selection menus. When `auto=true` NetHack \
        randomly rolls the entire character. Otherwise each of `role`, `race`, \
        `gender`, `alignment` (when provided) is matched against the current \
        menu by reading the screen; omitted fields pick NetHack's random (`*`). \
        Call this exactly once at the start of a fresh game, after \
        `start_game`, and before any `execute_actions` / `get_state`."
    )]
    async fn pick_character(
        &self,
        Parameters(p): Parameters<PickCharacterParams>,
    ) -> Json<PickCharacterOutput> {
        let err_out = |e: String| {
            let mut state = GameState::default();
            state.message = e.clone();
            Json(PickCharacterOutput {
                ok: false,
                auto: p.auto,
                role: None,
                race: None,
                gender: None,
                alignment: None,
                error: Some(e),
                state,
                screen: String::new(),
            })
        };

        let res = self.with_session(|s| {
            // Step 0: Wait for the initial "Shall I pick ..." prompt.
            let mut picked_role = None;
            let mut picked_race = None;
            let mut picked_gender = None;
            let mut picked_align = None;
            let mut err: Option<String> = None;

            if p.auto {
                let _ = s.write_bytes(b"y\n");
                std::thread::sleep(std::time::Duration::from_millis(1200));
                let state = s.snapshot();
                let screen = s.screen_text();
                return (
                    true,
                    picked_role,
                    picked_race,
                    picked_gender,
                    picked_align,
                    err,
                    state,
                    screen,
                );
            }

            // Wait for the initial prompt to appear, then answer `n`.
            for _ in 0..20 {
                let screen = s.screen_text();
                if screen.to_ascii_lowercase().contains("shall i pick")
                    || screen.to_ascii_lowercase().contains("pick character")
                {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            let _ = s.write_bytes(b"n");
            std::thread::sleep(std::time::Duration::from_millis(900));

            // Step 1: Loop reading the screen, identifying which menu is
            // showing, and picking the matching field. Stop when we see
            // "Is this ok?" or the dungeon.
            let settle = std::time::Duration::from_millis(700);
            for _ in 0..10 {
                let screen = s.screen_text();
                let lower = screen.to_ascii_lowercase();

                // Check for confirmation prompt.
                if lower.contains("is this ok") {
                    let _ = s.write_bytes(b"y");
                    std::thread::sleep(std::time::Duration::from_millis(1200));
                    break;
                }

                // Check if we've entered the dungeon (no menu).
                if lower.contains("welcome to nethack") || lower.contains("dlvl:") {
                    break;
                }

                // Identify the current menu by its title.
                let field = if lower.contains("pick a role")
                    || lower.contains("pick role")
                    || lower.contains("role or profession")
                {
                    Some(("role", p.role.as_deref()))
                } else if lower.contains("pick a race")
                    || lower.contains("pick race")
                    || lower.contains("race or species")
                {
                    Some(("race", p.race.as_deref()))
                } else if lower.contains("pick a gender")
                    || lower.contains("pick gender")
                    || lower.contains("gender")
                {
                    Some(("gender", p.gender.as_deref()))
                } else if lower.contains("pick an alignment")
                    || lower.contains("pick alignment")
                    || lower.contains("alignment or creed")
                {
                    Some(("alignment", p.alignment.as_deref()))
                } else {
                    None
                };

                let Some((field_name, value)) = field else {
                    // Unknown screen — try sending space/enter to advance.
                    let _ = s.write_bytes(b" ");
                    std::thread::sleep(settle);
                    continue;
                };
                match pick_menu(s, value, settle) {
                    Ok(picked) => match field_name {
                        "role" => picked_role = Some(picked),
                        "race" => picked_race = Some(picked),
                        "gender" => picked_gender = Some(picked),
                        "alignment" => picked_align = Some(picked),
                        _ => {}
                    },
                    Err(e) => {
                        err = Some(e);
                        break;
                    }
                }
            }

            // Final confirmation if we haven't already.
            // Check if we're still on "Is this ok?"
            let screen = s.screen_text();
            if screen.to_ascii_lowercase().contains("is this ok") {
                let _ = s.write_bytes(b"y");
                std::thread::sleep(std::time::Duration::from_millis(1200));
            }

            let state = s.snapshot();
            let screen = s.screen_text();
            (
                false,
                picked_role,
                picked_race,
                picked_gender,
                picked_align,
                err,
                state,
                screen,
            )
        });

        match res {
            Ok((auto, role, race, gender, align, err, state, screen)) => {
                Json(PickCharacterOutput {
                    ok: err.is_none(),
                    auto,
                    role,
                    race,
                    gender,
                    alignment: align,
                    error: err,
                    state,
                    screen,
                })
            }
            Err(e) => err_out(e),
        }
    }
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct StartGameParams {
    /// Command used to launch NetHack (with args), e.g. `nethack` or
    /// `nethack -u Agent`. Defaults to `nethack`.
    pub nethack_cmd: Option<String>,
    /// Terminal width (columns). Default 80.
    #[schemars(schema_with = "crate::schema::nullable_u16_integer")]
    pub cols: Option<u16>,
    /// Terminal height (rows). Default 24.
    #[schemars(schema_with = "crate::schema::nullable_u16_integer")]
    pub rows: Option<u16>,
    /// Player name passed as `-u <name>`. Empty = let NetHack ask.
    pub player: Option<String>,
    /// File path to mirror the raw NetHack terminal stream to, so a human can
    /// `tail -f` it and watch the game. Empty/None = no mirror.
    pub mirror: Option<String>,
    /// Milliseconds to wait for NetHack to settle after sending actions.
    /// Default 700.
    #[schemars(schema_with = "crate::schema::nullable_unsigned_integer")]
    pub settle_ms: Option<u64>,
    /// Maximum actions per `execute_actions` chunk. Default 64.
    #[schemars(schema_with = "crate::schema::nullable_unsigned_integer")]
    pub max_chunk: Option<usize>,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct ExecuteActionsParams {
    /// The action chunk, e.g. `move n; run ne; wait 2; quaff b; descend`.
    actions: String,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct SendKeysParams {
    /// Raw keystrokes to send verbatim.
    keys: String,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct PickCharacterParams {
    /// If true, let NetHack auto-roll the whole character (answers `y` to the
    /// initial prompt). When true the other fields are ignored.
    #[serde(default)]
    pub auto: bool,
    /// Role name, e.g. "Archeologist", "Barbarian", "Knight", "Wizard",
    /// "Valkyrie". Leave empty to pick a random role (press `*`).
    pub role: Option<String>,
    /// Race name, e.g. "human", "elf", "dwarf", "gnome", "orc". Leave empty
    /// for random.
    pub race: Option<String>,
    /// Gender: "male" or "female". Leave empty for random.
    pub gender: Option<String>,
    /// Alignment: "lawful", "neutral", "chaotic". Leave empty for random.
    pub alignment: Option<String>,
}

/// Interactive pickup: clear `--More--`, send `,`, detect "Pick up what?"
/// menu. If a menu appears, return its text so the caller (model) can decide
/// which items to pick. The model then sends the item letters via `send_keys`
/// or `raw` to select and confirm.
fn handle_pickup(session: &Session, settle: std::time::Duration) -> anyhow::Result<String> {
    // 1. Clear any pending --More-- prompt.
    let screen = session.screen_text();
    if screen.contains("--More--") {
        session.write_bytes(b" ")?;
        std::thread::sleep(settle);
    }

    // 2. Send pickup key.
    session.write_bytes(b",")?;
    std::thread::sleep(settle);

    // 3. Return the current screen (menu or "nothing to pick up" message).
    Ok(session.screen_text())
}

/// NetHack `;` farlook. This is intentionally separate from `look` (`:`): it
/// enters cursor mode, moves the cursor to a requested map cell, then confirms
/// with `.` so NetHack prints the authoritative description on the message line.
fn handle_farlook(
    session: &Session,
    target: &dsl::LookTarget,
    settle: std::time::Duration,
) -> anyhow::Result<(String, usize, String)> {
    clear_more(session, settle)?;

    let state = session.snapshot();
    if state.hero.x < 0 || state.hero.y < 0 {
        anyhow::bail!("cannot farlook: hero position is not visible");
    }

    let (dx, dy) = match target {
        dsl::LookTarget::Here => (0, 0),
        dsl::LookTarget::Dir(dir, steps) => {
            let (dx, dy) = dir.delta();
            (dx * *steps as i32, dy * *steps as i32)
        }
        dsl::LookTarget::Offset { dx, dy } => (*dx, *dy),
        dsl::LookTarget::At { x, y } => (*x - state.hero.x, *y - state.hero.y),
    };

    let mut bytes_written = 0usize;

    session.write_bytes(b";")?;
    bytes_written += 1;
    std::thread::sleep(settle);

    // First use of farlook may display a `--More--` prompt and then a tip
    // screen. Clear both while staying in farlook cursor mode.
    for _ in 0..6 {
        let screen = session.screen_text();
        let lower = screen.to_ascii_lowercase();
        if screen.contains("--More--") {
            session.write_bytes(b" ")?;
            bytes_written += 1;
            std::thread::sleep(settle);
            continue;
        }
        if lower.contains("tip: farlooking") || lower.contains("farlooking or selecting") {
            session.write_bytes(&[0x1b])?;
            bytes_written += 1;
            std::thread::sleep(settle);
            continue;
        }
        break;
    }

    let mut cursor = Vec::new();
    nethack_cmd::push_cursor_path(&mut cursor, dx, dy);
    cursor.push(b'.');
    session.write_bytes(&cursor)?;
    bytes_written += cursor.len();
    std::thread::sleep(settle);
    let inspected_screen = session.screen_text();
    let observation = inspected_screen
        .lines()
        .next()
        .unwrap_or_default()
        .trim()
        .to_string();

    // Farlook remains in cursor mode after printing the description. Exit it so
    // subsequent DSL movement/save actions control the hero again.
    session.write_bytes(&[0x1b])?;
    bytes_written += 1;
    std::thread::sleep(settle);

    Ok((session.screen_text(), bytes_written, observation))
}

fn clear_more(session: &Session, settle: std::time::Duration) -> anyhow::Result<usize> {
    let screen = session.screen_text();
    if screen.contains("--More--") {
        session.write_bytes(b" ")?;
        std::thread::sleep(settle);
        Ok(1)
    } else {
        Ok(0)
    }
}

/// Read the current NetHack menu screen and pick the entry matching `target`
/// (case-insensitive substring). When `target` is `None` or empty, send `*`
/// (random). Retries screen reads for a short while to tolerate render lag.
fn pick_menu(
    session: &Session,
    target: Option<&str>,
    settle: std::time::Duration,
) -> Result<String, String> {
    let want = target.map(|s| s.trim()).filter(|s| !s.is_empty());
    match want {
        None => {
            session.write_bytes(b"*").map_err(|e| e.to_string())?;
            std::thread::sleep(settle);
            Ok("random".to_string())
        }
        Some(name) => {
            let lower = name.to_ascii_lowercase();
            // Retry a few times in case the menu hasn't rendered yet.
            let mut letter = None;
            for _ in 0..10 {
                if let Some(c) = session.find_menu_letter(&lower) {
                    letter = Some(c);
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(150));
            }
            match letter {
                Some(c) => {
                    // NetHack menus select on the single key press; no newline.
                    session.write_bytes(&[c as u8]).map_err(|e| e.to_string())?;
                    std::thread::sleep(settle);
                    Ok(name.to_string())
                }
                None => Err(format!("no menu entry matching `{}`", name)),
            }
        }
    }
}

fn dsl_reference_text() -> String {
    r#"NetHack Action DSL Reference
============================
A chunk is a sequence of actions separated by `;` or newlines. Directions are
`n s e w ne nw se sw` (compass names also accepted, e.g. `north`, `southeast`).
Item slots are single letters from the inventory (e.g. `a`, `b`, `...`).

Movement / rest:
  move <dir> [n]        WALK n single-tile steps in <dir> (default 1). This steps
                        one tile at a time in the compass direction — it is NOT a
                        path-to-destination command; the hero stops early if the
                        next tile is blocked. e.g. `move n 3` walks 3 tiles north.
  run <dir>             run in a direction until something interesting
  wait [n]              rest n turns (default 1);  also `rest`
  descend / ascend      go down / up stairs ( > / < )
  search [n]            search adjacent tiles n times

Combat:
  fight <dir>           force-attack in a direction (F)
  fire <dir>            fire quivered ranged weapon (f)
  throw <item> <dir>    throw item from inventory (t)
  zap <item> [dir]      zap a wand (z)
  cast <spell> [dir]    cast a spell (Z)
  apply <item> [dir]    apply a tool (a)
  kick <dir>            kick (extended #kick)
  force <dir>           force a door (extended #force)

Items / inventory:
  wield [slot]           wield a weapon (w)
  wear <slot>            put on armor (W)
  takeoff [slot]         take off armor (T)
  remove <slot>          remove ring/amulet (A)
  puton <slot>           put on ring/amulet (P)
  drop <slots>           drop items; slots comma- or space-separated (d)
  dropgold <amount>      drop N gold pieces
  pickup / pick          pick up items (,)
  quaff <slot>           drink a potion (q)
  read <slot>            read a scroll/book (r)
  eat <slot>             eat food (e)
  open <dir> / close <dir>   open / close a door (o / c)
  look                   look at the current location (:)
  farlook [target]       inspect a map cell with NetHack farlook (;), then read
                         the message line. Targets: `here`, `<dir> [steps]`,
                         `offset <dx> <dy>`, `at <x> <y>`. Aliases: `inspect`,
                         `examine`, `lookat`. `look <target>` also farlooks.
                         Examples: `farlook nw 2`, `inspect at 47 7`,
                         `look offset -1 -1`.
  whatis <glyph>         ask what a glyph is (/)

Extended commands:
  pray / offer / pay / wipe / conduct
  chat [dir]             chat with an adjacent creature (#chat)
  turn [dir]             turn undead (#turn)
  name <what> <name>     name an item or creature (#name)
  dip <item>             dip something (#dip)

Discovery / meta:
  inventory              open inventory menu (i)  — follow with `cancel`
  discoveries            list discovered items (\\)
  attributes             show character sheet (Ctrl-X)
  save / quit            save & quit
  confirm                answer `y` to a yes/no prompt
  cancel                 send Escape (dismiss menus / prompts)
  more                   dismiss a `--More--` prompt (space)
  raw "<keys>"           send raw keystrokes verbatim (escapes: \n \t \r \e)

NetHack glyph legend (map):
  @   hero            .  floor (lit)       space  dark / unexplored
  - | walls           #  corridor          +  closed door    '  open door
  < > stairs up/down  ^  trap (visible)    _  altar          {  fountain
  }   water/moat      \\ boulder           ~  pool/swallow
  $   gold            )  weapon            (  tool            [  armor
  =   ring            "  amulet            *  gem/rock        !  potion
  ?   scroll          /  wand              %  food            +  spellbook (contextual)
  a-z A-Z monsters    &  demon             ;  sea creature   :  eye/lizard

Examples:
  explore:        move n 3; move e 2; search 3; move n 2
  fight:          fight e; fire n; fight e
  heal:           quaff b; wait 5
  descend a level: descend
"#
    .to_string()
}
