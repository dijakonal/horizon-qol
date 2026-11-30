fn horizon_qol_lunge_predict(game: &mut crate::game::Game<'_>) {
    // Horizon QoL: predict the Lunge's impulse at the jab, as vanilla's own
    // client does — the server stabs and applies the impulse in its tick, and
    // without the prediction the client's dash starts a tick after the
    // server's, tripping the moved-wrongly check and snapping the player back.
    // The game's own requirements (not riding, gliding or in water, and the
    // food) gate it here the same way they gate it on the server.
    game.post_piercing_attack();
}
