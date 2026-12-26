//! The names of the keys, as the original has them.

/// By scancode: the first one, and the names from there on.
const NAMES: [(usize, &[&str]); 9] = [
    (
        1,
        &[
            "esc",
            "1",
            "2",
            "3",
            "4",
            "5",
            "6",
            "7",
            "8",
            "9",
            "0",
            "minus",
            "equal",
            "backspace",
            "tab",
            "q",
            "w",
            "e",
            "r",
            "t",
            "y",
            "u",
            "i",
            "o",
            "p",
            "left bracket",
            "right bracket",
            "enter",
            "left control",
            "a",
            "s",
            "d",
            "f",
            "g",
            "h",
            "j",
            "k",
            "l",
            "semicolon",
            "tick",
            "apostrophe",
            "left shift",
            "backslash",
            "z",
            "x",
            "c",
            "v",
            "b",
            "n",
            "m",
            "comma",
            "period",
            "slash",
            "right shift",
            "keypad-star",
            "left alt",
            "space",
            "capslock",
            "f1",
            "f2",
            "f3",
            "f4",
            "f5",
            "f6",
            "f7",
            "f8",
            "f9",
            "f10",
            "numlock",
            "scrolllock",
            "keypad-7",
            "keypad-8",
            "keypad-9",
            "keypad-minus",
            "keypad-4",
            "keypad-5",
            "keypad-6",
            "keypad-plus",
            "keypad-1",
            "keypad-2",
            "keypad-3",
            "keypad-0",
            "keypad-del",
            "sysreq",
        ],
    ),
    (87, &["f11", "f12"]),
    (156, &["keypad-enter", "right control"]),
    (181, &["keypad-slash"]),
    (183, &["printscr", "right alt"]),
    (199, &["home", "up arrow", "page up"]),
    (203, &["left arrow"]),
    (205, &["right arrow"]),
    (207, &["end", "down arrow", "page down", "ins", "del"]),
];

/// `None` for a key that the original does not know.
pub fn name_of_key(key: i32) -> Option<&'static str> {
    let key = usize::try_from(key).ok()?;
    let (first, names) = NAMES.iter().rfind(|(first, _)| *first <= key)?;
    names.get(key - first).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_without_a_name_are_unknown() {
        assert_eq!(
            [0, 1, 84, 85, 86, 88, 89, 211, 212, -1].map(|key| name_of_key(key).is_some()),
            [false, true, true, false, false, true, false, true, false, false]
        );
        assert_eq!((name_of_key(42), name_of_key(200)), (Some("left shift"), Some("up arrow")));
    }
}
