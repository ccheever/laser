# engine/core-products in Laser K

There are no public library items. The library is a crate description. Tests consume build artifacts directly.

| Rust item | K interface | Ownership |
|---|---|---|
| build::main and selection_cases::CASES | cp_job, cp_catalogue, cp_variant, cp_fixture, cp_edit, cp_find, cp_bindings | K owns fixture choice, replacements and plan edit requests. Host lends files and invokes Contract, plan and link services. |
| adapter_* and seed_adapter_* main | cp_input, cp_product | K selects the link inputs, flags and overrides. |
| bare_hello::main, product::open, Fixed::measure | cp_step, CpReceipt, cp_resume, cp_metric, cp_viewport | K advances the frame protocol and computes metrics. Engine owns mounted state and revision loans. |

This is the target interface. See coverage.csv for the implemented scope.
Set RUST_TREE to the pinned Exact3 workspace and source the toolchain environment.
Run ./check.sh for evidence, ./check.sh k for K alone and ./check.sh bench for paired samples.

## Evidence

Local harness and private checks use 651 lines, generated replay
vectors use 414 and adapter sources use 238. The seven packages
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

## Product delivery

The closed catalogue in port.lsrk holds 65 borrowed UTF-8 quadruples.
cp_job takes a cursor and five output loans. The first seven requests
name source files. Subsequent requests alternate the original and edited
Contract text. The entry checks all five capacities before writing.
Rust opens files, projects typed Plan columns to the string and binding
operations, and calls the partial compiler, plan and link dependencies.

The product harness evaluates the original const arguments separately
from cp_product. K supplies the constants compiled into the adapted
examples. At run time cp_resume owns a six-word loan for the next step,
session, revision, generation, scroll node and lookup key. The engine
lends one completion at a time and keeps the live retirement closure.
See coverage.csv for the remaining generated Rust services.

In the build and example checks a changed K result must alter a file,
a directive or the executable outcome. The substitution pass
returns the stock build outputs or reference executable status after
the challenged K call. The check must reject each substitution. The Wasm harness also shortens each output loan separately.
