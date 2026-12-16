# Expressions audit response

The second review confirmed dataset-format.rs, expr_script.rs and
number_rows.rs at rung 2. It reported no incorrect answers. Three
source files remain partial and three Rust test files are replayed.
[Coverage](coverage.csv) lists the retained Rust work.

## Round 2

| Finding | Change | Verification |
| --- | --- | --- |
| G1. A file hash alone reused results across compilers | [The sweep](oracle/audit.py) checks the compiler pin, seed, sample size, source, assembled K including imported modules, vendored files, vectors, scripts, focused probes and result bytes. It checks the source line for each reported change. | Run `./check.sh mutate`. A legacy record has no matching input manifest. Each invalid entry runs kmutate on a fresh copy with a development Wasm check first, then release Wasm with Lean for survivors. One worker seeds at most 40 faults per file. [Pins](mutation-pins.json) and [results](mutation-results.tsv) retain the measurements. |
| G2. Joined evidence described an older set of peers | Rebuilt on the integrated tree with lower, facts, sanitize, edits, active and expressions. This also includes the new K window and map functions. | The default check compares the original build inputs against the sweep assemblies and records both targets under `joined` in [evidence.json](evidence.json). The joined replay ran 184 paint tests and one lower test, with 7,068 approvals and 3,691 residual checks on each target. The Linux Wasm run made 3,547 calls. |
| G3. Empty helpers and text-only generated inputs | [The generator](oracle/generated.rs) requests real Parsed helper definitions from the reference plan. It creates all eight leaf kinds and adds zero, one or two option wrappers. It compares returned bytes, omission and rejection with Rust. | The check asserts coverage and records measured nonempty helper calls, the leaf-by-depth matrix and actual wire tag counts under `rung2.generated`. One million scripts carried helpers and one million dataset values covered all eight tags. The fixed vectors still cover empty helpers. |
| G4. Stale num copy | The previous response overstated the peer checks. I reproduced the new guard's failure on the missing NumAction record, then refreshed the file. | [The join](oracle/join.py) checks six base files against the newest snapshot, 15 complete peer files against num, engine/stdlib and plan, and the parser and display selections against checked stdlib and num sources. The check records the hashes under `rung1`. |

## Boundary observations

The Rust harness now records script insertion results and catches the
reference panic for a short or split prefix. It records flattened outer
reads from Scope, including the shift equal to frame count. It obtains
policy limits and resource masks from the Rust tables and decoder.
The same [vectors](oracle/vectors.tsv) drive K and Wasm. Separate K
tests cover malformed ABI inputs with no Rust representation.

The 21 insertion and outer-read tests passed on the unchanged source.
Dropping the prefix validation (N4) failed one insertion case. Refusing
the equal shift (N8) failed six outer-read cases. Both changes failed
on optimized native, ASan/UBSan and Pilot. The earlier R1, R2, R3 and
N9 limits now have Rust-derived answers. R4 remains equivalent because
neither fixed anchor overlaps itself.

The three complete adapters send long fields through bounded UTF-8
windows. [K](chunk.lsrk) decides which script field comes next and
how many bytes it consumed, preserves unfinished hooks for the next
window and tracks matches across windows. Dataset text checks each
window for NUL. A refusal discards the accumulated output. The common
buffer growth helper caps the last allocation at the ABI limit.
[Native controls](oracle/probes.rs) force 48-byte windows and inputs
larger than the normal 1 MiB window. The Wasm probe tries each hook
split. A single 4 GiB allocation was not tested.

## Earlier findings and remaining work

* F1 and F2 are covered by G4 and G2.
* F3's three named mutations were rejected in the first repair. The
  second audit confirmed all three. The new harvest replaces the
  hand-coded reference answers for those cases.
* F4 now covers all 45 group exports and two provider calls. Each
  deliberate skip must print its own marker and fail a reference
  assertion. The unmodified control must pass first.
* F5 selects the Rust toolchain linker ahead of the system linker.
  The reviewer confirmed this on macOS. My rerun used Linux.
* F6 records the actual invocation, measured case counts, component
  exits and repository gate in the default check.

The adapter now calls K to select outer read edges, classify printer
instructions and emit stepped page calls. K also decodes, deduplicates
and sorts ordinary dataset maps. Rust retains general expression
lowering, action transactions, constant call evaluation, ordinary
field admission and paint effects, layout and snapshot publication.
[Notes for the lead](NOTES.md) specify the remaining interfaces.
