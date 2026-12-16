# apps/web-fixture/data/rust in Laser K

Letters has no state.

| Rust item | K interface | Ownership |
|---|---|---|
| Letters::query, count | wf_query | K validates source, arity and text tag, counts the requested UTF-16 unit and writes the number or error into caller storage. |
| export!(Letters, Letters) | logic/abi labi_export, labi_call, labi_publish | K owns export policy and dispatch. Foreign shell holds callback handles and output loans. |

This is the target interface. See coverage.csv for the implemented scope.
Set RUST_TREE to the pinned Exact3 workspace and source the toolchain environment.
Run ./check.sh for evidence, ./check.sh k for K alone and ./check.sh bench for paired samples.

## Evidence

The macro exports exact_logic_abi and exact_logic_stateless (labi_export),
exact_logic_alloc and exact_logic_dealloc (labi_export plus foreign allocator),
exact_logic_create and exact_logic_destroy (foreign handles to Session),
exact_logic_call (labi_call), exact_logic_output and exact_logic_output_len
(labi_publish and labi_copy). The caller borrows output until replacement
or destruction. The codec and session belong to logic/abi. The check
builds separate reference and K-backed cdylibs.

Local harness and private checks use 285 lines, generated replay
vectors use 96 and adapter sources use 28. The seven packages
share 439 more lines in engine/core-products/oracle. These counts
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

## Verification controls

The native check finds K calls in the adapter sources. It changes one
result at a time after K returns and requires the comparison to notice.
The comparison harness also calls the original Rust implementation in
substitution mode. A substituted answer must lose its response to the
challenge. See the entries, refusals and substitutions in evidence.json.

The driver checks the newest published base snapshot by content. It
requires a complete version 2 laser test entry for the joined replay file.
The replay sweep key in sweep.json includes the compiler, the K source,
its linked inputs, the checks, vectors and the witness driver. Unchanged
inputs retain their measured sweep. Changed inputs use up to 40 mutations
with two workers, trying the Wasm replay before the three native arms.

The standalone check links the query with logic/abi in vendor/session.
The companion supplies another 1145 lines of Rust ABI scaffolding.
The loader compares the two C libraries in one process, including failed
requests and the output retained after each call. session_files records
the inputs to that build independently of the direct-query replay.
