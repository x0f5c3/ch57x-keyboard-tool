/// Structured API types for the Tauri GUI.
///
/// These are DTO (data-transfer object) types that the frontend sends over JSON
/// with no string-based macro parsing. Conversions to the domain types live here.
use anyhow::{anyhow, Context as _, Result};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::config::{Config, Knob, Layer, Orientation};
use crate::keyboard::{
    Accord, Code, Macro, MediaCode, Modifier, Modifiers, MouseAction, MouseButton, MouseButtons,
    MouseEvent, MouseModifier,
};

// ── Accord / chord ───────────────────────────────────────────────────────────

/// A single key chord: zero or more modifiers plus an optional key code.
///
/// Modifier names and key names are the same strings exposed by `AvailableKeys`
/// (case-insensitive, e.g. `"ctrl"`, `"a"`, `"f1"`, `"<110>"`).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct AccordData {
    /// Modifier names, e.g. `["ctrl", "shift"]`.
    pub modifiers: Vec<String>,
    /// Key name, e.g. `"a"`, `"f1"`, `"<110>"`. `None` for modifier-only chords.
    pub key: Option<String>,
}

// ── Mouse ─────────────────────────────────────────────────────────────────────

/// A mouse action (the "what").
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MouseActionData {
    Click {
        buttons: Vec<String>,
    },
    Wheel {
        amount: i8,
    },
    Move {
        dx: i8,
        dy: i8,
    },
    Drag {
        buttons: Vec<String>,
        dx: i8,
        dy: i8,
    },
}

/// A mouse event: an action combined with an optional keyboard modifier.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct MouseEventData {
    /// Optional keyboard modifier held while the action fires (e.g. `"ctrl"`).
    pub modifier: Option<String>,
    pub action: MouseActionData,
}

// ── Macro ─────────────────────────────────────────────────────────────────────

/// A structured key macro — the GUI representation that avoids string parsing.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MacroData {
    /// A sequence of keyboard chords.
    Keyboard { chords: Vec<AccordData> },
    /// A media key (e.g. play/pause, volume).
    Media { code: String },
    /// A mouse action.
    Mouse { event: MouseEventData },
}

// ── Config structure ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct KnobData {
    pub ccw: Option<MacroData>,
    pub press: Option<MacroData>,
    pub cw: Option<MacroData>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct LayerData {
    /// `buttons[row][col]` — dimensions depend on orientation (see `ConfigData`).
    pub buttons: Vec<Vec<Option<MacroData>>>,
    pub knobs: Vec<KnobData>,
}

/// Full keyboard configuration sent from the GUI.
///
/// When `orientation` is `clockwise` or `counterclockwise` the frontend is
/// responsible for swapping rows/columns in `buttons` to match what
/// `Config::render` expects (same rule as the TOML config).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct ConfigData {
    pub orientation: Orientation,
    pub rows: u8,
    pub columns: u8,
    pub knobs: u8,
    pub layers: Vec<LayerData>,
}

/// Summary returned after a successful validation.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct ValidationSummary {
    pub layers: u32,
    pub buttons: u8,
    pub knobs: u8,
}

// ── Conversions: DTO → domain ─────────────────────────────────────────────────

impl TryFrom<AccordData> for Accord {
    type Error = anyhow::Error;

    fn try_from(d: AccordData) -> Result<Self> {
        let mut modifiers = Modifiers::empty();
        for m_str in &d.modifiers {
            let m =
                Modifier::from_str(m_str).map_err(|_| anyhow!("invalid modifier: {:?}", m_str))?;
            modifiers |= m;
        }
        let code = d
            .key
            .map(|k| Code::from_str(&k))
            .transpose()
            .map_err(|e| anyhow!("invalid key code: {}", e))?;
        Ok(Accord::new(modifiers, code))
    }
}

fn parse_mouse_buttons(buttons: &[String]) -> Result<MouseButtons> {
    let mut btns = MouseButtons::empty();
    for b in buttons {
        let btn = MouseButton::from_str(b).map_err(|_| anyhow!("invalid mouse button: {:?}", b))?;
        btns |= btn;
    }
    Ok(btns)
}

impl TryFrom<MouseEventData> for MouseEvent {
    type Error = anyhow::Error;

    fn try_from(d: MouseEventData) -> Result<Self> {
        let modifier = d
            .modifier
            .as_deref()
            .map(MouseModifier::from_str)
            .transpose()
            .map_err(|_| anyhow!("invalid mouse modifier"))?;

        let action = match d.action {
            MouseActionData::Click { buttons } => {
                MouseAction::Click(parse_mouse_buttons(&buttons)?)
            }
            MouseActionData::Wheel { amount } => MouseAction::Wheel(amount),
            MouseActionData::Move { dx, dy } => MouseAction::Move(dx, dy),
            MouseActionData::Drag { buttons, dx, dy } => {
                MouseAction::Drag(parse_mouse_buttons(&buttons)?, dx, dy)
            }
        };

        Ok(MouseEvent(action, modifier))
    }
}

impl TryFrom<MacroData> for Macro {
    type Error = anyhow::Error;

    fn try_from(d: MacroData) -> Result<Self> {
        match d {
            MacroData::Keyboard { chords } => {
                let accords: Result<Vec<Accord>> =
                    chords.into_iter().map(Accord::try_from).collect();
                Ok(Macro::Keyboard(accords?))
            }
            MacroData::Media { code } => {
                let media = MediaCode::from_str(&code)
                    .map_err(|_| anyhow!("invalid media code: {:?}", code))?;
                Ok(Macro::Media(media))
            }
            MacroData::Mouse { event } => Ok(Macro::Mouse(event.try_into()?)),
        }
    }
}

impl TryFrom<ConfigData> for Config {
    type Error = anyhow::Error;

    fn try_from(d: ConfigData) -> Result<Self> {
        let layers =
            d.layers
                .into_iter()
                .enumerate()
                .map(|(li, layer)| {
                    let buttons = layer
                        .buttons
                        .into_iter()
                        .enumerate()
                        .map(|(ri, row)| {
                            row.into_iter()
                                .enumerate()
                                .map(|(ci, cell)| {
                                    cell.map(Macro::try_from)
                                        .transpose()
                                        .with_context(|| format!("layer[{li}].buttons[{ri}][{ci}]"))
                                })
                                .collect::<Result<Vec<_>>>()
                        })
                        .collect::<Result<Vec<_>>>()?;

                    let knobs =
                        layer
                            .knobs
                            .into_iter()
                            .enumerate()
                            .map(|(ki, k)| {
                                Ok(Knob {
                                    ccw: k
                                        .ccw
                                        .map(Macro::try_from)
                                        .transpose()
                                        .with_context(|| format!("layer[{li}].knobs[{ki}].ccw"))?,
                                    press: k.press.map(Macro::try_from).transpose().with_context(
                                        || format!("layer[{li}].knobs[{ki}].press"),
                                    )?,
                                    cw: k
                                        .cw
                                        .map(Macro::try_from)
                                        .transpose()
                                        .with_context(|| format!("layer[{li}].knobs[{ki}].cw"))?,
                                })
                            })
                            .collect::<Result<Vec<_>>>()?;

                    Ok(Layer { buttons, knobs })
                })
                .collect::<Result<Vec<_>>>()?;

        Ok(Config {
            orientation: d.orientation,
            rows: d.rows,
            columns: d.columns,
            knobs: d.knobs,
            layers,
        })
    }
}
