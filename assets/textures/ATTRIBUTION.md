# Texture attribution

Grain of the paper and of the folder's card, embedded in the game
(`crates/bf-ui-kit/src/texture.rs`). Both are baked by
[tools/textures/bake.py](../../tools/textures/bake.py) from materials of
[ambientCG](https://ambientcg.com), released under
[CC0 1.0](https://docs.ambientcg.com/license/): no credit is required, given here all the same.

| Material | Address | Licence | Used in |
|---|---|---|---|
| Paper001 | https://ambientcg.com/view?id=Paper001 | CC0 1.0 | `paper.png`, the grain of sheets and slips |
| Paper003 | https://ambientcg.com/view?id=Paper003 | CC0 1.0 | `paper.png` and `card.png`, the soft folds |
| Paper006 | https://ambientcg.com/view?id=Paper006 | CC0 1.0 | `card.png`, the fibres of the manila card |

Each is a grey tile of 512 × 512 that repeats without a seam. Grey 128 leaves the colour under it
as it is; darker and lighter greys shade it.
