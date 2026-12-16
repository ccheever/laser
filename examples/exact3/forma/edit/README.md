# Forma checked edits

Run `./check.sh` with `LASER`, `LASER_LEAN_CHECK`, `CARGO_TARGET_DIR`,
`LASER_CACHE_DIR` and `RUST_TREE` (or `EXACT3_BASE`) set, as
`$KPORT/env.sh` sets them. See [coverage.csv](coverage.csv)
for the seven assigned rows and [NOTES.md](NOTES.md) for the packet layout.

| Rust surface | K counterpart | Owner and lifetime |
| --- | --- | --- |
| WhenLine | FormaWhenLine | Operation packet owns conditions, value and optional comment. |
| Op | FormaOp | Caller lends immutable rows, strings and lists through the job. |
| Op::SetDial, SetToken, UnsetTokenWhen | forma_edit_default, forma_edit_set | Document owns its line index and staged replacements. |
| Op::AddToken, RemoveToken | forma_edit_tokens, forma_edit_remove | Document owns insertion point, indents and removed lines. |
| Op::RenameToken | forma_edit_rename | Document stages names and pair lists. Folding supplies two typed value projections for verification. |
| Op::SetParam, UnsetParam | forma_edit_params | Document owns respelling, block creation and removal. |
| Op::AddAxis, AddAxisValue, RemoveAxisValue | forma_edit_axis | Document owns ordered axis lines. |
| Op::Restore | forma_edit_restore | Undo owns splice and end-of-file state. |
| Edited, Edited.text, Edited.inverse | FormaEdited, forma_edit_publish | One result owns the new bytes and reversed preimages. |
| apply, apply_all, apply_all_with | forma_apply_all_with | One job owns the sequence, checks and publication. Single and default calls borrow a one-row list or empty params. |
| undo | forma_undo | A fresh job accepts only restores and produces its own inverse. |
| EditNames, EditNames::parse | FormaEditNames, forma_edit_names | A lookup session retains grammar rows and the role, token and dial indices. |
| EditNames::resolve | forma_edit_resolve; forma_edit_resolve_part, forma_edit_resolve_done for a name longer than one part | Borrows the index. Returns a row or ordered ambiguity diagnostics, of which K keeps the first 1024 bytes and counts the rest. A name of any length reaches K in parts; the caller lends per-row match flags. |
| Declaration, Declaration.name | FormaDeclaration, FormaAt | The session retains authored spelling and location. Clones own their data. |
| Declaration::is_dial, Declaration::set | forma_edit_is_dial, forma_edit_declare | Dial tag and range select a write or refusal. The new operation owns its strings. |
| valid, stepped, stepped_all | forma_edit_valid, forma_edit_step, forma_edit_batch | A private job validates fields and stages unchecked writes for import. |
| token_index, role_key | forma_edit_role_part, forma_edit_role_done, forma_edit_lookup_part, forma_edit_lookup_done (forma_edit_role and forma_edit_lookup inside jobs) | The name reaches K in parts of at most one slice; the caller lends one match byte per role and per token. A refusal quotes the name's first 1024 bytes and its full length. |
| meta_word | forma_edit_meta_bare, forma_edit_meta_piece (forma_edit_meta inside jobs) | K decides bare or quoted over every part and writes each piece; the adapter appends the pieces. |
| added_lines | forma_edit_add_lines | The job owns scratch indices and emitted text. |

A refusal discards all unpublished changes. The caller retains the input
and prior publications. A short loan can be retried with fresh storage.
A trap discards the job with unknown charge. The adapter owns only Rust
representations and calls to sibling providers. No edit owns a file handle.

The benchmark workload is role lookup across exact, bare, prefixed,
mixed-case and absent spellings. Compare elapsed nanoseconds for the
same number of lookups and equal checksums in optimized executables.
Record peak process RSS and repeated Rust controls. No shipping switch.

## Checks

From any checkout, `edit/check.sh` (no argument) verifies the joined
library with Lean for native64 and wasm32, regenerates the stock
answers and compares them, replays every vector on the three `laser
test` arms (optimized native, ASan plus UBSan with forced checks,
Pilot), reruns the named faults, executes the Wasm build in Node, runs
the crate's and one dependent's Rust suites before and after the edit
bodies are bypassed, and drives one million generated comparisons per
probe entry through the adapter. It writes [evidence.json](evidence.json)
only when every stage passed. It needs no lane path: tools and trees
come from the variables above, scratch goes under `CARGO_TARGET_DIR`,
and no tracked file is rewritten in place. On macOS it keeps the first
`clang` whose `-fuse-ld=lld` sanitizer link runs and otherwise uses
the Xcode clang with the system linker; Linux is unchanged.

`edit/check.sh compile` assembles and verifies the K with no Rust tree
present. `edit/check.sh test` is the three-arm replay alone,
`edit/check.sh audit` the kmutate sample of every implementation file
(see [mutation-survivors.tsv](mutation-survivors.tsv)), `edit/check.sh
probe N` the adapter probe with N comparisons per entry and
`edit/check.sh bench` the [paired measurements](baseline.json). Only
`edit/check.sh harvest` replaces the reference vectors. Run them one
at a time: they share staging directories under `CARGO_TARGET_DIR`.

## Fields and documents of 2^32 bytes or more

A K slice holds at most 2^32 - 1 bytes. A name or value of any length
reaches `role_key`, `token_index`, `EditNames::resolve`,
`Declaration::set` and `meta_word` in parts (see `wide.lsrk`), and the
check compares each with Rust on a field past 2^32 bytes. Scratch
loans are capped at one slice and grow on status 2. An operation list,
a source or a result that does not fit one slice is still refused
with `the edit exceeds the 32-bit storage limit` where Rust answers:
that is the remainder `coverage.csv` names on `edit.rs`.

## Scaffolding

The Rust adapter has 506 lines (oracle/adapter). Another 199 lines
serialize the shared operation packet for both adapter and oracle. The
Rust harvest, guard vectors, generated-input probe, poison layer and
role probes have 2,244 lines (harvest.rs 579, guards.rs 997,
generated.rs 509, poison.rs 103, roles.rs 56), with 57 more for timing.
The K replay harness has 844 lines. The Python drivers have 651 lines
and the shell launcher has 35. These counts (`wc -l`) exclude the
lead's shared build machinery, the sibling projection codecs,
generated bindings, generated test wrappers and copies of stock tests.
None count as ported source.

Rust owns caller types, the public API, scratch loans, synchronous
dispatch of provider requests and conversion of published bytes to
owned strings and vectors. K owns edit decisions, arena growth and
lifetime, indices, line splices, reverse ordering, retry decisions,
diagnostics and rename equivalence. The check uses whichever sibling
providers are present at build time. The Rust reference remains intact.
