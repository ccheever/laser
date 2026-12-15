# Forma checked edits

Run `./check.sh` with the environment in ../PLAN.md. See [coverage.csv](coverage.csv)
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
| EditNames::resolve | forma_edit_resolve | Borrows the index. Returns a row or ordered ambiguity diagnostics. |
| Declaration, Declaration.name | FormaDeclaration, FormaAt | The session retains authored spelling and location. Clones own their data. |
| Declaration::is_dial, Declaration::set | forma_edit_is_dial, forma_edit_declare | Dial tag and range select a write or refusal. The new operation owns its strings. |
| valid, stepped, stepped_all | forma_edit_valid, forma_edit_step, forma_edit_batch | A private job validates fields and stages unchecked writes for import. |
| token_index, role_key, added_lines, meta_word | forma_edit_lookup, forma_edit_role, forma_edit_add_lines, forma_edit_meta | The job owns scratch indices and emitted text. |

A refusal discards all unpublished changes. The caller retains the input
and prior publications. A short loan can be retried with fresh storage.
A trap discards the job with unknown charge. The adapter owns only Rust
representations and calls to sibling providers. No edit owns a file handle.

The benchmark workload is role lookup across exact, bare, prefixed,
mixed-case and absent spellings. Compare elapsed nanoseconds for the
same number of lookups and equal checksums in optimized executables.
Record peak process RSS and repeated Rust controls. No shipping switch.

## Checks

From this directory run `./check.sh` to verify the joined library,
regenerate and compare stock answers, run three-arm replay and named
faults, execute Wasm in Node, and run both Rust suites before and
after substitution. This writes [evidence.json](evidence.json).
The stronger full-width dependent tests run separately with ignored
tests enabled. The run uses the lead's locked two-member workspace
projection. All Cargo commands run offline.

Use `./check.sh audit` for the independent kmutate sample,
`./check.sh test` for focused three-arm replay and `./check.sh bench`
for [paired measurements](baseline.json). Only `./check.sh harvest`
replaces the reference vectors. Run the commands sequentially because
the benchmark, harvest and suite runner share staging directories.
The production source can also be assembled from the forma directory
with `python3 oracle/production.py edit` without a Rust tree.

## Scaffolding

The Rust adapter has 397 lines. Another 191 lines serialize the shared
operation packet for both adapter and oracle. The Rust harvest and role
probes have 631 lines, with 57 more for timing. The K replay harness
has 280 lines. The Python drivers have 298 lines and the shell launcher
has 18. These counts exclude the lead's shared build machinery,
the sibling projection codecs, generated bindings, generated test
wrappers and copies of stock tests. None count as ported source.

Rust owns caller types, the public API, scratch loans, synchronous
dispatch of provider requests and conversion of published bytes to
owned strings and vectors. K owns edit decisions, arena growth and
lifetime, indices, line splices, reverse ordering, retry decisions,
diagnostics and rename equivalence. The check uses whichever sibling
providers are present at build time. The Rust reference remains intact.
