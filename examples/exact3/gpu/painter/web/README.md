# gpu/painter/web in Laser K

The module owns a temporary driver per call. A turn releases held replies only on return. K checks poll and submission counts and the replay, pending and trim laws. The differential oracle supplies actual rendering and validation. The K driver specializes to stripes.

## Interface

| Rust item | K counterpart or boundary | State and effects |
|---|---|---|
| painter_steps | painter_steps, gpw_drive, gpw_law | K owns turn accounting and progress limits. The painter owns the replay, resources and frame. |
| waits | gpw_setup | K supplies the row count only. Rust checks absence of inherent blocking methods at Wasm compile time. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.
