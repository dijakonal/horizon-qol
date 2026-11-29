fn qol_ghast_seat_mob(
    value: [f64; 3],
    vehicle: &horizon_client::mobs::Mob,
) -> [f64; 3] {
    // Horizon QoL: the happy ghast's seats scale with the ghast, as every
    // other seat does — a ghastling's or scaled ghast's back is where its box
    // now is, not 4 blocks up.
    let s = f64::from(vehicle.model_scale());
    [value[0] * s, value[1] * s, value[2] * s]
}
