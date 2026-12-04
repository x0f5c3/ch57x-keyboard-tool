pub(crate) mod k884x;
pub(crate) mod k8890;

use std::{fmt::Display, str::FromStr};

use anyhow::Result;
use enumset::{EnumSet, EnumSetType};
use log::debug;
use serde::de::Visitor;
use serde::{Deserialize, Deserializer};
use serde_with::DeserializeFromStr;
use strum_macros::{Display, EnumIter, EnumMessage, EnumString};

use itertools::Itertools as _;

pub struct KeyboardDefinition {
    pub name: &'static str,
    pub product_ids: &'static [u16],
    /// Default physical layout for this keyboard family.
    pub default_rows: u8,
    pub default_columns: u8,
    pub default_knobs: u8,
    pub constructor: fn(buttons: u8, knobs: u8) -> Result<Box<dyn Keyboard + Send>>,
    pub preferred_endpoint: fn() -> u8,
}

pub const KEYBOARDS: &[KeyboardDefinition] = &[
    KeyboardDefinition {
        name: "k884x",
        product_ids: k884x::Keyboard884x::PRODUCT_IDS,
        // Most common: 3×4 grid with 2 rotary encoders.
        default_rows: 3,
        default_columns: 4,
        default_knobs: 2,
        constructor: |b, k| Ok(Box::new(k884x::Keyboard884x::new(b, k)?)),
        preferred_endpoint: k884x::Keyboard884x::preferred_endpoint,
    },
    KeyboardDefinition {
        name: "k8890",
        product_ids: k8890::Keyboard8890::PRODUCT_IDS,
        // Legacy Bluetooth model: 3×4 grid with 2 rotary encoders.
        default_rows: 3,
        default_columns: 4,
        default_knobs: 2,
        constructor: |_b, _k| Ok(Box::new(k8890::Keyboard8890::new())),
        preferred_endpoint: k8890::Keyboard8890::preferred_endpoint,
    },
];

pub fn find_keyboard_definition(product_id: u16) -> Option<&'static KeyboardDefinition> {
    KEYBOARDS
        .iter()
        .find(|def| def.product_ids.contains(&product_id))
}

pub trait Keyboard: Send {
    fn product_ids() -> &'static [u16]
    where
        Self: Sized;
    fn bind_key(&self, layer: u8, key: Key, expansion: &Macro, output: &mut Vec<u8>) -> Result<()>;
    fn set_led(&mut self, args: &[String], output: &mut Vec<u8>) -> Result<()>;

    fn preferred_endpoint() -> u8
    where
        Self: Sized;
}

/// Helper function to send a message by appending it to the output buffer
fn send_message(output: &mut Vec<u8>, msg: &[u8]) {
    let mut buf = [0; 64];
    buf[..msg.len()].copy_from_slice(msg);
    debug!("send: {:02x?}", buf);
    output.extend_from_slice(&buf);
}

#[allow(unused)]
#[derive(Debug, Clone, Copy, Display)]
#[repr(u8)]
pub enum KnobAction {
    #[strum(serialize = "ccw")]
    RotateCCW,
    #[strum(serialize = "press")]
    Press,
    #[strum(serialize = "cw")]
    RotateCW,
}

#[derive(Debug, Clone, Copy)]
pub enum Key {
    Button(u8),
    #[allow(unused)]
    Knob(u8, KnobAction),
}

impl Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Button(n) => write!(f, "button {}", n),
            Self::Knob(n, action) => write!(f, "knob {} {}", n, action),
        }
    }
}

#[derive(Debug, EnumSetType, EnumString, EnumIter, EnumMessage, Display)]
#[strum(ascii_case_insensitive)]
pub enum Modifier {
    #[strum(serialize = "ctrl")]
    Ctrl,
    #[strum(serialize = "shift")]
    Shift,
    #[strum(serialize = "alt", serialize = "opt")]
    Alt,
    #[strum(serialize = "win", serialize = "cmd")]
    Win,
    #[strum(serialize = "rctrl")]
    RightCtrl,
    #[strum(serialize = "rshift")]
    RightShift,
    #[strum(serialize = "ralt", serialize = "ropt")]
    RightAlt,
    #[strum(serialize = "rwin", serialize = "rcmd")]
    RightWin,
}

pub type Modifiers = EnumSet<Modifier>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, EnumIter, EnumMessage, Display)]
#[repr(u16)]
#[strum(serialize_all = "lowercase")]
#[strum(ascii_case_insensitive)]
pub enum MediaCode {
    Next = 0xb5,
    #[strum(serialize = "previous", serialize = "prev")]
    Previous = 0xb6,
    Stop = 0xb7,
    Play = 0xcd,
    Mute = 0xe2,
    VolumeUp = 0xe9,
    VolumeDown = 0xea,
    Favorites = 0x182,
    Calculator = 0x192,
    ScreenLock = 0x19e,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, DeserializeFromStr)]
pub enum Code {
    WellKnown(WellKnownCode),
    Custom(u8),
}

impl Display for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Code::WellKnown(code) => write!(f, "{}", code),
            Code::Custom(code) => write!(f, "<{}>", code),
        }
    }
}

impl From<WellKnownCode> for Code {
    fn from(code: WellKnownCode) -> Self {
        Self::WellKnown(code)
    }
}

impl FromStr for Code {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        if let Some(s) = s.strip_prefix('<').and_then(|s| s.strip_suffix('>')) {
            let code = s
                .parse()
                .map_err(|_| anyhow::anyhow!("invalid custom code: <{}>", s))?;
            Ok(Self::Custom(code))
        } else {
            let code = WellKnownCode::from_str(s)
                .map_err(|_| anyhow::anyhow!("unknown key code: {}", s))?;
            Ok(Self::WellKnown(code))
        }
    }
}

impl Code {
    pub fn value(self) -> u8 {
        match self {
            Self::WellKnown(code) => code as u8,
            Self::Custom(code) => code,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, EnumIter, Display)]
#[repr(u8)]
#[strum(ascii_case_insensitive)]
#[strum(serialize_all = "lowercase")]
pub enum WellKnownCode {
    A = 0x04,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    #[strum(serialize = "1")]
    N1,
    #[strum(serialize = "2")]
    N2,
    #[strum(serialize = "3")]
    N3,
    #[strum(serialize = "4")]
    N4,
    #[strum(serialize = "5")]
    N5,
    #[strum(serialize = "6")]
    N6,
    #[strum(serialize = "7")]
    N7,
    #[strum(serialize = "8")]
    N8,
    #[strum(serialize = "9")]
    N9,
    #[strum(serialize = "0")]
    N0,
    Enter,
    Escape,
    Backspace,
    Tab,
    Space,
    Minus,
    Equal,
    LeftBracket,
    RightBracket,
    Backslash,
    NonUSHash,
    Semicolon,
    Quote,
    Grave,
    Comma,
    Dot,
    Slash,
    CapsLock,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    PrintScreen,
    #[strum(serialize = "scrolllock", serialize = "macbrightnessdown")]
    ScrollLock,
    #[strum(serialize = "pause", serialize = "macbrightnessup")]
    Pause,
    Insert,
    Home,
    PageUp,
    Delete,
    End,
    PageDown,
    Right,
    Left,
    Down,
    Up,
    NumLock,
    NumPadSlash,
    NumPadAsterisk,
    NumPadMinus,
    NumPadPlus,
    NumPadEnter,
    NumPad1,
    NumPad2,
    NumPad3,
    NumPad4,
    NumPad5,
    NumPad6,
    NumPad7,
    NumPad8,
    NumPad9,
    NumPad0,
    NumPadDot,
    NonUSBackslash,
    Application,
    Power,
    NumPadEqual,
    F13,
    F14,
    F15,
    F16,
    F17,
    F18,
    F19,
    F20,
    F21,
    F22,
    F23,
    F24,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Accord {
    pub modifiers: Modifiers,
    pub code: Option<Code>,
}

impl<'de> Deserialize<'de> for Accord {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AccordVisitor;

        impl<'de> Visitor<'de> for AccordVisitor {
            type Value = Accord;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a string or a map for Accord")
            }

            fn visit_str<E>(self, v: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Accord::from_str(v).map_err(E::custom)
            }

            fn visit_map<M>(self, mut map: M) -> std::result::Result<Self::Value, M::Error>
            where
                M: serde::de::MapAccess<'de>,
            {
                let mut modifiers = None;
                let mut code = None;

                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "modifiers" => {
                            if modifiers.is_some() {
                                return Err(serde::de::Error::duplicate_field("modifiers"));
                            }
                            modifiers = Some(map.next_value::<Modifiers>()?);
                        }
                        "code" | "key" => {
                            if code.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code = Some(map.next_value::<Code>()?);
                        }
                        _ => {
                            let _: serde::de::IgnoredAny = map.next_value()?;
                        }
                    }
                }

                Ok(Accord {
                    modifiers: modifiers.unwrap_or_default(),
                    code,
                })
            }
        }

        deserializer.deserialize_any(AccordVisitor)
    }
}

impl Accord {
    pub fn new<M>(modifiers: M, code: Option<Code>) -> Self
    where
        M: Into<Modifiers>,
    {
        Self {
            modifiers: modifiers.into(),
            code,
        }
    }
}

impl From<(Modifiers, Option<Code>)> for Accord {
    fn from((modifiers, code): (Modifiers, Option<Code>)) -> Self {
        Self { modifiers, code }
    }
}

impl FromStr for Accord {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let mut modifiers = Modifiers::empty();
        let mut code = None;

        let mut parts = s.split('-').peekable();
        while let Some(part) = parts.next() {
            if parts.peek().is_none() {
                // Last part can be a code or a modifier
                if let Ok(c) = Code::from_str(part) {
                    code = Some(c);
                } else if let Ok(m) = Modifier::from_str(part) {
                    modifiers |= m;
                } else {
                    return Err(anyhow::anyhow!("invalid key or modifier: {}", part));
                }
            } else {
                let m = Modifier::from_str(part)
                    .map_err(|_| anyhow::anyhow!("invalid modifier: {}", part))?;
                modifiers |= m;
            }
        }

        if modifiers.is_empty() && code.is_none() {
            return Err(anyhow::anyhow!("empty key binding"));
        }

        Ok(Self::new(modifiers, code))
    }
}

impl Display for Accord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.modifiers.iter().format("-"))?;
        if let Some(code) = self.code {
            if !self.modifiers.is_empty() {
                write!(f, "-")?;
            }
            write!(f, "{}", code)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, EnumIter, Display)]
#[strum(ascii_case_insensitive)]
#[strum(serialize_all = "lowercase")]
#[repr(u8)]
pub enum MouseModifier {
    Ctrl = 0x01,
    Shift = 0x02,
    Alt = 0x04,
}

#[derive(Debug, EnumSetType, EnumIter, EnumString, Display)]
#[strum(serialize_all = "lowercase")]
#[strum(ascii_case_insensitive)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

pub type MouseButtons = EnumSet<MouseButton>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseAction {
    Move(i8, i8),
    Drag(MouseButtons, i8, i8),
    Click(MouseButtons),
    Wheel(i8),
}

impl Display for MouseAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MouseAction::Move(dx, dy) => {
                write!(f, "move({},{})", dx, dy)?;
            }
            MouseAction::Drag(buttons, dx, dy) => {
                write!(f, "drag({},{},{})", buttons.iter().format("+"), dx, dy)?;
            }
            MouseAction::Click(buttons) => {
                write!(f, "{}", buttons.iter().format("+"))?;
            }
            MouseAction::Wheel(value) => {
                write!(f, "wheel({})", value)?;
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MouseEvent(pub MouseAction, pub Option<MouseModifier>);

impl Display for MouseEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self(action, modifier) = self;
        if let Some(modifier) = modifier {
            write!(f, "{}-", modifier)?;
        }
        write!(f, "{}", action)?;
        Ok(())
    }
}

impl FromStr for MouseEvent {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let (modifier, action_str) = if let Some(dash_idx) = s.find('-') {
            let (mod_str, rest) = s.split_at(dash_idx);
            if let Ok(m) = MouseModifier::from_str(mod_str) {
                (Some(m), &rest[1..])
            } else {
                (None, s)
            }
        } else {
            (None, s)
        };

        let action = if action_str.starts_with("move(") && action_str.ends_with(')') {
            let coords = &action_str[5..action_str.len() - 1];
            let (x, y) = coords
                .split_once(',')
                .ok_or_else(|| anyhow::anyhow!("invalid move coordinates"))?;
            MouseAction::Move(x.trim().parse()?, y.trim().parse()?)
        } else if action_str.starts_with("drag(") && action_str.ends_with(')') {
            let args = &action_str[5..action_str.len() - 1];
            let parts: Vec<&str> = args.split(',').collect();
            if parts.len() != 3 {
                return Err(anyhow::anyhow!("invalid drag arguments"));
            }
            let buttons = parse_mouse_buttons(parts[0].trim())?;
            MouseAction::Drag(buttons, parts[1].trim().parse()?, parts[2].trim().parse()?)
        } else if action_str.starts_with("click(") && action_str.ends_with(')') {
            let buttons_str = &action_str[6..action_str.len() - 1];
            MouseAction::Click(parse_mouse_buttons(buttons_str)?)
        } else if action_str == "click" || action_str == "lclick" {
            MouseAction::Click(MouseButton::Left.into())
        } else if action_str == "rclick" {
            MouseAction::Click(MouseButton::Right.into())
        } else if action_str == "mclick" {
            MouseAction::Click(MouseButton::Middle.into())
        } else if action_str.starts_with("wheel(") && action_str.ends_with(')') {
            let val = &action_str[6..action_str.len() - 1];
            MouseAction::Wheel(val.trim().parse()?)
        } else if action_str == "wheelup" {
            MouseAction::Wheel(1)
        } else if action_str == "wheeldown" {
            MouseAction::Wheel(-1)
        } else {
            // Try parsing as buttons for simple click
            if let Ok(buttons) = parse_mouse_buttons(action_str) {
                MouseAction::Click(buttons)
            } else {
                return Err(anyhow::anyhow!("invalid mouse action: {}", action_str));
            }
        };

        Ok(MouseEvent(action, modifier))
    }
}

fn parse_mouse_buttons(s: &str) -> Result<MouseButtons, anyhow::Error> {
    let mut buttons = MouseButtons::empty();
    for part in s.split('+') {
        let part = part.trim();
        let b = match part {
            "click" | "lclick" => MouseButton::Left,
            "rclick" => MouseButton::Right,
            "mclick" => MouseButton::Middle,
            _ => MouseButton::from_str(part)
                .map_err(|_| anyhow::anyhow!("invalid mouse button: {}", part))?,
        };
        buttons |= b;
    }
    Ok(buttons)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Macro {
    Keyboard(Vec<Accord>),
    Media(MediaCode),
    Mouse(MouseEvent),
}

impl<'de> Deserialize<'de> for Macro {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MacroVisitor;

        impl<'de> Visitor<'de> for MacroVisitor {
            type Value = Macro;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a string, an array of chords, or a structured macro")
            }

            fn visit_str<E>(self, v: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Macro::from_str(v).map_err(E::custom)
            }

            fn visit_seq<A>(self, mut seq: A) -> std::result::Result<Self::Value, A::Error>
            where
                A: serde::de::SeqAccess<'de>,
            {
                let mut accords = Vec::new();
                while let Some(accord) = seq.next_element::<Accord>()? {
                    accords.push(accord);
                }
                Ok(Macro::Keyboard(accords))
            }
        }

        deserializer.deserialize_any(MacroVisitor)
    }
}

// Macro uses DeserializeFromStr, so from JSON's perspective it's just a String.
// Tell specta the same so generated TypeScript types are `string | null`.
impl specta::Type for Macro {
    fn inline(
        _type_map: &mut specta::TypeMap,
        _generics: specta::Generics,
    ) -> specta::datatype::DataType {
        specta::datatype::DataType::Primitive(specta::datatype::PrimitiveType::String)
    }
}

impl Macro {
    fn kind(&self) -> u8 {
        match self {
            Macro::Keyboard(_) => 1,
            Macro::Media(_) => 2,
            Macro::Mouse(_) => 3,
        }
    }
}

impl FromStr for Macro {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        if s.contains('(')
            || s.contains('+')
            || s.contains("wheelup")
            || s.contains("wheeldown")
            || s.contains("click")
            || s.contains("lclick")
            || s.contains("rclick")
            || s.contains("mclick")
        {
            if let Ok(mouse) = MouseEvent::from_str(s) {
                return Ok(Macro::Mouse(mouse));
            }
        }

        if let Ok(media) = MediaCode::from_str(s) {
            return Ok(Macro::Media(media));
        }

        let accords: std::result::Result<Vec<Accord>, _> =
            s.split(',').map(Accord::from_str).collect();
        Ok(Macro::Keyboard(accords?))
    }
}

impl Display for Macro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Macro::Keyboard(accords) => {
                write!(f, "{}", accords.iter().format(","))
            }
            Macro::Media(code) => {
                write!(f, "{}", code)
            }
            Macro::Mouse(event) => {
                write!(f, "{}", event)
            }
        }
    }
}

#[cfg(test)]
fn discard_trailing_zeroes(s: &[u8]) -> &[u8] {
    let end = s
        .iter()
        .rposition(|&b| b != 0)
        .map(|pos| pos + 1)
        .unwrap_or(s.len());
    &s[..end]
}

#[cfg(test)]
#[track_caller]
fn assert_messages(actual: &[u8], expected: &[&[u8]]) {
    assert!(actual.len() % 64 == 0);
    assert_eq!(
        actual.len() / 64,
        expected.len(),
        "expected number of messages: {}, actual: {}",
        expected.len(),
        actual.len() / 64
    );

    for (i, (actual_msg, expected_msg)) in actual.chunks(64).zip(expected).enumerate() {
        // Discard trailing zeroes for brevity.
        assert_eq!(
            discard_trailing_zeroes(actual_msg),
            discard_trailing_zeroes(expected_msg),
            "message #{}",
            i
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_custom_code() {
        assert_eq!("<23>".parse::<Code>().unwrap(), Code::Custom(23));
    }

    #[test]
    fn parse_accord() {
        assert_eq!(
            "A".parse::<Accord>().unwrap(),
            Accord::new(Modifiers::empty(), Some(WellKnownCode::A.into()))
        );
        assert_eq!(
            "a".parse::<Accord>().unwrap(),
            Accord::new(Modifiers::empty(), Some(WellKnownCode::A.into()))
        );
        assert_eq!(
            "f1".parse::<Accord>().unwrap(),
            Accord::new(Modifiers::empty(), Some(WellKnownCode::F1.into()))
        );
        assert_eq!(
            "ctrl-A".parse::<Accord>().unwrap(),
            Accord::new(Modifier::Ctrl, Some(WellKnownCode::A.into()))
        );
        assert_eq!(
            "win-ctrl-A".parse::<Accord>().unwrap(),
            Accord::new(
                Modifier::Win | Modifier::Ctrl,
                Some(WellKnownCode::A.into())
            )
        );
        assert_eq!(
            "win-ctrl".parse::<Accord>().unwrap(),
            Accord::new(Modifier::Win | Modifier::Ctrl, None)
        );
        assert_eq!(
            "shift-<100>".parse::<Accord>().unwrap(),
            Accord::new(Modifier::Shift, Some(Code::Custom(100)))
        );

        assert!("a1".parse::<Accord>().is_err());
        assert!("a+".parse::<Accord>().is_err());
    }

    #[test]
    fn parse_macro() {
        assert_eq!(
            "A,B".parse::<Macro>().unwrap(),
            Macro::Keyboard(vec![
                Accord::new(Modifiers::empty(), Some(WellKnownCode::A.into())),
                Accord::new(Modifiers::empty(), Some(WellKnownCode::B.into())),
            ])
        );
        assert_eq!(
            "ctrl-A,alt-backspace".parse::<Macro>().unwrap(),
            Macro::Keyboard(vec![
                Accord::new(Modifier::Ctrl, Some(WellKnownCode::A.into())),
                Accord::new(Modifier::Alt, Some(WellKnownCode::Backspace.into())),
            ])
        );
        assert_eq!(
            "click".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(
                MouseAction::Click(MouseButton::Left.into()),
                None
            ))
        );
        assert_eq!(
            "click+rclick".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(
                MouseAction::Click(MouseButton::Left | MouseButton::Right),
                None
            ))
        );
        assert_eq!(
            "ctrl-wheelup".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(MouseAction::Wheel(1), Some(MouseModifier::Ctrl)))
        );
        assert_eq!(
            "ctrl-click".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(
                MouseAction::Click(MouseButton::Left.into()),
                Some(MouseModifier::Ctrl)
            ))
        );
    }

    #[test]
    fn parse_click_syntax() {
        // Test new click(...) syntax with single button
        assert_eq!(
            "click(left)".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(
                MouseAction::Click(MouseButton::Left.into()),
                None
            ))
        );

        // Test new click(...) syntax with multiple buttons
        assert_eq!(
            "click(left+right)".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(
                MouseAction::Click(MouseButton::Left | MouseButton::Right),
                None
            ))
        );

        // Test new click(...) syntax with modifier
        assert_eq!(
            "ctrl-click(middle)".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(
                MouseAction::Click(MouseButton::Middle.into()),
                Some(MouseModifier::Ctrl)
            ))
        );
    }

    #[test]
    fn parse_media() {
        assert_eq!(
            "play".parse::<Macro>().unwrap(),
            Macro::Media(MediaCode::Play)
        );
    }

    #[test]
    fn parse_mouse_move() {
        assert_eq!(
            "move(1,2)".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(MouseAction::Move(1, 2), None))
        );
        assert_eq!(
            "ctrl-move(-5,10)".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(
                MouseAction::Move(-5, 10),
                Some(MouseModifier::Ctrl)
            ))
        );
    }

    #[test]
    fn parse_mouse_drag() {
        assert_eq!(
            "drag(left,1,2)".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(
                MouseAction::Drag(MouseButton::Left.into(), 1, 2),
                None
            ))
        );
        assert_eq!(
            "drag(left+right,5,-3)".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(
                MouseAction::Drag(MouseButton::Left | MouseButton::Right, 5, -3),
                None
            ))
        );
        assert_eq!(
            "ctrl-drag(middle,-10,15)".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(
                MouseAction::Drag(MouseButton::Middle.into(), -10, 15),
                Some(MouseModifier::Ctrl)
            ))
        );
        assert_eq!(
            "shift-drag(left+middle,0,0)".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(
                MouseAction::Drag(MouseButton::Left | MouseButton::Middle, 0, 0),
                Some(MouseModifier::Shift)
            ))
        );
    }

    #[test]
    fn parse_wheel_syntax() {
        assert_eq!(
            "wheel(1)".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(MouseAction::Wheel(1), None))
        );
        assert_eq!(
            "wheel(-5)".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(MouseAction::Wheel(-5), None))
        );
        assert_eq!(
            "ctrl-wheel(3)".parse::<Macro>().unwrap(),
            Macro::Mouse(MouseEvent(MouseAction::Wheel(3), Some(MouseModifier::Ctrl)))
        );
    }
}
