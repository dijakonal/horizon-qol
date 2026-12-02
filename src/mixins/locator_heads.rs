fn horizon_qol_locator_heads(
    game: &crate::game::Game<'_>,
    mut draws: Vec<GuiDraw>,
) -> Vec<GuiDraw> {
    // Horizon QoL's Player Heads: each player's dot on the locator bar becomes their face, framed
    // in the dot's colour. A dot is told by its colour, which the game makes from the player's
    // UUID (`TrackedWaypoint`'s default colour); a dot a server coloured itself stays a dot.
    use horizon_client::hud_layout::{Blend, GuiDraw};
    // The locator bar's arrows are animated strips (7x10: two 7x5 frames). The game gives each
    // arrow the whole strip's size as its frame region, but the GUI atlas packs only the first
    // frame and turns it in place (`HudAtlas::sprite_animations`). Dividing by the strip's height
    // then samples half a frame, so the arrow shows only its top half. Drop the region: the atlas
    // animates the packed frame itself, as vanilla's `blitSprite` does.
    for draw in &mut draws {
        if let GuiDraw::Sprite { sprite, region, .. } = draw
            && sprite.starts_with("hud/locator_bar_arrow")
        {
            *region = None;
        }
    }
    if !mod_horizon_qol::locator_heads() {
        return draws;
    }
    let atlas = &game.gui.atlas;
    let uuid_hash = |u: u128| {
        let hilo = (u >> 64) as u64 ^ u as u64;
        ((hilo >> 32) as i32) ^ (hilo as i32)
    };
    let players: Vec<(u32, &String)> = atlas
        .object_skins
        .iter()
        .filter_map(|(key, skin)| {
            let uuid = u128::from_str_radix(key.strip_prefix("id:")?, 16).ok()?;
            let colour = horizon_client::locator_bar::set_brightness(
                0xFF00_0000 | uuid_hash(uuid) as u32,
                0.9,
            );
            Some((colour, skin))
        })
        .collect();
    let mut out = Vec::with_capacity(draws.len());
    for draw in draws {
        // Only the game's own round dots become faces; a server-styled waypoint
        // icon keeps its sprite. The face is a `Blit` of the player's skin
        // texture (the base face, then the hat layer), framed in the dot's
        // colour.
        let head = match &draw {
            GuiDraw::Sprite {
                sprite,
                x,
                y,
                w: 9,
                h: 9,
                color,
                ..
            } if sprite.starts_with("hud/locator_bar_dot") => {
                players
                    .iter()
                    .find(|(c, _)| c == color)
                    .map(|(c, skin)| (*x, *y, *c, (*skin).clone()))
            }
            _ => None,
        };
        let Some((x, y, colour, skin)) = head else {
            out.push(draw);
            continue;
        };
        out.push(GuiDraw::Fill {
            x0: x,
            y0: y,
            x1: x + 9,
            y1: y + 9,
            color: colour,
        });
        for u in [8.0_f32, 40.0] {
            out.push(GuiDraw::Blit {
                texture: skin.clone().into(),
                blend: Blend::Textured,
                x: x + 1,
                y: y + 1,
                w: 7,
                h: 7,
                uv: [u, 8.0],
                src: [8, 8],
                tex: [64, 64],
                color: u32::MAX,
            });
        }
    }
    out
}
