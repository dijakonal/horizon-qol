//! The Connected Glass module, mod side: the module's switch, the runtime
//! sprites the listener pushes into the block atlas, and the CTM rule the
//! game's own connected-textures system reads from the mod's pack layer.
//!
//! The glass connects through OptiFine's CTM format, which Horizon meshes
//! natively (`connected.rs`): the rule (`assets/horizon_qol/optifine/ctm/glass/
//! glass.properties`) matches the glass sprite with the 47-tile template, and
//! the tiles it draws are the module's runtime sprites
//! (`horizon_qol:block/ctm/glass/<n>`). With the module off the listener
//! pushes nothing, the tiles are missing and every face keeps its own sprite.

use std::sync::atomic::{AtomicBool, Ordering};

use mod_api::{Identifier, RuntimeSprite, TextureAtlas};

/// The generated tiles, cut from vanilla's glass texture.
mod tiles;

/// How many tiles the 47-tile template draws.
pub const TILE_COUNT: usize = 47;

/// The module's switch as the listener last saw it. `true` from the start: the
/// module is on by default, and the first resource load happens before the
/// first tick could read the config.
static CONNECTED: AtomicBool = AtomicBool::new(true);

/// The client tick keeps the switch in step with the module.
pub fn set_enabled(on: bool) {
    CONNECTED.store(on, Ordering::Relaxed);
}

fn enabled() -> bool {
    CONNECTED.load(Ordering::Relaxed)
}

/// `register_runtime_sprites`: the tiles, when the module is on. Without them
/// the CTM rule's tiles are missing and every glass face keeps its own sprite.
pub fn runtime_sprites(sprites: &mut Vec<RuntimeSprite>) {
    if !enabled() {
        return;
    }
    for (n, png) in tiles::TILES.iter().enumerate() {
        sprites.push(RuntimeSprite {
            atlas: TextureAtlas::Blocks,
            id: Identifier::from_parts("horizon_qol", &format!("block/ctm/glass/{n}"))
                .expect("a valid tile id"),
            png: png.to_vec(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_listener_pushes_the_tiles_only_when_the_module_is_on() {
        set_enabled(true);
        let mut sprites = Vec::new();
        runtime_sprites(&mut sprites);
        assert_eq!(sprites.len(), TILE_COUNT);
        assert_eq!(
            sprites[0].id.to_string(),
            "horizon_qol:block/ctm/glass/0",
            "the tile ids are the names the CTM rule's tiles resolve to"
        );
        set_enabled(false);
        let mut sprites = Vec::new();
        runtime_sprites(&mut sprites);
        assert!(sprites.is_empty());
        set_enabled(true);
    }
}
