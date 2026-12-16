# apps/web-fixture/data/rust in Laser K

Letters has no state.

| Rust item | K interface | Ownership |
|---|---|---|
| Letters::query, count | wf_query | K validates source, arity and text tag, counts the requested UTF-16 unit and writes the number or error into caller storage. |
| export!(Letters, Letters) | logic/abi labi_export, labi_call, labi_publish | K owns export policy and dispatch. Foreign shell holds callback handles and output loans. |

This is the target interface. See coverage.csv for the implemented scope.
Set RUST_TREE to the pinned Exact3 workspace and source the toolchain environment.
Run ./check.sh for evidence, ./check.sh k for K alone and ./check.sh bench for paired samples.
