# apple/image-reports in Laser K

The single C entry delegates to the image companion.

| Rust item | K interface | Ownership |
|---|---|---|
| exact_images_scrolled | ir_scrolled, apple/images aim_scroll_step and aim_scroll_finish | Caller owns live exclusive image and target. Images owns validation, queued observations and engine dispatch. Forwarding retains nothing. |

This is the target interface. See coverage.csv for the implemented scope.
Set RUST_TREE to the pinned Exact3 workspace and source the toolchain environment.
Run ./check.sh for evidence, ./check.sh k for K alone and ./check.sh bench for paired samples.
