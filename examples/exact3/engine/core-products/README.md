# engine/core-products in Laser K

There are no public library items. The library is a crate description. Tests consume build artifacts directly.

| Rust item | K interface | Ownership |
|---|---|---|
| build::main and selection_cases::CASES | cp_variant, cp_fixture | K owns fixture choice, replacements and plan edit requests. Host lends files and invokes Contract, plan and link services. |
| adapter_* and seed_adapter_* main | cp_product | K selects the link inputs, flags and overrides. |
| bare_hello::main, product::open, Fixed::measure | cp_step, cp_metric | K advances the frame protocol and computes metrics. Engine owns mounted state and revision loans. |

This is the target interface. See coverage.csv for the implemented scope.
Set RUST_TREE to the pinned Exact3 workspace and source the toolchain environment.
Run ./check.sh for evidence, ./check.sh k for K alone and ./check.sh bench for paired samples.
