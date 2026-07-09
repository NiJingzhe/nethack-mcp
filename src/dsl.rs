//! A small action DSL. Agents emit *action chunks* — sequences of actions
//! separated by `;` or newlines — instead of single keystrokes. Each action is
//! a readable verb with arguments, e.g.:
//!
//! ```text
//! move n; move n; wait 3; wield a; quaff b; fight e; descend; pickup
//! run ne; attack s; fire n; throw b e; zap z n; cast a n; pray; more
//! ```
//!
//! Anything not covered can be sent verbatim via `raw "\x1b"` etc.

use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    N,
    S,
    E,
    W,
    NE,
    NW,
    SE,
    SW,
}

impl Dir {
    /// NetHack vi-style direction key (without modifiers).
    pub fn key(self) -> char {
        match self {
            Dir::N => 'k',
            Dir::S => 'j',
            Dir::E => 'l',
            Dir::W => 'h',
            Dir::NE => 'u',
            Dir::NW => 'y',
            Dir::SE => 'n',
            Dir::SW => 'b',
        }
    }

    pub fn delta(self) -> (i32, i32) {
        match self {
            Dir::N => (0, -1),
            Dir::S => (0, 1),
            Dir::E => (1, 0),
            Dir::W => (-1, 0),
            Dir::NE => (1, -1),
            Dir::NW => (-1, -1),
            Dir::SE => (1, 1),
            Dir::SW => (-1, 1),
        }
    }
}

impl FromStr for Dir {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "n" | "north" => Ok(Dir::N),
            "s" | "south" => Ok(Dir::S),
            "e" | "east" => Ok(Dir::E),
            "w" | "west" => Ok(Dir::W),
            "ne" | "northeast" => Ok(Dir::NE),
            "nw" | "northwest" => Ok(Dir::NW),
            "se" | "southeast" => Ok(Dir::SE),
            "sw" | "southwest" => Ok(Dir::SW),
            _ => Err(format!("unknown direction `{}`", s)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LookTarget {
    Here,
    Dir(Dir, u32),
    Offset { dx: i32, dy: i32 },
    At { x: i32, y: i32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Move(Dir, u32),
    Run(Dir),
    Wait(u32),
    Fight(Dir),
    Fire(Dir),
    Throw { item: String, dir: Dir },
    Wield(Option<String>),
    Wear(String),
    TakeOff(Option<String>),
    Remove(String),
    PutOn(String),
    Drop(Vec<String>),
    DropGold(u32),
    Pickup,
    Quaff(String),
    Read(String),
    Zap { item: String, dir: Option<Dir> },
    Cast { spell: String, dir: Option<Dir> },
    Apply { item: String, dir: Option<Dir> },
    Eat(String),
    Open(Dir),
    Close(Dir),
    Force(Dir),
    Kick(Dir),
    Search(u32),
    Descend,
    Ascend,
    Pray,
    Offer,
    Chat(Option<Dir>),
    Pay,
    Name { what: String, name: String },
    Dip { item: String },
    Wipe,
    Turn(Option<Dir>),
    Inventory,
    Discoveries,
    Conduct,
    Attributes,
    Save,
    Quit,
    Confirm,
    Cancel,
    More,
    Look,
    FarLook(LookTarget),
    WhatIs(char),
    Raw(String),
}

impl Action {
    pub fn verb(&self) -> &'static str {
        match self {
            Action::Move(_, _) => "move",
            Action::Run(_) => "run",
            Action::Wait(_) => "wait",
            Action::Fight(_) => "fight",
            Action::Fire(_) => "fire",
            Action::Throw { .. } => "throw",
            Action::Wield(_) => "wield",
            Action::Wear(_) => "wear",
            Action::TakeOff(_) => "takeoff",
            Action::Remove(_) => "remove",
            Action::PutOn(_) => "puton",
            Action::Drop(_) => "drop",
            Action::DropGold(_) => "dropgold",
            Action::Pickup => "pickup",
            Action::Quaff(_) => "quaff",
            Action::Read(_) => "read",
            Action::Zap { .. } => "zap",
            Action::Cast { .. } => "cast",
            Action::Apply { .. } => "apply",
            Action::Eat(_) => "eat",
            Action::Open(_) => "open",
            Action::Close(_) => "close",
            Action::Force(_) => "force",
            Action::Kick(_) => "kick",
            Action::Search(_) => "search",
            Action::Descend => "descend",
            Action::Ascend => "ascend",
            Action::Pray => "pray",
            Action::Offer => "offer",
            Action::Chat(_) => "chat",
            Action::Pay => "pay",
            Action::Name { .. } => "name",
            Action::Dip { .. } => "dip",
            Action::Wipe => "wipe",
            Action::Turn(_) => "turn",
            Action::Inventory => "inventory",
            Action::Discoveries => "discoveries",
            Action::Conduct => "conduct",
            Action::Attributes => "attributes",
            Action::Save => "save",
            Action::Quit => "quit",
            Action::Confirm => "confirm",
            Action::Cancel => "cancel",
            Action::More => "more",
            Action::Look => "look",
            Action::FarLook(_) => "farlook",
            Action::WhatIs(_) => "whatis",
            Action::Raw(_) => "raw",
        }
    }
}

/// A parsed action chunk.
pub fn parse_chunk(input: &str, max: usize) -> Result<Vec<Action>, String> {
    let mut out = Vec::new();
    for stmt in split_statements(input)? {
        let stmt = stmt.trim();
        if stmt.is_empty() {
            continue;
        }
        let toks = tokenize(stmt)?;
        if toks.is_empty() {
            continue;
        }
        let action = parse_one(&toks)?;
        out.push(action);
        if out.len() > max {
            return Err(format!("too many actions in chunk (max {})", max));
        }
    }
    Ok(out)
}

fn split_statements(input: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quote = false;
    let mut escaped = false;

    for c in input.chars() {
        if in_quote {
            cur.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_quote = false;
            }
            continue;
        }

        match c {
            '"' => {
                in_quote = true;
                cur.push(c);
            }
            ';' | '\n' => {
                if !cur.trim().is_empty() {
                    out.push(std::mem::take(&mut cur));
                } else {
                    cur.clear();
                }
            }
            _ => cur.push(c),
        }
    }

    if in_quote {
        return Err("unterminated double-quoted string".into());
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    Ok(out)
}

/// Simple shell-like tokenizer that supports double-quoted strings and a few
/// C-style escapes inside `raw "..."`.
fn tokenize(input: &str) -> Result<Vec<String>, String> {
    let mut toks = Vec::new();
    let mut cur = String::new();
    let mut in_quote = false;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quote {
            if c == '"' {
                in_quote = false;
                toks.push(std::mem::take(&mut cur));
                continue;
            }
            if c == '\\' {
                if let Some(n) = chars.next() {
                    let esc = match n {
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        'e' => '\x1b',
                        '"' => '"',
                        '\\' => '\\',
                        other => other,
                    };
                    cur.push(esc);
                    continue;
                }
            }
            cur.push(c);
        } else if c == '"' {
            in_quote = true;
        } else if c.is_whitespace() {
            if !cur.is_empty() {
                toks.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(c);
        }
    }
    if in_quote {
        return Err("unterminated double-quoted string".into());
    }
    if !cur.is_empty() {
        toks.push(cur);
    }
    Ok(toks)
}

fn parse_one(toks: &[String]) -> Result<Action, String> {
    let verb = toks[0].to_ascii_lowercase();
    let args = &toks[1..];
    let arg = |i: usize| -> Result<&str, String> {
        args.get(i)
            .map(|s| s.as_str())
            .ok_or_else(|| format!("`{}` expects at least {} argument(s)", verb, i + 1))
    };
    let dir = |i: usize| -> Result<Dir, String> { Dir::from_str(arg(i)?) };

    Ok(match verb.as_str() {
        "move" | "go" | "step" => Action::Move(
            dir(0)?,
            args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1),
        ),
        "run" => Action::Run(dir(0)?),
        "wait" | "rest" => Action::Wait(args.get(0).and_then(|s| s.parse().ok()).unwrap_or(1)),
        "fight" | "attack" => Action::Fight(dir(0)?),
        "fire" => Action::Fire(dir(0)?),
        "throw" => Action::Throw {
            item: arg(0)?.to_string(),
            dir: dir(1)?,
        },
        "wield" => Action::Wield(args.get(0).map(|s| s.to_string())),
        "wear" => Action::Wear(arg(0)?.to_string()),
        "takeoff" => Action::TakeOff(args.get(0).map(|s| s.to_string())),
        "remove" => Action::Remove(arg(0)?.to_string()),
        "puton" => Action::PutOn(arg(0)?.to_string()),
        "drop" => Action::Drop(
            args.iter()
                .flat_map(|s| s.split(','))
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
        ),
        "dropgold" | "dropm" => {
            let n: u32 = arg(0)?
                .parse()
                .map_err(|e: std::num::ParseIntError| e.to_string())?;
            Action::DropGold(n)
        }
        "pickup" | "pick" => Action::Pickup,
        "quaff" => Action::Quaff(arg(0)?.to_string()),
        "read" => Action::Read(arg(0)?.to_string()),
        "zap" => Action::Zap {
            item: arg(0)?.to_string(),
            dir: if args.len() >= 2 { Some(dir(1)?) } else { None },
        },
        "cast" => Action::Cast {
            spell: arg(0)?.to_string(),
            dir: if args.len() >= 2 { Some(dir(1)?) } else { None },
        },
        "apply" | "use" => Action::Apply {
            item: arg(0)?.to_string(),
            dir: if args.len() >= 2 { Some(dir(1)?) } else { None },
        },
        "eat" => Action::Eat(arg(0)?.to_string()),
        "open" => Action::Open(dir(0)?),
        "close" => Action::Close(dir(0)?),
        "force" => Action::Force(dir(0)?),
        "kick" => Action::Kick(dir(0)?),
        "search" => Action::Search(args.get(0).and_then(|s| s.parse().ok()).unwrap_or(1)),
        "descend" | "down" => Action::Descend,
        "ascend" | "up" => Action::Ascend,
        "pray" => Action::Pray,
        "offer" => Action::Offer,
        "chat" => Action::Chat(if args.is_empty() { None } else { Some(dir(0)?) }),
        "pay" => Action::Pay,
        "name" => Action::Name {
            what: arg(0)?.to_string(),
            name: arg(1)?.to_string(),
        },
        "dip" => Action::Dip {
            item: arg(0)?.to_string(),
        },
        "wipe" => Action::Wipe,
        "turn" => Action::Turn(if args.is_empty() { None } else { Some(dir(0)?) }),
        "inventory" | "inv" => Action::Inventory,
        "discoveries" => Action::Discoveries,
        "conduct" => Action::Conduct,
        "attributes" => Action::Attributes,
        "save" => Action::Save,
        "quit" => Action::Quit,
        "confirm" | "yes" => Action::Confirm,
        "cancel" | "escape" => Action::Cancel,
        "more" => Action::More,
        "look" => {
            if args.is_empty() {
                Action::Look
            } else {
                Action::FarLook(parse_look_target(args)?)
            }
        }
        "farlook" | "inspect" | "examine" | "lookat" => Action::FarLook(parse_look_target(args)?),
        "whatis" => {
            let s = arg(0)?;
            let ch = s.chars().next().ok_or("whatis needs a glyph")?;
            Action::WhatIs(ch)
        }
        "raw" => Action::Raw(arg(0)?.to_string()),
        other => return Err(format!("unknown action `{}`", other)),
    })
}

fn parse_look_target(args: &[String]) -> Result<LookTarget, String> {
    if args.is_empty() {
        return Ok(LookTarget::Here);
    }

    let first = args[0].to_ascii_lowercase();
    if matches!(first.as_str(), "here" | "." | "self") {
        return Ok(LookTarget::Here);
    }
    if first == "at" {
        return Ok(LookTarget::At {
            x: parse_i32(args.get(1), "farlook at expects x")?,
            y: parse_i32(args.get(2), "farlook at expects y")?,
        });
    }
    if matches!(first.as_str(), "offset" | "rel" | "relative") {
        return Ok(LookTarget::Offset {
            dx: parse_i32(args.get(1), "farlook offset expects dx")?,
            dy: parse_i32(args.get(2), "farlook offset expects dy")?,
        });
    }
    if let Ok(d) = Dir::from_str(&first) {
        return Ok(LookTarget::Dir(
            d,
            args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1),
        ));
    }
    if args.len() >= 2 {
        if let (Ok(x), Ok(y)) = (args[0].parse(), args[1].parse()) {
            return Ok(LookTarget::At { x, y });
        }
    }
    Err("farlook expects `here`, `<dir> [steps]`, `offset <dx> <dy>`, or `at <x> <y>`".into())
}

fn parse_i32(value: Option<&String>, err: &str) -> Result<i32, String> {
    value
        .ok_or_else(|| err.to_string())?
        .parse()
        .map_err(|e: std::num::ParseIntError| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_string_can_contain_semicolon() {
        let actions = parse_chunk("raw \";.\"; wait", 10).unwrap();

        assert_eq!(actions.len(), 2);
        assert_eq!(actions[0], Action::Raw(";.".to_string()));
        assert_eq!(actions[1], Action::Wait(1));
    }

    #[test]
    fn parses_farlook_targets() {
        assert_eq!(
            parse_chunk("farlook nw 2", 10).unwrap()[0],
            Action::FarLook(LookTarget::Dir(Dir::NW, 2))
        );
        assert_eq!(
            parse_chunk("inspect at 47 7", 10).unwrap()[0],
            Action::FarLook(LookTarget::At { x: 47, y: 7 })
        );
        assert_eq!(
            parse_chunk("look offset -1 -1", 10).unwrap()[0],
            Action::FarLook(LookTarget::Offset { dx: -1, dy: -1 })
        );
    }
}
