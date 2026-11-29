//! The Crosshair module's shared state: the look its settings describe, for the game-side
//! module (`src/mixins/pvp_module.rs`) to put on the game's own custom crosshair painter.
//!
//! The game paints the crosshair itself (shapes, a rim, a dot, a hover colour); the module
//! configures it from the mod's menu. With the module off, the game's own crosshair settings
//! stand untouched.

use crate::modules::{self, Id};
use std::sync::Mutex;

/// The crosshair's look: the game's own `Crosshair` settings, as the mod's module holds them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub custom: bool,
    /// The game's shape, by its place in `Shape::ALL` (cross, t, x, circle, square, dot).
    pub shape: usize,
    /// The game's colour, by its place in `Colour::ALL`.
    pub colour: usize,
    pub size: u8,
    pub gap: u8,
    pub thickness: u8,
    pub outline: bool,
    pub dot: bool,
}

/// The look the module holds, or `None` with the module off (the game's own settings stand).
static LOOK: Mutex<Option<Look>> = Mutex::new(None);

/// Rebuilds the look from the Crosshair module's settings.
pub fn publish(modules: &[modules::Module]) {
    let look = modules
        .iter()
        .find(|m| m.id == Id::Crosshair)
        .filter(|m| m.enabled)
        .map(|m| Look {
            custom: m.bool("custom"),
            shape: m.choice("shape").min(5),
            colour: m.choice("colour").min(9),
            size: m.f32("size").round().clamp(1.0, 12.0) as u8,
            gap: m.f32("gap").round().clamp(0.0, 8.0) as u8,
            thickness: m.f32("thickness").round().clamp(1.0, 4.0) as u8,
            outline: m.bool("outline"),
            dot: m.bool("dot"),
        });
    *LOOK.lock().unwrap_or_else(|e| e.into_inner()) = look;
}

/// The look to apply now.
pub fn current() -> Option<Look> {
    *LOOK.lock().unwrap_or_else(|e| e.into_inner())
}

/// The game's shapes and colours, in their order, for the module's choice rows.
pub const SHAPES: [&str; 6] = ["Cross", "T", "X", "Circle", "Square", "Dot"];
pub const COLOURS: [&str; 10] = [
    "Inverted", "White", "Red", "Orange", "Yellow", "Green", "Cyan", "Blue", "Magenta", "Black",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_look_follows_the_module_and_only_when_it_is_on() {
        let mut mods = modules::defaults();
        let set = |mods: &mut [modules::Module], key: &str, value: &str| {
            let module = mods.iter_mut().find(|m| m.id == Id::Crosshair).unwrap();
            module.enabled = true;
            module
                .settings
                .iter_mut()
                .find(|s| s.key() == key)
                .unwrap()
                .read(value);
        };
        for (key, value) in [
            ("shape", "circle"),
            ("colour", "red"),
            ("size", "6"),
            ("gap", "2"),
            ("thickness", "2"),
            ("outline", "true"),
            ("dot", "true"),
        ] {
            set(&mut mods, key, value);
        }
        publish(&mods);
        assert_eq!(
            current(),
            Some(Look {
                custom: false,
                shape: 3,
                colour: 2,
                size: 6,
                gap: 2,
                thickness: 2,
                outline: true,
                dot: true,
            })
        );
        // Custom on, through its own switch.
        set(&mut mods, "custom", "true");
        publish(&mods);
        assert!(current().unwrap().custom);
        // Off: the game's own settings stand.
        mods.iter_mut()
            .find(|m| m.id == Id::Crosshair)
            .unwrap()
            .enabled = false;
        publish(&mods);
        assert_eq!(current(), None);
    }
}
