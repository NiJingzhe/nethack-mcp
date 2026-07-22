//! Parses the virtual screen into an LLM-friendly structured game state.
//!
//! NetHack's tty layout (24x80 by default):
//!   row 0          : current message line (sometimes "--More--")
//!   rows 1..rows-3 : dungeon map (the hero `@` lives here)
//!   rows-2, rows-1 : two status lines (title + vitals)
//!
//! We extract: recent message, hero position, vitals (HP/Pw/AC/Gold/Level/XP/
//! Turn), visible monsters, visible items, terrain features, and a small
//! `nearby` ASCII window plus color-aware cells centered on the hero for
//! tactical reasoning.

use rmcp::schemars::JsonSchema;
use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize, JsonSchema)]
pub struct GameState {
    pub message: String,
    pub needs_more: bool,
    pub hero: Hero,
    pub vitals: Vitals,
    pub visible_monsters: Vec<Entity>,
    pub visible_items: Vec<Entity>,
    /// Terrain features within `nearby.radius` of the hero only (not the
    /// whole level). Keeps the payload small and focused on the local area.
    pub features: Vec<Feature>,
    /// For each of the 8 compass directions, how many contiguous walkable
    /// tiles extend from the hero in a straight line before hitting an
    /// obstacle (wall, closed door, boulder, monster, edge of map).
    pub moves: Vec<DirectionMoves>,
    pub nearby: NearbyView,
    pub raw_status_lines: [String; 2],
}

#[derive(Debug, Clone, Default, Serialize, JsonSchema)]
pub struct DirectionMoves {
    /// Compass direction: "N", "NE", "E", "SE", "S", "SW", "W", "NW".
    pub dir: String,
    /// Number of walkable tiles in that direction (0 = blocked immediately).
    #[schemars(schema_with = "crate::schema::unsigned_integer")]
    pub steps: u32,
}

#[derive(Debug, Clone, Default, Serialize, JsonSchema)]
pub struct Hero {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Default, Serialize, JsonSchema)]
pub struct Vitals {
    pub role: String,
    pub race: String,
    pub gender: String,
    pub alignment: String,
    #[schemars(schema_with = "crate::schema::nullable_unsigned_integer")]
    pub level: Option<u32>,
    #[schemars(schema_with = "crate::schema::nullable_unsigned_integer")]
    pub xp_level: Option<u32>,
    #[schemars(schema_with = "crate::schema::nullable_unsigned_integer")]
    pub xp_points: Option<u32>,
    pub hp: Option<i32>,
    pub hp_max: Option<i32>,
    pub pw: Option<i32>,
    pub pw_max: Option<i32>,
    pub ac: Option<i32>,
    pub gold: Option<i32>,
    #[schemars(schema_with = "crate::schema::nullable_unsigned_integer")]
    pub turn: Option<u64>,
    pub conditions: Vec<String>,
    pub hunger: Option<String>,
    pub encumbrance: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Entity {
    pub glyph: char,
    pub x: i32,
    pub y: i32,
    /// Compass direction relative to the hero, e.g. "N", "NE", "S".
    pub dir_from_hero: String,
    pub manhattan: i32,
    /// Foreground color code from SGR / xterm-256color.
    #[serde(skip_serializing_if = "is_zero", default)]
    #[schemars(schema_with = "crate::schema::u8_integer")]
    pub fg: u8,
    /// Human-readable foreground color name.
    pub color: String,
    /// Coarse color meaning useful for tactical decisions.
    pub color_role: String,
    /// For creatures, color-derived relationship when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attitude: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Feature {
    pub kind: String,
    pub glyph: char,
    pub x: i32,
    pub y: i32,
    pub dir_from_hero: String,
    /// Foreground color code from SGR (0 = default). Useful to distinguish
    /// e.g. brown open doors from gray walls when both share the same glyph.
    #[serde(skip_serializing_if = "is_zero", default)]
    #[schemars(schema_with = "crate::schema::u8_integer")]
    pub fg: u8,
    /// Human-readable foreground color name.
    pub color: String,
    /// Coarse color meaning: hostile, interactable, remembered, or
    /// terrain_or_friendly.
    pub color_role: String,
}

fn is_zero(v: &u8) -> bool {
    *v == 0
}

#[derive(Debug, Clone, Default, Serialize, JsonSchema)]
pub struct NearbyView {
    #[schemars(schema_with = "crate::schema::unsigned_integer")]
    pub radius: usize,
    #[schemars(schema_with = "crate::schema::unsigned_integer")]
    pub cols: usize,
    #[schemars(schema_with = "crate::schema::unsigned_integer")]
    pub rows: usize,
    /// Hero offset within the grid (col, row).
    #[schemars(schema_with = "crate::schema::unsigned_integer")]
    pub hero_col: usize,
    #[schemars(schema_with = "crate::schema::unsigned_integer")]
    pub hero_row: usize,
    pub rows_text: Vec<String>,
    /// Same nearby window as structured cells, preserving foreground color so
    /// the agent does not need to infer semantics from ASCII alignment alone.
    pub cells: Vec<NearbyCell>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct NearbyCell {
    pub x: i32,
    pub y: i32,
    pub glyph: char,
    pub kind: String,
    pub walkable: bool,
    #[serde(skip_serializing_if = "is_zero", default)]
    #[schemars(schema_with = "crate::schema::u8_integer")]
    pub fg: u8,
    pub color: String,
    pub color_role: String,
}

impl NearbyView {
    pub fn empty() -> Self {
        Self {
            radius: 0,
            cols: 0,
            rows: 0,
            hero_col: 0,
            hero_row: 0,
            rows_text: vec![],
            cells: vec![],
        }
    }
}

const NEARBY_RADIUS: usize = 6;

pub fn parse(screen: &crate::terminal::Screen) -> GameState {
    let rows = screen.rows;

    // Message line = row 0 (trimmed). NetHack sometimes leaves the previous
    // message; that's fine, the agent sees the latest rendered one.
    let message = screen.row_string(0).trim().to_string();
    let needs_more = message.ends_with("--More--") || message.contains("--More--");

    // Map region: rows 1 .. rows-3 (last 2 rows are status).
    let map_top = 1usize;
    let map_bottom = rows.saturating_sub(2);

    // Find hero '@'.
    let mut hero_x: i32 = -1;
    let mut hero_y: i32 = -1;
    for r in map_top..map_bottom {
        let row = screen.row_string(r);
        if let Some(c) = row.find('@') {
            hero_x = c as i32;
            hero_y = r as i32;
            break;
        }
    }

    let hero = Hero {
        x: hero_x,
        y: hero_y,
    };

    // Status lines.
    let status1 = if map_bottom < rows {
        screen.row_string(rows - 2)
    } else {
        String::new()
    };
    let status2 = if rows >= 1 {
        screen.row_string(rows - 1)
    } else {
        String::new()
    };
    let vitals = parse_vitals(&status1, &status2);

    // Scan entities & features. Iterate the grid directly (not row_string) so
    // we keep each cell's SGR color, which is needed to tell open doors
    // (brown/yellow `|`/`-`) apart from walls (gray `|`/`-`).
    let mut monsters = Vec::new();
    let mut items = Vec::new();
    let mut features = Vec::new();
    let hxu = if hero_x >= 0 { hero_x as usize } else { 0 };
    let hyu = if hero_y >= 0 { hero_y as usize } else { 0 };
    let r = NEARBY_RADIUS;
    let feat_col0 = hxu.saturating_sub(r);
    let feat_col1 = (hxu + r + 1).min(screen.cols);
    let feat_row0 = hyu.saturating_sub(r).max(map_top);
    let feat_row1 = (hyu + r + 1).min(map_bottom);

    for rr in map_top..map_bottom {
        let row_text = screen.row_string(rr);
        if is_text_overlay_row(&row_text) {
            continue;
        }
        let overlay_prefix_end = text_overlay_prefix_end(&row_text);
        for col in 0..screen.cols {
            if overlay_prefix_end.is_some_and(|end| col < end) {
                continue;
            }
            let cell = match screen.cell(col, rr) {
                Some(c) => c,
                None => continue,
            };
            let ch = cell.ch;
            if ch == ' ' {
                continue;
            }
            let x = col as i32;
            let y = rr as i32;
            // Skip the hero cell itself.
            if x == hero_x && y == hero_y {
                continue;
            }
            // Monsters & items are sparse/important: keep full visible range.
            // Features (walls, floors, corridors) are dense: keep only those
            // within the nearby radius to keep the payload small.
            let in_nearby =
                rr >= feat_row0 && rr < feat_row1 && col >= feat_col0 && col < feat_col1;
            classify(
                ch,
                x,
                y,
                hero_x,
                hero_y,
                cell.fg,
                in_nearby,
                &mut monsters,
                &mut items,
                &mut features,
            );
        }
    }

    let nearby = build_nearby(screen, hero_x, hero_y, map_top, map_bottom);
    let moves = compute_moves(screen, hero_x, hero_y, map_top, map_bottom);

    GameState {
        message,
        needs_more,
        hero,
        vitals,
        visible_monsters: monsters,
        visible_items: items,
        features,
        moves,
        nearby,
        raw_status_lines: [status1, status2],
    }
}

fn dir_from(dx: i32, dy: i32) -> String {
    let mut s = String::new();
    if dy < 0 {
        s.push('N');
    } else if dy > 0 {
        s.push('S');
    }
    if dx < 0 {
        s.push('W');
    } else if dx > 0 {
        s.push('E');
    }
    if s.is_empty() {
        "here".to_string()
    } else {
        s
    }
}

fn manhattan(dx: i32, dy: i32) -> i32 {
    dx.abs() + dy.abs()
}

fn classify(
    ch: char,
    x: i32,
    y: i32,
    hx: i32,
    hy: i32,
    fg: u8,
    in_nearby: bool,
    monsters: &mut Vec<Entity>,
    items: &mut Vec<Entity>,
    features: &mut Vec<Feature>,
) {
    let dx = x - hx;
    let dy = y - hy;
    let dir = dir_from(dx, dy);
    let man = manhattan(dx, dy);

    if ch.is_ascii_alphabetic() {
        // Letters are monsters (NetHack uses a-z A-Z for creatures).
        monsters.push(Entity {
            glyph: ch,
            x,
            y,
            dir_from_hero: dir,
            manhattan: man,
            fg,
            color: color_name(fg).to_string(),
            color_role: monster_color_role(fg).to_string(),
            attitude: creature_attitude(fg).map(str::to_string),
        });
        return;
    }
    match ch {
        '&' | ';' | ':' | '\'' | '~' => {
            // Possible non-letter monster glyphs. '\'' is also an open door;
            // we surface it as a monster (agent can verify with /what-is).
            monsters.push(Entity {
                glyph: ch,
                x,
                y,
                dir_from_hero: dir,
                manhattan: man,
                fg,
                color: color_name(fg).to_string(),
                color_role: monster_color_role(fg).to_string(),
                attitude: creature_attitude(fg).map(str::to_string),
            });
        }
        '!' | '?' | '/' | '=' | '%' | '"' | '*' | '$' | '(' | '[' | ')' | '0' => {
            items.push(Entity {
                glyph: ch,
                x,
                y,
                dir_from_hero: dir,
                manhattan: man,
                fg,
                color: color_name(fg).to_string(),
                color_role: color_role(fg).to_string(),
                attitude: None,
            });
        }
        '+' | '#' | '<' | '>' | '^' | '_' | '{' | '}' | '\\' | '.' | '|' | '-' => {
            // Dense terrain: only emit if within the nearby window, otherwise
            // we'd serialize the entire level's walls/floors.
            if !in_nearby {
                return;
            }
            let kind = terrain_kind(ch, fg).unwrap_or("feature");
            features.push(Feature {
                kind: kind.to_string(),
                glyph: ch,
                x,
                y,
                dir_from_hero: dir,
                fg,
                color: color_name(fg).to_string(),
                color_role: color_role(fg).to_string(),
            });
        }
        _ => {}
    }
}

/// NetHack tty colors used for open doors (which reuse the wall glyph).
/// CLR_BROWN = 3 and CLR_YELLOW = 11 in NetHack's 16-color palette.
fn is_open_door_color(fg: u8) -> bool {
    is_yellow_color(fg)
}

fn is_red_color(fg: u8) -> bool {
    fg == 1 || fg == 9
}

fn is_yellow_color(fg: u8) -> bool {
    fg == 3 || fg == 11
}

fn is_remembered_color(fg: u8) -> bool {
    fg == 4 || fg == 12
}

fn is_white_or_default_color(fg: u8) -> bool {
    fg == 0 || fg == 7 || fg == 15
}

fn color_name(fg: u8) -> &'static str {
    match fg {
        0 => "default",
        1 => "red",
        2 => "green",
        3 => "yellow",
        4 => "blue_gray",
        5 => "magenta",
        6 => "cyan",
        7 => "white",
        8 => "bright_black",
        9 => "bright_red",
        10 => "bright_green",
        11 => "bright_yellow",
        12 => "bright_blue_gray",
        13 => "bright_magenta",
        14 => "bright_cyan",
        15 => "bright_white",
        _ => "xterm_256",
    }
}

fn color_role(fg: u8) -> &'static str {
    if is_red_color(fg) {
        "hostile"
    } else if is_yellow_color(fg) {
        "interactable"
    } else if is_remembered_color(fg) {
        "remembered"
    } else if is_white_or_default_color(fg) {
        "terrain_or_friendly"
    } else {
        "other"
    }
}

fn monster_color_role(fg: u8) -> &'static str {
    if is_red_color(fg) {
        "hostile"
    } else if is_white_or_default_color(fg) {
        "terrain_or_friendly"
    } else {
        "creature"
    }
}

fn cell_color_role(ch: char, fg: u8) -> &'static str {
    if ch.is_ascii_alphabetic() || matches!(ch, '&' | ';' | ':' | '~') {
        monster_color_role(fg)
    } else {
        color_role(fg)
    }
}

fn creature_attitude(fg: u8) -> Option<&'static str> {
    if is_red_color(fg) {
        Some("hostile")
    } else if is_white_or_default_color(fg) {
        Some("friendly_or_player_side")
    } else {
        None
    }
}

fn terrain_kind(ch: char, fg: u8) -> Option<&'static str> {
    Some(match ch {
        '+' => "closed_door",
        '\'' => "open_door",
        '#' if is_remembered_color(fg) => "remembered_corridor",
        '#' => "corridor",
        '<' => "stairs_up",
        '>' => "stairs_down",
        '^' => "trap",
        '_' => "altar",
        '{' => "fountain",
        '}' => "water",
        '\\' => "boulder",
        '.' if is_remembered_color(fg) => "remembered_floor",
        '.' => "floor",
        '|' | '-' if is_open_door_color(fg) => "open_door",
        '|' | '-' => "wall",
        _ => return None,
    })
}

fn cell_kind(ch: char, fg: u8) -> &'static str {
    if ch == ' ' {
        "empty"
    } else if ch == '@' {
        "hero"
    } else if ch.is_ascii_alphabetic() || matches!(ch, '&' | ';' | ':' | '~') {
        if is_red_color(fg) {
            "hostile_monster"
        } else if is_white_or_default_color(fg) {
            "friendly_monster"
        } else {
            "monster"
        }
    } else if matches!(
        ch,
        '!' | '?' | '/' | '=' | '%' | '"' | '*' | '$' | '(' | '[' | ')' | '0'
    ) {
        "item"
    } else {
        terrain_kind(ch, fg).unwrap_or("unknown")
    }
}

fn is_text_overlay_row(row: &str) -> bool {
    let trimmed = row.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.contains("--More--") || trimmed == "(end)" {
        return true;
    }

    let alpha = trimmed.chars().filter(|c| c.is_ascii_alphabetic()).count();
    let structural = trimmed
        .chars()
        .filter(|c| matches!(c, '-' | '|' | '.' | '#' | '<' | '>' | '@' | '+'))
        .count();

    // NetHack can wrap long messages below row 0, temporarily overlaying the
    // map. Such rows look like prose/menu text, not terrain. Without this
    // guard the parser treats every letter in the prose as a monster glyph.
    alpha >= 8 && structural < 3
}

fn text_overlay_prefix_end(row: &str) -> Option<usize> {
    let first = row.find(|c| c != ' ')?;
    let trimmed = row.trim_start();
    if trimmed.starts_with("--More--") || trimmed.starts_with("(end)") {
        return Some(row.len());
    }
    if first > 2 {
        return None;
    }

    let first_char = row[first..].chars().next()?;
    if !first_char.is_ascii_alphabetic() {
        return None;
    }

    let alpha = row[first..]
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .count();
    if alpha < 8 {
        return None;
    }

    let map_start = row[first..]
        .char_indices()
        .find(|(_, c)| matches!(c, '-' | '|' | '#' | '<' | '>' | '@' | '+'))
        .map(|(idx, _)| first + idx)
        .unwrap_or_else(|| row.len());
    Some(map_start)
}

/// A tile is "walkable" for the purpose of counting straight-line steps from
/// the hero: floor, corridor, stairs, open door, altar, fountain, water
/// (swimmable/waded), trap, and any item glyph. Walls, closed doors, boulders
/// and monsters block.
fn is_walkable(ch: char, fg: u8) -> bool {
    match ch {
        '.' | '#' | '<' | '>' | '_' | '{' | '}' | '^' | '\'' => true,
        '|' | '-' => is_open_door_color(fg),
        '!' | '?' | '/' | '=' | '%' | '"' | '*' | '$' | '(' | '[' | ')' | '0' => true,
        _ => false,
    }
}

/// For each of the 8 compass directions, count how many contiguous walkable
/// tiles extend from the hero before an obstacle / map edge.
fn compute_moves(
    screen: &crate::terminal::Screen,
    hx: i32,
    hy: i32,
    map_top: usize,
    map_bottom: usize,
) -> Vec<DirectionMoves> {
    let dirs: [(&str, i32, i32); 8] = [
        ("N", 0, -1),
        ("NE", 1, -1),
        ("E", 1, 0),
        ("SE", 1, 1),
        ("S", 0, 1),
        ("SW", -1, 1),
        ("W", -1, 0),
        ("NW", -1, -1),
    ];
    let mut out = Vec::with_capacity(8);
    if hx < 0 || hy < 0 {
        return out;
    }
    for (name, dx, dy) in dirs {
        let mut steps = 0u32;
        let mut x = hx + dx;
        let mut y = hy + dy;
        loop {
            if y < map_top as i32 || y >= map_bottom as i32 || x < 0 || x >= screen.cols as i32 {
                break;
            }
            let cell = match screen.cell(x as usize, y as usize) {
                Some(c) => c,
                None => break,
            };
            if !is_walkable(cell.ch, cell.fg) {
                break;
            }
            steps += 1;
            x += dx;
            y += dy;
        }
        out.push(DirectionMoves {
            dir: name.to_string(),
            steps,
        });
    }
    out
}

fn build_nearby(
    screen: &crate::terminal::Screen,
    hx: i32,
    hy: i32,
    map_top: usize,
    map_bottom: usize,
) -> NearbyView {
    if hx < 0 || hy < 0 {
        return NearbyView::empty();
    }
    let radius = NEARBY_RADIUS;
    let hxu = hx as usize;
    let hyu = hy as usize;
    let r = radius;

    let col0 = hxu.saturating_sub(r);
    let row0 = hyu.saturating_sub(r).max(map_top);
    let col1 = (hxu + r + 1).min(screen.cols);
    let row1 = (hyu + r + 1).min(map_bottom);

    let cols = col1.saturating_sub(col0);
    let rows = row1.saturating_sub(row0);
    if cols == 0 || rows == 0 {
        return NearbyView::empty();
    }

    let mut rows_text = Vec::with_capacity(rows);
    let mut cells = Vec::with_capacity(rows * cols);
    for rr in row0..row1 {
        let row_text = screen.row_string(rr);
        let overlay_prefix_end = text_overlay_prefix_end(&row_text);
        let mut s = String::with_capacity(cols);
        for cc in col0..col1 {
            let mut cell = screen.grid[rr * screen.cols + cc];
            if overlay_prefix_end.is_some_and(|end| cc < end) {
                cell.ch = ' ';
                cell.fg = 0;
            }
            s.push(cell.ch);
            cells.push(NearbyCell {
                x: cc as i32,
                y: rr as i32,
                glyph: cell.ch,
                kind: cell_kind(cell.ch, cell.fg).to_string(),
                walkable: is_walkable(cell.ch, cell.fg),
                fg: cell.fg,
                color: color_name(cell.fg).to_string(),
                color_role: cell_color_role(cell.ch, cell.fg).to_string(),
            });
        }
        rows_text.push(s);
    }

    NearbyView {
        radius,
        cols,
        rows,
        hero_col: hxu - col0,
        hero_row: hyu - row0,
        rows_text,
        cells,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal::{Cell, Screen};

    fn put(screen: &mut Screen, x: usize, y: usize, ch: char, fg: u8) {
        *screen.cell_mut(x, y).unwrap() = Cell {
            ch,
            fg,
            bg: 0,
            bold: false,
        };
    }

    #[test]
    fn classifies_color_semantics() {
        let mut screen = Screen::new(20, 10);
        put(&mut screen, 10, 5, '@', 15);
        put(&mut screen, 8, 5, 'd', 1);
        put(&mut screen, 9, 5, 'd', 15);
        put(&mut screen, 11, 5, '(', 3);
        put(&mut screen, 12, 5, '.', 4);
        put(&mut screen, 13, 5, ':', 11);

        let state = parse(&screen);

        let hostile = state.visible_monsters.iter().find(|m| m.x == 8).unwrap();
        assert_eq!(hostile.color_role, "hostile");
        assert_eq!(hostile.attitude.as_deref(), Some("hostile"));

        let pet = state.visible_monsters.iter().find(|m| m.x == 9).unwrap();
        assert_eq!(pet.color_role, "terrain_or_friendly");
        assert_eq!(pet.attitude.as_deref(), Some("friendly_or_player_side"));

        let item = state.visible_items.iter().find(|i| i.x == 11).unwrap();
        assert_eq!(item.color_role, "interactable");

        let yellow_monster = state.visible_monsters.iter().find(|m| m.x == 13).unwrap();
        assert_eq!(yellow_monster.color_role, "creature");
        assert_eq!(yellow_monster.attitude, None);

        let remembered = state.features.iter().find(|f| f.x == 12).unwrap();
        assert_eq!(remembered.kind, "remembered_floor");
        assert_eq!(remembered.color_role, "remembered");
    }

    #[test]
    fn skips_wrapped_message_text_rows() {
        let mut screen = Screen::new(80, 10);
        put(&mut screen, 10, 4, '@', 15);
        let msg = "Velkommen Agent, welcome to NetHack!  You are a lawful dwarven";
        for (x, ch) in msg.chars().enumerate() {
            put(&mut screen, x, 1, ch, 0);
        }

        let state = parse(&screen);

        assert!(state.visible_monsters.is_empty());
    }

    #[test]
    fn skips_wrapped_message_prefix_without_hiding_map_suffix() {
        let mut screen = Screen::new(80, 10);
        put(&mut screen, 39, 4, '@', 15);
        let msg = "Velkommen Agent, welcome to NetHack! ------";
        for (x, ch) in msg.chars().enumerate() {
            put(&mut screen, x, 1, ch, 0);
        }

        let state = parse(&screen);

        assert!(state.visible_monsters.is_empty());
        assert!(state.features.iter().any(|f| f.y == 1 && f.kind == "wall"));
    }
}

fn parse_vitals(line1: &str, line2: &str) -> Vitals {
    let mut v = Vitals::default();

    // First status line: "Name the Title, alignment, gender, race" (classic)
    // e.g. "agent the Archeologist     St:11 Dx:11 Co:12 In:16 Wi:13 Ch:14  Neutral"
    // or NetHack 5.0 "Hello agent, human Archeologist, neutral, male"
    let combined = format!("{} {}", line1, line2);

    // Role: look for known role names.
    for role in [
        "Archeologist",
        "Barbarian",
        "Cave(wo)man",
        "Caveman",
        "Cavewoman",
        "Healer",
        "Knight",
        "Monk",
        "Priest",
        "Priestess",
        "Ranger",
        "Rogue",
        "Samurai",
        "Tourist",
        "Valkyrie",
        "Wizard",
    ] {
        if combined.contains(role) {
            v.role = role.to_string();
            break;
        }
    }
    for race in ["human", "elf", "dwarf", "gnome", "orc"] {
        if combined.contains(race) {
            v.race = race.to_string();
            break;
        }
    }
    for gender in ["male", "female"] {
        if combined.contains(gender) {
            v.gender = gender.to_string();
            break;
        }
    }
    for align in [
        "Lawful", "Neutral", "Chaotic", "lawful", "neutral", "chaotic",
    ] {
        if combined.contains(align) {
            v.alignment = align.to_string();
            break;
        }
    }

    // Token-scan for vitals on the second status line.
    v.hp = grab_pair_value(line2, "HP:")
        .or(grab_pair_value(line2, "Hp:"))
        .or_else(|| grab_int_after(line2, "HP"));
    v.hp_max = grab_paren_value(line2, "HP:");
    v.pw = grab_pair_value(line2, "Pw:").or(grab_pair_value(line2, "PW:"));
    v.pw_max = grab_paren_value(line2, "Pw:");
    v.ac = grab_int_after(line2, "AC:");
    v.gold = grab_int_after(line2, "$:").or(grab_int_after(line2, "Gold:"));
    v.level = grab_int_after(line2, "Dlvl:")
        .or(grab_int_after(line2, "Lvl:"))
        .and_then(|n| u32::try_from(n).ok());
    if let Some(xp) = grab_after_slash(line2, "Xp:") {
        let parts: Vec<&str> = xp.split('/').collect();
        if let Ok(n) = parts.get(0).unwrap_or(&"").parse() {
            v.xp_level = Some(n);
        }
        if let Ok(n) = parts.get(1).unwrap_or(&"").parse() {
            v.xp_points = Some(n);
        }
    }
    v.turn = grab_int_after(line2, "T:").and_then(|n| n.try_into().ok());

    // Conditions (NetHack 3.6+ statushilites append a condition list).
    for cond in [
        "Stun",
        "Conf",
        "Hallu",
        "Blind",
        "Sick",
        "Slim",
        "Petr",
        "Stoned",
        "Fly",
        "Lev",
        "Riding",
        "Burdened",
        "Stressed",
        "Strained",
        "Overtaxed",
        "Overloaded",
        "Encumbered",
        "Hungry",
        "Weak",
        "Fainting",
        "Satiated",
    ] {
        if combined.contains(cond) {
            v.conditions.push(cond.to_string());
        }
    }
    // Hunger & encumbrance as separate fields.
    for h in ["Satiated", "Hungry", "Weak", "Fainting"] {
        if combined.contains(h) {
            v.hunger = Some(h.to_string());
            break;
        }
    }
    for e in [
        "Burdened",
        "Stressed",
        "Strained",
        "Overtaxed",
        "Overloaded",
    ] {
        if combined.contains(e) {
            v.encumbrance = Some(e.to_string());
            break;
        }
    }

    v
}

/// Given "HP:13(13)" returns Some(13) — the number right after the prefix.
fn grab_int_after(line: &str, prefix: &str) -> Option<i32> {
    let line = line.to_lowercase();
    let lower_prefix = prefix.to_lowercase();
    let idx = line.find(&lower_prefix)?;
    let rest = &line[idx + lower_prefix.len()..];
    let num: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    num.parse().ok()
}

/// "HP:13(13)" -> Some(13) (the first number).
fn grab_pair_value(line: &str, prefix: &str) -> Option<i32> {
    grab_int_after(line, prefix)
}

/// "HP:13(13)" -> Some(13) (the parenthesised max).
fn grab_paren_value(line: &str, prefix: &str) -> Option<i32> {
    let line = line.to_lowercase();
    let lower_prefix = prefix.to_lowercase();
    let idx = line.find(&lower_prefix)?;
    let rest = &line[idx + lower_prefix.len()..];
    let p = rest.find('(')?;
    let after = &rest[p + 1..];
    let num: String = after
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    num.parse().ok()
}

/// "Xp:1/0" -> Some("1/0").
fn grab_after_slash(line: &str, prefix: &str) -> Option<String> {
    let line = line.to_lowercase();
    let lower_prefix = prefix.to_lowercase();
    let idx = line.find(&lower_prefix)?;
    let rest = &line[idx + lower_prefix.len()..];
    let s: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '/')
        .collect();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}
