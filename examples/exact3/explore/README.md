# exact-explore

The interface below covers the public re-export in lib.rs. Status and evidence are in coverage.csv.

| Rust item (including fields) | K interface | Storage and publication |
|---|---|---|
| Law | Explore law codes in declaration order, RetiredOwner through SynchronousOrder | Immutable tags |
| Failure { law, detail, schedule } | Explore result code, detail table, command prefix | Search owns the first failing prefix until export |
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

Source lane-env.sh in the lane shell. Run `./check.sh` here with the pinned
compiler and workspace, Node, llvm-ar and Cargo's cached dependencies.
`./check.sh record` replaces the snapshot. Normal mode compares it byte for
byte. `./check.sh bench` prints paired alphabet timings and combined and separate peak RSS.
The full check writes evidence.json and exits nonzero for failed suites,
including the stock-reproducible failures in the engine census.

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

The five K sources total 1,395 lines. Excluding snapshots and order files,
the adapter is 622 lines, local oracle, replay and benchmark are 501 lines,
and model and CLI integration helpers are 76 lines. check.sh has 11 lines.
Shared by both ports, run.py, integrate.py and wasm.js total 184 lines.
None of that scaffolding, generated bindings or vendor code counts as ported.
