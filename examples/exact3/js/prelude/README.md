# js/prelude in Laser K

Admission is synchronous and stateless across sources.

| Rust item | K interface | Ownership |
|---|---|---|
| FORBIDDEN_GLOBALS | jp_global | K owns four ordered UTF-8 names in read-only storage. |
| check_forbidden_globals | jp_check | K owns app admission, grants, ordered finding selection and fault span. Caller lends scratch through retries, copies the name before releasing the report and discards unpublished bytes on trap. |

This is the target interface. See coverage.csv for the implemented scope.
Set RUST_TREE to the pinned Exact3 workspace and source the toolchain environment.
Run ./check.sh for evidence, ./check.sh k for K alone and ./check.sh bench for paired samples.

## Evidence

Local harness and private checks use 174 lines, generated replay
vectors use 68 and adapter sources use 34. The seven packages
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
