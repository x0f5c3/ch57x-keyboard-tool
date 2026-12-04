/// Macro DSL parser — a concise AHK-inspired syntax for key bindings.
///
/// # Syntax overview
///
/// | Input          | Expands to          | Notes                        |
/// |----------------|---------------------|------------------------------|
/// | `ctrl+c`       | `ctrl-c`            | `+` is an alias for `-`      |
/// | `^c`           | `ctrl-c`            | AHK ctrl prefix              |
/// | `!f4`          | `alt-f4`            | AHK alt prefix               |
/// | `#d`           | `win-d`             | AHK win prefix               |
/// | `copy`         | `ctrl-c`            | named shortcut               |
/// | `paste`        | `ctrl-v`            |                              |
/// | `vol+`         | `volumeup`          | media alias                  |
/// | `vol-`         | `volumedown`        |                              |
/// | `ctrl+c, ctrl+v` | sequence          | comma-separated chords       |
/// | `ctrl-click`   | mouse + modifier    | use `-` for mouse combos     |
/// | `wheelup`      | mouse wheel up      |                              |
/// | `click(left+right)` | multi-button  | pass-through to core parser  |
use anyhow::{Context as _, Result};
use std::str::FromStr;

use ch57x_lib::keyboard::Macro;

// ── Named shortcuts ───────────────────────────────────────────────────────────

/// Well-known shortcut aliases → their canonical `-`-separated form.
const SHORTCUTS: &[(&str, &str)] = &[
    ("copy", "ctrl-c"),
    ("paste", "ctrl-v"),
    ("cut", "ctrl-x"),
    ("undo", "ctrl-z"),
    ("redo", "ctrl-y"),
    ("save", "ctrl-s"),
    ("select-all", "ctrl-a"),
    ("select_all", "ctrl-a"),
    ("selectall", "ctrl-a"),
    // Media aliases
    ("vol+", "volumeup"),
    ("vol-", "volumedown"),
    ("volup", "volumeup"),
    ("voldown", "volumedown"),
    ("playpause", "play"),
    ("nexttrack", "next"),
    ("prevtrack", "prev"),
];

// ── Core normalization ────────────────────────────────────────────────────────

/// Returns `true` if a chord string looks like a mouse event (pass through
/// without substituting `+` → `-`).
fn is_mouse_chord(s: &str) -> bool {
    s.contains("click") || s.contains("wheel") || s.contains("move(") || s.contains("drag(")
}

/// Normalize one comma-split chord into the `-`-separated format that the
/// existing `Accord::from_str` / `MouseEvent::from_str` expect.
fn normalize_chord(chord: &str) -> String {
    let chord = chord.trim();

    // Named shortcut lookup (entire chord must match).
    for &(alias, canonical) in SHORTCUTS {
        if chord.eq_ignore_ascii_case(alias) {
            return canonical.to_string();
        }
    }

    // AHK prefix characters: ^ → ctrl, ! → alt, # → win.
    let mut modifier_parts: Vec<&str> = Vec::new();
    let mut rest = chord;
    loop {
        if let Some(r) = rest.strip_prefix('^') {
            modifier_parts.push("ctrl");
            rest = r;
        } else if let Some(r) = rest.strip_prefix('!') {
            modifier_parts.push("alt");
            rest = r;
        } else if let Some(r) = rest.strip_prefix('#') {
            modifier_parts.push("win");
            rest = r;
        } else {
            break;
        }
    }

    // For keyboard chords, convert `+` to `-` (the separator Accord::from_str
    // understands). Leave mouse chord syntax (click, wheel, …) intact.
    let key_part: String = if is_mouse_chord(rest) {
        rest.to_string()
    } else {
        rest.replace('+', "-")
    };

    if modifier_parts.is_empty() {
        key_part
    } else {
        format!("{}-{}", modifier_parts.join("-"), key_part)
    }
}

// ── Public API ────────────────────────────────────────────────────────────────

/// Parse a macro DSL string into a `Macro`.
///
/// The input can be:
/// - A single chord (`ctrl+c`, `^c`, `copy`, `wheelup`, `click`, …)
/// - A sequence of chords separated by `,` (`ctrl+c, ctrl+v`)
///
/// Returns an error if the string cannot be parsed.
pub fn parse_dsl(input: &str) -> Result<Macro> {
    let normalized = input
        .split(',')
        .map(normalize_chord)
        .collect::<Vec<_>>()
        .join(",");

    Macro::from_str(&normalized).with_context(|| format!("invalid macro DSL: {:?}", input))
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn parses_ok(s: &str) {
        parse_dsl(s).unwrap_or_else(|e| panic!("expected {:?} to parse, got: {e}", s));
    }

    #[test]
    fn keyboard_plus_separator() {
        parses_ok("ctrl+c");
        parses_ok("shift+f4");
        parses_ok("ctrl+shift+z");
    }

    #[test]
    fn ahk_prefixes() {
        parses_ok("^c"); // ctrl+c
        parses_ok("!f4"); // alt+f4
        parses_ok("#d"); // win+d
        parses_ok("^!c"); // ctrl+alt+c
    }

    #[test]
    fn named_shortcuts() {
        parses_ok("copy");
        parses_ok("paste");
        parses_ok("undo");
        parses_ok("vol+");
        parses_ok("vol-");
    }

    #[test]
    fn sequences() {
        parses_ok("ctrl+c,ctrl+v");
        parses_ok("ctrl+c, ctrl+v");
    }

    #[test]
    fn media() {
        parses_ok("volumeup");
        parses_ok("play");
        parses_ok("mute");
    }

    #[test]
    fn mouse() {
        parses_ok("click");
        parses_ok("rclick");
        parses_ok("wheelup");
        parses_ok("wheeldown");
        parses_ok("ctrl-click");
    }
}
