fn qol_jab_charge(value: bool, game: &mut crate::game::Game<'_>) -> bool {
    // Horizon QoL: the remote jab's charge gate used a tolerance of 0 while
    // the server's own check allows 5, so a jab charged a few ticks later
    // than the client thought never sent — and the Lunge never launched. The
    // gate now runs the same check with the server's tolerance: the client
    // sends exactly the jabs the server accepts. (The predicate reads
    // "cannot": true blocks the jab; the held-is-kinetic half is the caller's
    // own `spear.is_some()`.)
    let _ = value;
    (game.hand_strength.ticker + 5) as f32
        / horizon_client::attack_strength::delay(game.main_hand_attack_speed())
        < 1.0
}
