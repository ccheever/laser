# android/hello in Laser K

Android-only JNI exports come from the session macro.

| Rust item | K interface | Ownership |
|---|---|---|
| android_jni!(links) | Android session JNI adapter | JVM and Android session own handles and generated linkage. |
| build::main | ah_watch, ah_missing, ah_step | K controls plan admission and Cargo requests. Host owns filesystem and environment. Plan and link services own decoded storage and generated code. |

This is the target interface. See coverage.csv for the implemented scope.
Set RUST_TREE to the pinned Exact3 workspace and source the toolchain environment.
Run ./check.sh for evidence, ./check.sh k for K alone and ./check.sh bench for paired samples.

Run ./check.sh live to repeat the build-script comparison on the real Core plans. The default check includes it.

## Evidence

Local harness and private checks use 197 lines, generated replay
vectors use 44 and adapter sources use 76. The seven packages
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
