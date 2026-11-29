fn qol_player_layers(
    game: &mut Seat,
    m: &PlayerModel,
    draw: &mut dyn PlayerDraw,
) {
    // Horizon QoL's Cosmetics module: the game's `Seat::player_layers` with one
    // change — what the mod's player wears comes from the mod, not the service
    // (`worn` below). Everyone else wears what the service answered. The body is
    // the pinned build's own, kept faithful so the mod's items draw through the
    // game's whole path (meshes, atlas, animation, gear covering).
    if m.invisible {
        return;
    }
    let own = m.kind == Kind::Own;
    // "Name tags only": other players' styles beside their names, nothing on their bodies.
    let bodies = own || game.others() == Others::Shown;
    let ticks = draw.ticks();
    // An emote's props: its time and weight while it plays.
    let emote = emotes::pose_playing(draw.body_pose()).and_then(|p| {
        let (t, w) = p.at(ticks)?;
        (p.item.vertices > 0).then(|| (p.item.clone(), t, w))
    });
    let client = game.client.as_ref().filter(|_| bodies);
    let mut worn = client.and_then(|c| worn_of(c, game.shows(own), || game.uuid_of(m)));
    // The mod's cosmetics on its player, in the mod's own order.
    if own && let Some(qol) = crate::game::cosmetics::qol_cosmetics::worn() {
        worn = Some(qol);
    }
    // Items on one bone (a back item, a shoulder pet and a shirt ride the body) share its
    // matrix: the head, the body and the two arms at most.
    let mut bones: [Option<(Bone, [[f32; 4]; 4])>; 4] = [None; 4];
    let worn_items = worn.iter().flat_map(|w| w.iter()).map(|i| (i, None));
    let emote_items = emote.iter().map(|(i, t, w)| (i, Some((*t, *w))));
    for (item, emoting) in worn_items.chain(emote_items) {
        // On no bone, around the model in the world.
        if let (Slot::Companion | Slot::Trail | Slot::Aura, None) = (item.slot, emoting) {
            if draw.pass() == Pass::World {
                game.fx(m, item, draw);
            }
            continue;
        }
        // Covered by gear, or drawn by no bone (a name tag style).
        if emoting.is_none() && covered(m.gear, item.slot) {
            continue;
        }
        let Some(uv) = game.uv(item, |id| draw.sprite(id)) else {
            continue;
        };
        for i in 0..game.kept(item).meshes.len() {
            let (bone_of, mesh) = game.kept(item).meshes[i].clone();
            let known = bones.iter().flatten().find(|(b, _)| *b == bone_of);
            let matrix = match known {
                Some(&(_, matrix)) => matrix,
                None => {
                    let Some(matrix) = draw.bone(bone_of) else {
                        continue;
                    };
                    if let Some(free) = bones.iter_mut().find(|b| b.is_none()) {
                        *free = Some((bone_of, matrix));
                    }
                    matrix
                }
            };
            draw.draw(&mesh, matrix, Look::new(uv), &mut |p| {
                item.animate(ticks, |name, pose| *p.pose(name) = pose);
                if let (Some((t, w)), Some(e)) = (emoting, &item.emote) {
                    e.pose_props(t, |n| item.rest(n), |n, pose| *p.pose(n) = pose);
                    // Props grow in and shrink out with the emote's blend.
                    let root = p.pose(&mesh.name);
                    for s in &mut root[6..9] {
                        *s *= w;
                    }
                }
            });
        }
    }
}
