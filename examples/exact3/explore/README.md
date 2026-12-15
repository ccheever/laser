# exact-explore

The interface below covers the public re-export in lib.rs. Status and evidence are in coverage.csv.

| Rust item (including fields) | K interface | Storage and publication |
|---|---|---|
| Law | Explore law codes in declaration order, RetiredOwner through SynchronousOrder | Immutable tags |
| Failure { law, detail, schedule } | explore_detail, result code, command prefix | Search owns the first failing prefix until export |
| Exploration { states, transitions, bound, failure } | Explore totals and result | Search charges each edge, publishes counts even on a merged or failing edge |
| alphabet | explore_alphabet | K writes the ordered command list from a borrowed observation |
| replay | explore_replay | K owns replay progress, settled press comparison, law selection and durable snapshot |
| shrink | explore_shrink | K owns candidate deletion and same-law retry |
| exhaustive | explore_exhaustive | K owns roots, exact state keys, breadth-first queue and frontier verification |
| random | explore_random | K owns xorshift64* state, visited set, history and final replay |
| main.rs binary | explore_cli | K owns options and verdict text. Host owns argv, file and process I/O |

The generic DoorSubject and its factory remain the caller's. They supply observations,
responses, records and state bytes on request. K must decide which calls to issue
and which results to publish. Unpublished scratch storage dies with the invocation.

## How to reproduce

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR`
to the compiler, checker and writable build locations. For full runs set
`RUST_TREE` to the pinned Exact3 tree. Use `CARGO_HOME` for the populated
offline registry if it is outside the default location. Keep Cargo, rustc,
Node and Python 3 on PATH. Set `K_PIN` or `LASER_PIN` to the compiler commit.
The check records the binary digest and calls `rustc --version` in the Rust
tree. It uses Cargo's artifact list, with release LTO disabled when the
standalone oracle links those libraries. Use separate target directories
for concurrent workspaces. They can otherwise invalidate each other's
artifacts while a test runs.

Run `./check.sh` to regenerate Rust results, compare the committed snapshot,
verify K with Lean, run all three test arms, reject mutations, run wasm32
and exercise the scratch adapters. The script writes
`$CARGO_TARGET_DIR/k/explore/evidence.json` and returns nonzero if a dependent
fails. The checkout stays unchanged. `./check.sh record` writes a candidate
vectors.txt beside the generated evidence and tests that candidate. Review
and copy a changed snapshot to oracle/vectors.txt before the normal run.
Publish the normal run's evidence.json in this directory after review.
`./check.sh k-only` uses the committed vectors with no Rust tree, verifies
the library and runs all three arms and wasm32. `./check.sh bench` reports
alternating timings plus combined and separate peak RSS.

The generated comparison installs the adapter in scratch and compares
it with stock Rust. For each generated binding, a second run makes that
binding return zero early. Every such run must fail. The main comparison
then checks one million seeded examples per input format. See research.md
for the domains and limits.

For the separate mutation sweep run `python3 oracle/audit_mutations.py`
from this directory with `kmutate` on PATH. It compiles a small driver
against this checkout's compiler crates, so the checkout must match the
compiler pin. The driver reads oracle/order and oracle/vectors.txt from
each disposable copy and evaluates every test with the checked Pilot.
The sweep uses seed 1 and at most 40 faults per implementation file.
It compares the results with oracle/kmutate.tsv.

The search adapter calls `explore_detail` to resolve an error. The diagnostic
table lives in errors.lsrk. The Rust oracle reads its own strings to produce
comparison vectors. No Rust file is needed to build the K library.

## Interface and ownership

The exported search controller is `explore_next`. Replay, exhaustive, random
and shrink are modes 0–3. K owns a relocatable arena and two scratch slices.
The host supplies zeroed storage, preserves the contents when growing and
drops it at completion. Word 0 points to the next reply, 1 is the continuation,
2–4 are fixture, seed and bound, 5–8 are states, edges, depth and failure,
9 is the mode and 10–11 describe the command prefix at word 128. Commands
are six words each. Offsets refer only to the current search. A failure
encodes the one-based Law in the hundreds and a detail selector below it.

K requests a subject slot and an ordered command range in words 12–14.
Requests 1 and 2 create posted or synchronous subjects and apply a raw prefix.
3 returns verdicts, 4 steps once, 5 observes, 6 reads records and trace,
7 reads state bytes, 8 observes with request text and 9 obtains a fixture
checkpoint. Codes 96–98 request more alphabet, model or arena space. The
adapter forwards these calls, packs typed values and keeps opaque DurableState
objects alive. K chooses the checkpoint prefix, validates persistence,
compares the resulting observations and decides every continuation. Rust
supplies the subject, model dependency values, original text representations
and closures. K uses vendored model code for fresh evaluation and parsing.

For the binary, `explore_cli` takes NUL-delimited arguments and returns file,
model, replay or test-process requests. The adapter returns bytes and status.
K validates the input, chooses the next call, accumulates totals, quotes JSON
and publishes the status. Both lib.rs tests remain Rust. The adapter removes
the unsafe-code lint in the scratch explorer library for generated bindings.
The model test build links those bindings as a separate rlib and keeps its lint.

## Size

The six K sources total 1,421 lines. Excluding snapshots and order files,
the adapter is 616 lines, local oracle, replay, probes and benchmark are 1,185 lines,
and model and CLI integration helpers are 109 lines. check.sh has 4 lines.
The shared check drivers run.py, portable.py, integrate.py, probes.py and
wasm.js total 334 lines. The mutation audit adds 58 Python and 29 Rust lines.
None of that scaffolding, generated bindings or vendor code counts as ported.
