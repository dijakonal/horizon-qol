//! Horizon QoL's stat HUDs and Crosshair, game side: what the game already measures (the
//! reach of the last hit, the combo, the tab list's ping, the world's day and the food) goes
//! to the mod each tick, and the Crosshair module's look is put on the game's own painter.

use crate::game::Game;

/// Each client tick: the stats the mod's HUD modules show, and the Crosshair module's look.
pub(in crate::game) fn feed(game: &mut Game<'_>) {
    let now = game.started.elapsed().as_secs_f64();
    let multiplayer = game.remote.is_some() && !game.has_singleplayer_server();
    let day = game.world.day_time.div_euclid(24000).max(0) as u64 + 1;
    mod_horizon_qol::stats::feed(mod_horizon_qol::stats::Stats {
        reach: game.pvp.reach.hundredths(now),
        combo: game.pvp.combo.count(now),
        ping: game.own_latency().filter(|&ms| ms > 0 && multiplayer),
        day: Some(day),
        food: game
            .player
            .as_ref()
            .map(|p| (p.health.food.food, p.health.food.saturation)),
    });
    // The Crosshair module's look, written through when it differs from the settings' own.
    if let Some(look) = mod_horizon_qol::crosshair::current() {
        let c = &mut game.settings.extras.pvp.crosshair;
        let same = c.custom == look.custom
            && c.shape as usize == look.shape
            && c.colour as usize == look.colour
            && c.size == look.size
            && c.gap == look.gap
            && c.thickness == look.thickness
            && c.outline == look.outline
            && c.dot == look.dot;
        if !same {
            c.custom = look.custom;
            c.shape = horizon_client::pvp::Shape::ALL[look.shape];
            c.colour = horizon_client::pvp::Colour::ALL[look.colour];
            c.size = look.size;
            c.gap = look.gap;
            c.thickness = look.thickness;
            c.outline = look.outline;
            c.dot = look.dot;
            game.settings.save(&crate::game::Game::options_path());
        }
    }
}
