"""Generates Horizon QoL's connected-glass assets: the 47 CTM tiles of OptiFine's 8-way
template, cut from vanilla's glass texture per the connection mask each tile draws, plus the
CTM properties file. The game's own connected-textures system
(`horizon-client-render/src/connected.rs`) reads the rules from `optifine/ctm` packs at load.

Run from the repository root: python3 tools/connected_glass.py

The tiles land in `assets/horizon_qol/ctm_glass/` (outside `textures/block/`, so they are not
stitched into the block atlas on their own) and are pushed into the atlas at runtime by the
Connected Glass module's `register_runtime_sprites` listener, under
`horizon_qol:block/ctm/glass/<n>`.
"""

from pathlib import Path

from PIL import Image

ASSETS = Path("assets/horizon_qol/ctm_glass")
CTM = Path("assets/horizon_qol/optifine/ctm/glass")
GLASS = Path(
    "/home/dijakonal/.local/share/horizon-launcher/versions/"
    "nightly-2026-11-20-0a875da/.local/horizon-client/26.3/"
    "assets/minecraft/textures/block/glass.png"
)

# The neighbour bits, as the game's `ctm/connect.rs` spells them.
U, UR, R, DR, D, DL, L, UL = 1, 2, 4, 8, 16, 32, 64, 128

# The 47 tiles of `ctm_template.png`, as the neighbours each one joins: its sides, and a
# corner only where both sides beside it join. Verbatim from the game's source.
TEMPLATE = [
    0,
    R,
    R | L,
    L,
    R | D,
    D | L,
    U | R | D,
    R | D | L,
    U | UR | R | D | L,
    U | R | DR | D | L,
    U | R | D | DL | L | UL,
    U | UR | R | D | L | UL,
    D,
    R | DR | D,
    R | DR | D | DL | L,
    D | DL | L,
    U | R,
    U | L,
    U | R | L,
    U | D | L,
    U | R | D | L | UL,
    U | R | D | DL | L,
    U | R | DR | D | DL | L,
    U | UR | R | DR | D | L,
    U | D,
    U | UR | R | DR | D,
    U | UR | R | DR | D | DL | L | UL,
    U | D | DL | L | UL,
    U | R | DR | D,
    R | D | DL | L,
    U | UR | R | D,
    R | DR | D | L,
    U | UR | R | D | DL | L | UL,
    U | UR | R | DR | D | L | UL,
    U | UR | R | D | DL | L,
    U | R | DR | D | L | UL,
    U,
    U | UR | R,
    U | UR | R | L | UL,
    U | L | UL,
    U | UR | R | L,
    U | D | L | UL,
    U | R | L | UL,
    U | D | DL | L,
    U | R | DR | D | DL | L | UL,
    U | UR | R | DR | D | DL | L,
    U | R | D | L,
]


def cut(glass, mask):
    """The glass texture with the borders of every joining side and corner
    cleared, the rest kept: the tile the face draws for that connection."""
    out = glass.copy()
    px = out.load()
    # The sides' lines, without their corner pixels.
    if mask & U:
        for x in range(1, 15):
            px[x, 0] = (0, 0, 0, 0)
    if mask & D:
        for x in range(1, 15):
            px[x, 15] = (0, 0, 0, 0)
    if mask & L:
        for y in range(1, 15):
            px[0, y] = (0, 0, 0, 0)
    if mask & R:
        for y in range(1, 15):
            px[15, y] = (0, 0, 0, 0)
    # The corners, each where its own bit says so.
    for (x, y, bit) in [(0, 0, UL), (15, 0, UR), (0, 15, DL), (15, 15, DR)]:
        if mask & bit:
            px[x, y] = (0, 0, 0, 0)
    return out


def main():
    ASSETS.mkdir(parents=True, exist_ok=True)
    CTM.mkdir(parents=True, exist_ok=True)
    glass = Image.open(GLASS).convert("RGBA")
    assert glass.size == (16, 16), glass.size
    for n, mask in enumerate(TEMPLATE):
        tile = cut(glass, mask)
        tile.save(ASSETS / f"{n}.png")
    (CTM / "glass.properties").write_text(
        "matchTiles=minecraft:glass\n"
        "method=ctm\n"
        "tiles=" + " ".join(f"horizon_qol:block/ctm/glass/{n}" for n in range(47)) + "\n"
    )
    print(f"{len(TEMPLATE)} tiles in {ASSETS}, properties in {CTM}")


if __name__ == "__main__":
    main()


def emit_tiles_rs():
    out = Path("src/connected_glass/tiles.rs")
    out.parent.mkdir(parents=True, exist_ok=True)
    lines = [
        "//! The connected-glass tiles, cut from vanilla's glass texture by",
        "//! `tools/connected_glass.py`. The Connected Glass module pushes them into",
        "//! the block atlas at `horizon_qol:block/ctm/glass/<n>` when it is on.",
        "",
        "pub const TILES: [&[u8]; 47] = [",
    ]
    for n in range(47):
        lines.append(f'    include_bytes!("../../assets/horizon_qol/ctm_glass/{n}.png"),')
    lines.append("];")
    lines.append("")
    out.write_text("\n".join(lines))
    print(out)


emit_tiles_rs()
