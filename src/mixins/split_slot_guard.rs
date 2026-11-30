fn horizon_qol_split_slot_guard(
    ops: &[(Option<usize>, i32, horizon_client::menu::Input)],
) -> ::core::ops::ControlFlow<Option<(usize, u32, u32)>> {
    // Horizon QoL: a split click (a right-click pickup) on one of the menu's
    // computed slots — the crafting result (200) or the crafter's result (309)
    // — has nothing to split: the game's `slot_mut` has no arm for them and
    // indexes the player's 36-slot inventory with the slot number, panicking
    // (in `vanilla Horizon`, index 200, the len 36). The split is skipped and
    // the click goes on through the menu's own path, which handles the slot
    // and lets the server decide.
    match ops {
        [(Some(200), 1, horizon_client::menu::Input::Pickup)]
        | [(Some(309), 1, horizon_client::menu::Input::Pickup)] => {
            ::core::ops::ControlFlow::Break(None)
        }
        _ => ::core::ops::ControlFlow::Continue(()),
    }
}
