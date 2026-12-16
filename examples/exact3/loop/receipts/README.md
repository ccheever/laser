# exact-loop receipts

This group covers receipt.rs and receipt/history.rs. The interface below is
the target. See coverage.csv for the implemented subset. Names in the K
column have prefix `lo_receipts_` unless they start with Lo. The reference
contract is Exact3 LLP 1172.025 B1. Gate owns admission and publication after
a clean unchanged pass. No receipt job writes durable state.

| Rust item | K counterpart | State and lifetime |
|---|---|---|
| Key { hash, gate_version, command, tools, budget, inputs } | LoKey, key | Projection builds six consecutive lowercase SHA-256 strings. Caller owns their backing storage on success. |
| Key::inputs_changed, Key::differences | differences | Compare borrowed keys in field order, ignoring hash. No prior key means changed. |
| ToolDigests, changed_tools | ordered LoEntry pairs, changed_tools | Qualification lends sorted maps. Caller takes changed names in lexical order. |
| component, key_hash | component, key | K owns digest framing and field order. Scratch expires after the call. |
| Qualification { base, tree, keys, tools, processor_misses } | LoQualification | Gate holds the prior record and the JSON backing tables through integration. |
| qualification_path | qualification_path | Caller lends OS path bytes and revision and takes joined bytes. |
| rerun | rerun | Borrow qualification, select one command match or fall back by id. Caller takes the reason, optional key and changed tools. |
| Inputs, Inputs::load_with, load_control | LoInputs, listing, step | One invocation holds three listings and an object cache. Load on first control use. Release with the invocation. |
| Inputs::key, input_parts, reading | key, parts, reading | Projection owns sorted names, worktree/index values and checked link targets. Refusal publishes no key. |
| Inputs::changed_readers | changed_readers | K creates the control map in catalog order. Units borrows its words. |
| partial, declares_timing_input | partial, timing | Borrow paths. Timing matches exact declarations only. |
| Units::receipt_paths, Units::command_packages, cargo_packages | paths, packages, cargo | Catalog lends paths, closure and command text. K returns ordered indices or spans. |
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

The component harness has 235 lines including the benchmark. Adapter lines so far are zero.
