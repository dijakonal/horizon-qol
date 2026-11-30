fn qol_jab_charge(value: bool, game: &mut crate::game::Game<'_>) -> bool {
    // Horizon QoL: the remote jab's charge gate used a tolerance of 0 while
    // the server's own check allows 5 (`cannotAttackWithItem`'s spear
    // tolerance), so a jab charged a few ticks later than the client thought
    // never sent — and the Lunge never launched. The client now gates with the
    // server's tolerance, and the server accepts what the client sends.
    if value {
        return value;
    }
    let charged = (game.hand_strength.ticker as f32 + 5.0)
        / horizon_client::attack_strength::delay(game.main_hand_attack_speed())
        >= 1.0;
    charged
}
