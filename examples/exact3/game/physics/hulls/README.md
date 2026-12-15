# exact-game-physics-hulls in Laser K

| Rust API | K interface | Ownership |
|---|---|---|
| AddedHulls, ConvexHull3D::prism, PRISM_SIDES | hu_prism, HU_SIDES | K publishes ordered vertices and faces to the physics seal operation |
| ConvexHull3D::from_points | hu_build | K owns sorted input, normalized points, masks, outlines, used ordinals and work counts. Physics owns the final sealed object and its destructor |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, RUST_TREE, CARGO_TARGET_DIR
and LASER_CACHE_DIR set. The test overlay uses exact-game-cairn.
Run `./check.sh bench` for six alternating optimized pairs measuring cube hull
with matching checksums and process peak RSS. Compare medians descriptively.
See coverage.csv for implementation status. A trap discards unpublished work.
