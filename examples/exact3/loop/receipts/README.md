# exact-loop receipts

This group covers receipt.rs and receipt/history.rs. The interface below is
the target. See coverage.csv for the implemented subset. Names in the K
column have prefix `lo_receipts_` unless they start with Lo. The reference
contract is Exact3 LLP 1172.025 B1. Gate owns admission and publication after
a clean unchanged pass. No receipt job writes durable state.

| Rust item | K counterpart | State and lifetime |
|---|---|---|
| Key { hash, gate_version, command, tools, budget, inputs } | LoKey, key | Projection builds six consecutive lowercase SHA-256 strings. Caller owns their backing storage on success. |
| Key::inputs_changed, Key::differences | rerun | Compare borrowed keys in field order, ignoring hash. No prior key means changed. |
| ToolDigests, changed_tools | ordered LoEntry pairs, changed_tools | Qualification lends sorted maps. Caller takes changed names in lexical order. |
| component, key_hash | component, key | K owns digest framing and field order. Scratch expires after the call. |
| Qualification { base, tree, keys, tools, processor_misses } | LoQualification | Gate holds the prior record and the JSON backing tables through integration. |
| qualification_path | qualification_path | Caller lends OS path bytes and revision and takes joined bytes. |
| rerun | rerun | Borrow qualification, select one command match or fall back by id. Caller takes the reason, optional key and changed tools. |
| Inputs, Inputs::load_with, load_control | LoInputs, listing, step | One invocation holds three listings and an object cache. Load on first control use. Release with the invocation. |
| Inputs::key, input_parts, reading | key, candidates, parts, projection | Projection owns sorted names, worktree/index values and checked link targets. Refusal publishes no key. |
| Inputs::changed_readers | plan, changed_readers, choose | K validates the shared catalog, requests differing readings, builds LoControlRow arenas and answers both selection queries. Gate lends the packed words and text unchanged. |
| partial, declares_timing_input | partial, reads | Borrow paths. Timing matches exact declarations only. |
| Units::receipt_paths, Units::command_packages, cargo_packages | paths, order, cargo | Catalog lends paths, closure and command text. K returns ordered indices or spans. |
| Units::declaration_rows, Units::reads | declarations, reads | Catalog lends copy signatures and parsed tables. Projection publishes matching rows and readings. |
| history, history::Cause { commit, path } | history.lsrk, LoCause | Matched spans stay alive through attribution. |
| History (Default), Change, History::load | empty list, history, step | History owns the sorted change map and first-parent matches. Missing paths become diagnostics. |
| History::causes | causes | Charge both projections per match and publish changed readings in path order. |

Follow ../PLAN.md for shared declarations and the step protocol. Use
`bash check.sh` with RUST_TREE at the pin and the compiler and output
variables from the port environment. The benchmark workload is a batch of
component digests of the fixture commands. Compare alternating optimized
Rust and K elapsed times with equal outputs and process peak RSS. Keep all
samples. This shared host run establishes a baseline only.

## Implemented boundary

K owns v21 framing, decimal budget, six digests, match selection,
difference masks and reason text, sorted changed tools and qualification
paths. It scans Cargo options and Git listings, classifies entries,
orders candidates and declarations, computes workspace flags, checks
targets and writes nested Debug strings. It builds the named controls
map and drives two history commands. The map comes from the published
unit_controls module. Its packed hit bits stay in K across both queries.
The scratch units overlay preserves the legacy walk's independent literal
fixture through oracle/adapter/walk.rs. No receipt-produced map goes
through that test-only conversion. K parses diff and log, resolves
first-parent causes and accounts for changed readings. See NOTES.md
for the progress protocol and the shared records still needed.

The Rust overlay retains the input BTreeMap, common OnceLock, parsed
TOML and lock graphs, resolves package metadata and renders projected
values. It executes Work, sets deadlines and holds resolved changes.
Rust still implements serde for Key, Qualification and Cause. No
receipt is published by K. The wrapper is a partial replacement.
The untouched source file remains available to the Rust source guard.
Only the joined fragments in order ship as the K group.

## Reproduction

Run `bash check.sh` in this directory with the lane environment and
RUST_TREE. This builds the native archive, bindings and Wasm, harvests
and compares the recorded answers, tests each Laser arm and Wasm, runs
the generators and fault controls, and compares the two Rust executions
by exact name. One suite uses the original library. The other loads a
temporary port.rs using the same test files. The test binaries live
under separate targets. Only the adapter fixture includes bypass hooks.
The check writes evidence before returning failure on extra failing cases.

Use `bash check.sh build` for Lean builds without Rust sources,
`bash check.sh vectors` for the differential checks, or
`bash check.sh bench` for seven pairs. The check stages compiler output
under CARGO_TARGET_DIR/receipts. Cached sweeps include the compiler pin,
all joined K, the replay program, vendored dependencies and driver files.
The sampled faults are a search for gaps. A full suite run can take
considerably longer than the build on a busy shared machine.

The ten production fragments contain 1,037 lines. Excluding generated
bindings and data, the oracle contains 1,442 lines of Python, JS and Rust
plus 683 lines under oracle/adapter. These are scaffolding. The replay
generator adds cases from oracle/private.in, oracle/boundaries.in,
oracle/named.in and the Rust selection cases in oracle/named.json.
Neither harness code nor vectors count toward ported source lines.
