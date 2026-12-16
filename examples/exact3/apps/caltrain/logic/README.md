# apps/caltrain/logic in Laser K

The entire crate declares exports with two macros.

| Rust item | K interface | Ownership |
|---|---|---|
| export!(Caltrain, Caltrain) | logic/abi labi_export and apps/caltrain/data ct_query | K owns version, state policy, dispatch and schedule. Foreign caller owns live session handles. |
| export_draw!(Caltrain) | logic/abi labi_draw and apps/caltrain/data ct_draw | K emits ordered draw operations. Caller holds canvas. |

This is the target interface. See coverage.csv for the implemented scope.
Set RUST_TREE to the pinned Exact3 workspace and source the toolchain environment.
Run ./check.sh for evidence, ./check.sh k for K alone and ./check.sh bench for paired samples.
