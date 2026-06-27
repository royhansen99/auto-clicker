use rdev::{Key, Button};
use super::click::{KeyType};

pub fn serialize(key_type: KeyType) -> String {
    match key_type {
        KeyType::A(key) => match key { // Keyboard
            Key::Unknown(code) => format!("A/Unknown/{}", code),
            standard_key => format!("{:?}", standard_key),
        },
        KeyType::B(button) => match button { // Mouse
            Button::Unknown(code) => format!("B/Unknown/{}", code),
            standard_key => format!("{:?}", standard_key),
        }
    }
}

pub fn deserialize(str: &str) -> KeyType {
    if str.starts_with("A/Unknown") || str.starts_with("B/Unknown") {
        let split: Vec<&str> = str.split("/").collect();

        if str.starts_with("A") {
            let code: u32 = split[2].parse::<u32>().unwrap();
            return KeyType::A(Key::Unknown(code)); 
        } else {
            let code: u8 = split[2].parse::<u8>().unwrap();
            return KeyType::B(Button::Unknown(code)); 
        }
    }

    match str {
        "Alt" => KeyType::A(Key::Alt),
        "AltGr" => KeyType::A(Key::AltGr),
        "Backspace" => KeyType::A(Key::Backspace),
        "CapsLock" => KeyType::A(Key::CapsLock),
        "ControlLeft" => KeyType::A(Key::ControlLeft),
        "ControlRight" => KeyType::A(Key::ControlRight),
        "Delete" => KeyType::A(Key::Delete),
        "DownArrow" => KeyType::A(Key::DownArrow),
        "End" => KeyType::A(Key::End),
        "Escape" => KeyType::A(Key::Escape),
        "F1" => KeyType::A(Key::F1),
        "F10" => KeyType::A(Key::F10),
        "F11" => KeyType::A(Key::F11),
        "F12" => KeyType::A(Key::F12),
        "F2" => KeyType::A(Key::F2),
        "F3" => KeyType::A(Key::F3),
        "F4" => KeyType::A(Key::F4),
        "F5" => KeyType::A(Key::F5),
        "F6" => KeyType::A(Key::F6),
        "F7" => KeyType::A(Key::F7),
        "F8" => KeyType::A(Key::F8),
        "F9" => KeyType::A(Key::F9),
        "Home" => KeyType::A(Key::Home),
        "LeftArrow" => KeyType::A(Key::LeftArrow),
        "MetaLeft" => KeyType::A(Key::MetaLeft),
        "MetaRight" => KeyType::A(Key::MetaRight),
        "PageDown" => KeyType::A(Key::PageDown),
        "PageUp" => KeyType::A(Key::PageUp),
        "Return" => KeyType::A(Key::Return),
        "RightArrow" => KeyType::A(Key::RightArrow),
        "ShiftLeft" => KeyType::A(Key::ShiftLeft),
        "ShiftRight" => KeyType::A(Key::ShiftRight),
        "Space" => KeyType::A(Key::Space),
        "Tab" => KeyType::A(Key::Tab),
        "UpArrow" => KeyType::A(Key::UpArrow),
        "PrintScreen" => KeyType::A(Key::PrintScreen),
        "ScrollLock" => KeyType::A(Key::ScrollLock),
        "Pause" => KeyType::A(Key::Pause),
        "NumLock" => KeyType::A(Key::NumLock),
        "BackQuote" => KeyType::A(Key::BackQuote),
        "Num1" => KeyType::A(Key::Num1),
        "Num2" => KeyType::A(Key::Num2),
        "Num3" => KeyType::A(Key::Num3),
        "Num4" => KeyType::A(Key::Num4),
        "Num5" => KeyType::A(Key::Num5),
        "Num6" => KeyType::A(Key::Num6),
        "Num7" => KeyType::A(Key::Num7),
        "Num8" => KeyType::A(Key::Num8),
        "Num9" => KeyType::A(Key::Num9),
        "Num0" => KeyType::A(Key::Num0),
        "Minus" => KeyType::A(Key::Minus),
        "Equal" => KeyType::A(Key::Equal),
        "KeyQ" => KeyType::A(Key::KeyQ),
        "KeyW" => KeyType::A(Key::KeyW),
        "KeyE" => KeyType::A(Key::KeyE),
        "KeyR" => KeyType::A(Key::KeyR),
        "KeyT" => KeyType::A(Key::KeyT),
        "KeyY" => KeyType::A(Key::KeyY),
        "KeyU" => KeyType::A(Key::KeyU),
        "KeyI" => KeyType::A(Key::KeyI),
        "KeyO" => KeyType::A(Key::KeyO),
        "KeyP" => KeyType::A(Key::KeyP),
        "LeftBracket" => KeyType::A(Key::LeftBracket),
        "RightBracket" => KeyType::A(Key::RightBracket),
        "KeyA" => KeyType::A(Key::KeyA),
        "KeyS" => KeyType::A(Key::KeyS),
        "KeyD" => KeyType::A(Key::KeyD),
        "KeyF" => KeyType::A(Key::KeyF),
        "KeyG" => KeyType::A(Key::KeyG),
        "KeyH" => KeyType::A(Key::KeyH),
        "KeyJ" => KeyType::A(Key::KeyJ),
        "KeyK" => KeyType::A(Key::KeyK),
        "KeyL" => KeyType::A(Key::KeyL),
        "SemiColon" => KeyType::A(Key::SemiColon),
        "Quote" => KeyType::A(Key::Quote),
        "BackSlash" => KeyType::A(Key::BackSlash),
        "IntlBackslash" => KeyType::A(Key::IntlBackslash),
        "KeyZ" => KeyType::A(Key::KeyZ),
        "KeyX" => KeyType::A(Key::KeyX),
        "KeyC" => KeyType::A(Key::KeyC),
        "KeyV" => KeyType::A(Key::KeyV),
        "KeyB" => KeyType::A(Key::KeyB),
        "KeyN" => KeyType::A(Key::KeyN),
        "KeyM" => KeyType::A(Key::KeyM),
        "Comma" => KeyType::A(Key::Comma),
        "Dot" => KeyType::A(Key::Dot),
        "Slash" => KeyType::A(Key::Slash),
        "Insert" => KeyType::A(Key::Insert),
        "KpReturn" => KeyType::A(Key::KpReturn),
        "KpMinus" => KeyType::A(Key::KpMinus),
        "KpPlus" => KeyType::A(Key::KpPlus),
        "KpMultiply" => KeyType::A(Key::KpMultiply),
        "KpDivide" => KeyType::A(Key::KpDivide),
        "Kp0" => KeyType::A(Key::Kp0),
        "Kp1" => KeyType::A(Key::Kp1),
        "Kp2" => KeyType::A(Key::Kp2),
        "Kp3" => KeyType::A(Key::Kp3),
        "Kp4" => KeyType::A(Key::Kp4),
        "Kp5" => KeyType::A(Key::Kp5),
        "Kp6" => KeyType::A(Key::Kp6),
        "Kp7" => KeyType::A(Key::Kp7),
        "Kp8" => KeyType::A(Key::Kp8),
        "Kp9" => KeyType::A(Key::Kp9),
        "KpDelete" => KeyType::A(Key::KpDelete),
        "Function" => KeyType::A(Key::Function),

        // Mouse keys
        "Left" => KeyType::B(Button::Left),
        "Right" => KeyType::B(Button::Right),
        "Middle" => KeyType::B(Button::Middle),

        // Reaching this should not be possible.
        _ => KeyType::A(Key::KeyA)
    }
}

pub fn key_to_name(key: Key) -> &'static str {
    match key {
        // --- Letters ---
        Key::KeyA => "A",     Key::KeyB => "B",     Key::KeyC => "C",     Key::KeyD => "D",
        Key::KeyE => "E",     Key::KeyF => "F",     Key::KeyG => "G",     Key::KeyH => "H",
        Key::KeyI => "I",     Key::KeyJ => "J",     Key::KeyK => "K",     Key::KeyL => "L",
        Key::KeyM => "M",     Key::KeyN => "N",     Key::KeyO => "O",     Key::KeyP => "P",
        Key::KeyQ => "Q",     Key::KeyR => "R",     Key::KeyS => "S",     Key::KeyT => "T",
        Key::KeyU => "U",     Key::KeyV => "V",     Key::KeyW => "W",     Key::KeyX => "X",
        Key::KeyY => "Y",     Key::KeyZ => "Z",

        // --- Numbers ---
        Key::Num0 => "0",     Key::Num1 => "1",     Key::Num2 => "2",     Key::Num3 => "3",
        Key::Num4 => "4",     Key::Num5 => "5",     Key::Num6 => "6",     Key::Num7 => "7",
        Key::Num8 => "8",     Key::Num9 => "9",

        // --- Modifiers & System Controls ---
        Key::ShiftLeft => "Left Shift",
        Key::ShiftRight => "Right Shift",
        Key::ControlLeft => "Left Ctrl",
        Key::ControlRight => "Right Ctrl",
        Key::Alt => "Left Alt",
        Key::AltGr => "Right Alt (AltGr)",
        Key::MetaLeft => "Left Super/Win",
        Key::MetaRight => "Right Super/Win",
        Key::CapsLock => "Caps Lock",
        Key::NumLock => "Num Lock",
        Key::ScrollLock => "Scroll Lock",

        // --- Structural & Navigation ---
        Key::Return => "Enter",
        Key::Space => "Space",
        Key::Escape => "Esc",
        Key::Backspace => "Backspace",
        Key::Tab => "Tab",
        Key::PrintScreen => "Print Screen",
        Key::Pause => "Pause/Break",
        Key::Insert => "Insert",
        Key::Delete => "Delete",
        Key::Home => "Home",
        Key::End => "End",
        Key::PageUp => "Page Up",
        Key::PageDown => "Page Down",

        // --- Directional Arrows ---
        Key::UpArrow => "Up Arrow",
        Key::DownArrow => "Down Arrow",
        Key::LeftArrow => "Left Arrow",
        Key::RightArrow => "Right Arrow",

        // --- Function Keys ---
        Key::F1 => "F1",     Key::F2 => "F2",     Key::F3 => "F3",     Key::F4 => "F4",
        Key::F5 => "F5",     Key::F6 => "F6",     Key::F7 => "F7",     Key::F8 => "F8",
        Key::F9 => "F9",     Key::F10 => "F10",   Key::F11 => "F11",   Key::F12 => "F12",

        // --- Punctuation & Math Operators ---
        Key::BackQuote => "`",
        Key::Minus => "-",
        Key::Equal => "=",
        Key::LeftBracket => "[",
        Key::RightBracket => "]",
        Key::BackSlash => "\\",
        Key::SemiColon => ";",
        Key::Quote => "'",
        Key::Comma => ",",
        Key::Dot => ".",
        Key::Slash => "/",

        // --- Numpad (Specific Hardware Variants) ---
        Key::Kp0 => "Numpad 0",       Key::Kp1 => "Numpad 1",       Key::Kp2 => "Numpad 2",
        Key::Kp3 => "Numpad 3",       Key::Kp4 => "Numpad 4",       Key::Kp5 => "Numpad 5",
        Key::Kp6 => "Numpad 6",       Key::Kp7 => "Numpad 7",       Key::Kp8 => "Numpad 8",
        Key::Kp9 => "Numpad 9",
        Key::KpMinus => "Numpad -",   Key::KpPlus => "Numpad +",    Key::KpMultiply => "Numpad *",
        Key::KpDivide => "Numpad /",  Key::KpReturn => "Numpad Enter", Key::KpDelete => "Numpad .",

        // --- Fallback Safe-Catch ---
        // Handles media keys (Volume, Play/Pause) or OS-defined Unknown codes
        // Key::Unknown(code) => {
        //     let mut name = String::with_capacity(16);
        //     let _ = write!(name, "{:?}", code);

        //     name
        // }
        _ => "Unknown"
    }
}

pub fn button_to_name(button: Button) -> &'static str {
    match button {
        Button::Left => "Mouse-left",
        Button::Right => "Mouse-right",
        Button::Middle => "Mouse-middle",
        Button::Unknown(code) =>
            match code {
                1 => "Mouse-backward",
                2 => "Mouse-forward",
                _ => "Unknown"
            }
    }
}
