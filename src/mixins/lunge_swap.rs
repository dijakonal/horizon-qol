fn qol_swap_charge(game: &mut crate::game::Game<'_>) {
    // Horizon QoL: the swap resets the attack charge when it starts. The
    // client doesn't predict the swap, so without this its charge keeps the
    // old item's until the answer lands — a lunge in that window flies on the
    // client alone, and the server's move checks pull it back. The game's own
    // server resets its copy the tick after the swap either way, so both
    // sides now agree: the lunge waits for the charge, as a swap's reset
    // reads in vanilla.
    game.attack_ticks = 0;
}
