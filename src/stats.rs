//! What the game already measures, shared with its game side (`src/mixins/pvp_module.rs`):
//! the last hit's reach, the combo, the connection's ping, the world's day and the food, for
//! the HUD modules that show them.

use std::sync::Mutex;

/// The stats as the game side last fed them. `reach` is hundredths of a block while the last
/// hit is recent; `ping` is the tab list's latency in milliseconds; `day` counts from the
/// world's time (day 1 is the first); `food` is the food (0-20) and the saturation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    pub reach: Option<u32>,
    pub combo: u32,
    pub ping: Option<i32>,
    pub day: Option<u64>,
    pub food: Option<(i32, f32)>,
}

static STATS: Mutex<Stats> = Mutex::new(Stats {
    reach: None,
    combo: 0,
    ping: None,
    day: None,
    food: None,
});

/// The game side feeds the stats each tick.
pub fn feed(stats: Stats) {
    *STATS.lock().unwrap_or_else(|e| e.into_inner()) = stats;
}

/// The stats as they are.
pub fn get() -> Stats {
    *STATS.lock().unwrap_or_else(|e| e.into_inner())
}

/// `n` hundredths of a block as "3.05", as the game's reach display reads.
pub fn hundredths(n: u32) -> String {
    format!("{}.{:02}", n / 100, n % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feeding_holds_until_the_next_feed() {
        feed(Stats {
            reach: Some(312),
            combo: 3,
            ping: Some(48),
            day: Some(7),
            food: Some((18, 5.5)),
        });
        let got = get();
        assert_eq!(got.reach, Some(312));
        assert_eq!(got.combo, 3);
        assert_eq!(got.ping, Some(48));
        assert_eq!(got.day, Some(7));
        assert_eq!(got.food, Some((18, 5.5)));
        feed(Stats::default());
        assert_eq!(get(), Stats::default());
    }

    #[test]
    fn hundredths_read_as_blocks() {
        assert_eq!(hundredths(305), "3.05");
        assert_eq!(hundredths(40), "0.40");
    }
}
