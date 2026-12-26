//! The gamepad: the first one with a stick.

use gilrs::{Axis, Button, Gilrs};
use rustrally::computer::CONTROLS;
use rustrally::diagnostics::log;

#[derive(Default)]
pub struct Gamepad {
    gamepads: Option<Gilrs>,
    is_broken: bool,
}

impl Gamepad {
    /// Only for who wants to use one.
    fn open(&mut self) {
        match Gilrs::new() {
            Ok(gamepads) => self.gamepads = Some(gamepads),
            Err(error) => {
                log(&format!("gamepad: {error}"));
                self.is_broken = true;
            }
        }
    }

    /// In the order of `computer::CONTROLS`. The cross counts like the stick.
    pub fn read(&mut self) -> Option<[bool; CONTROLS]> {
        const LEAST_MOVEMENT: f32 = 0.4;
        if self.gamepads.is_none() && !self.is_broken {
            self.open();
        }
        let gamepads = self.gamepads.as_mut()?;
        while gamepads.next_event().is_some() {}
        let has_stick =
            |pad: &gilrs::Gamepad| pad.axis_code(Axis::LeftStickX).is_some() && pad.axis_code(Axis::LeftStickY).is_some();
        let (_, pad) = gamepads.gamepads().find(|(_, pad)| has_stick(pad))?;
        let (x, y) = (pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY)); // up is positive
        let is_down = |button| pad.is_pressed(button);
        Some([
            false,
            x < -LEAST_MOVEMENT || is_down(Button::DPadLeft),
            x > LEAST_MOVEMENT || is_down(Button::DPadRight),
            y > LEAST_MOVEMENT || is_down(Button::DPadUp),
            y < -LEAST_MOVEMENT || is_down(Button::DPadDown),
            is_down(Button::South),
            is_down(Button::East),
            is_down(Button::West),
            is_down(Button::North),
        ])
    }
}
