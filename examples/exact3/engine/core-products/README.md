# engine/core-products in Laser K

There are no public library items. The library is a crate description. Tests consume build artifacts directly.

| Rust item | K interface | Ownership |
|---|---|---|
| build::main and selection_cases::CASES | cp_variant, cp_fixture, cp_input, cp_edit | K owns fixture choice, replacements and plan edit requests. Host lends files and invokes Contract, plan and link services. |
| adapter_* and seed_adapter_* main | cp_product | K selects the link inputs, flags and overrides. |
| bare_hello::main, product::open, Fixed::measure | cp_step, cp_metric, cp_viewport | K advances the frame protocol and computes metrics. Engine owns mounted state and revision loans. |

This is the target interface. See coverage.csv for the implemented scope.
Set RUST_TREE to the pinned Exact3 workspace and source the toolchain environment.
Run ./check.sh for evidence, ./check.sh k for K alone and ./check.sh bench for paired samples.

## Evidence

Local harness and private checks use 217 lines, generated replay
vectors use 140 and adapter sources use 215. The seven packages
share 271 more lines in engine/core-products/oracle. These counts
exclude compiler bindings and vendored dependencies. None counts as ported
Rust. The runner takes LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE from the environment.
Builds use the pinned Rust toolchain, Python 3, Node and kmutate.
The ordinary check compares the oracle with committed vectors and fails
on differences. The authoring mode ./check.sh record regenerates those
vectors. See evidence.json for commands, Lean counts, test arms and sampled
mutations. Each oracle/seeds.tsv row also pairs a targeted change with
a witness. The three builds must accept the original and reject the
modified behavior. See mutations.json and research.md for details.

The pinned workspace has no dependent package. No rung 3 claim is made.
