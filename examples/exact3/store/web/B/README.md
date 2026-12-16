# Memtable rows

Group B covers the private module `store/web/src/rows.rs` and the two
Rust suites in coverage.csv. There are no externally public Rust items
in this module. The crate-visible interface and its private helpers follow.

| Rust | K counterpart | State and lifetime |
|---|---|---|
| BUFFER, LEAF, DELETE | SW_B_BUFFER, 256 slots per page, SW_NONE | Constants of the generation layout |
| CHECKSUMMED, COPIED, COMPARES, MOVES, CARRIED, Rows::count, work | sw_rows_count, sw_rows_work, slots 0 through 4 | Test observer holds cumulative u64 counters per generation |
| Handle, Default, Copy, Clone | four u32 words, sw_rows_handle, sw_rows_set, sw_rows_move | Generation owns page slots. Only live prefixes are readable |
| Rows, Default, buffers, capacity, open, room | SwRows and sw_rows_room with capacity, open index and requested capacity | Zeroed state. K chooses allocation and reuse of each buffer. The host lends the requested storage |
| Edit, key, edit | SwEdit, sw_rows_edit, sw_rows_view | Key and optional value borrow the handle's buffer. Tombstone and empty put differ |
| Place, leaves, handles, leaf, at | logical leaf and position, sw_rows_at | Two words per leaf give physical page and live count |
| apply, handle, entries, longest | sw_rows_narrow, sw_rows_size, sw_rows_apply, sw_rows_handle | K copies and publishes the edit length and historical totals |
| seek, get | sw_rows_seek, sw_rows_get | Caller holds a private search cursor and lends the requested key synchronously |
| link, insert | sw_rows_plan, sw_rows_link, sw_rows_split | K chooses pages, moves handles and returns prior value length and work |
| put_bytes, key_lengths, puts, max_key | sw_rows_put_bytes, sw_rows_puts, sw_rows_max_key | K counts live puts and trims the histogram. Superseded bytes live until generation drop |
| gather, gathered | sw_rows_replay, sw_rows_gather, sw_rows_stage | Six words per pending edit include its big-endian prefix |
| merged | sw_rows_merge | K discovers and merges rising runs. Scratch directory and second array live only through the merge |
| order | sw_rows_leaf_count, sw_rows_order, sw_b_order, sw_rows_histogram | Append the merged batch on fresh pages, add its puts and retire scratch |
| range, Edits, Iterator::Item, next, DoubleEndedIterator::next_back | sw_rows_bound, sw_rows_seek, sw_rows_next, SwEdit | Reader borrows a generation. Its exclusive back and inclusive front may meet once |
| seeded | split loss, stale tie, immediate insertion, extra copy and per-length allocation controls | Rust tests select the defect, production always supplies zero |

The ABI uses synchronous scalar and slice loans as the lead join does.
Rust must expose actual Vec buffers to the log and the allocation tests,
hold immutable iterator loans, satisfy K storage requests and release
the generation on drop. A refusal to extend a loan leaves the owner
responsible for retry or discard. No retained pointer crosses a call.
Keys and values are binary. The store validates key and batch limits
before reaching rows.

Ordering appends to the directory in page order. A previous partial
page stays padded. The three-word stats loan carries the previous put
bytes, histogram length and page count into `sw_rows_order`. It returns
total put bytes, required histogram length and moves for this batch.
A zeroed loan is the first batch. On an empty second order all prior
handles, leaves, bytes and counts remain available. This matches the
private Rust operation, including its lack of a global re-sort across
calls. The store log calls order once after gathering.

## Reproduction

Run `./check.sh` with the port environment and `RUST_TREE` pointing
at the reference checkout. The command builds the lead's providers in
order through B, then verifies each target, regenerates the vectors,
runs Laser and WebAssembly, and tests a rows-only overlay in
`$CARGO_TARGET_DIR/rows-check/workspace`. All build products, including
`$CARGO_TARGET_DIR/rows-check/evidence.json`, stay outside the source
tree. Use `./check.sh k-only` without a Rust checkout to test and
verify the committed K directly. `./check.sh sweep` checks the sampled
and directed fault reports without Rust. Both commands that check
faults rerun them when their inputs change. The recorded hashes cover
the compiler pin, all joined sources, replay, vectors and runners.
Directed faults also depend on mutations.tsv. The development Wasm
replay runs first and only surviving variants need the release build.
The full check always runs the native adapter bypasses.
Each generated row export is first replaced with a default and then with
a transcript of the results and edited loans from the Rust agreement
test. The second control must reach the final missing-call assertion
after every result comparison succeeds. Only a successful foreign call
records a visit. The isolated test wrappers live in scratch.

`./check.sh bench` prints raw paired samples for the Indexed replay
described in research.md. Run from a clean checkout with the same
Rust and Laser tools as the check.

## Reading the evidence

The 39 generated K cases exercise the Rust generator, replay shapes,
split boundaries, byte order, prefix collisions, work and storage.
Eleven private K tests exercise loan refusal, state transitions and
retry. The full 8,000-edit stream, the 5,000-edit replay prefix,
all three log shapes at both sizes and the hourly table run through
the native overlay. The original Rust tests compare with their models.
`oracle/answers.txt` records their deterministic output, including
seeded refusals. The comparison excludes elapsed-time lines only.
The native differential adds two order regressions and ascending and
descending tables that grow past 256 slots, receive a second replay
and are deleted. It also checks one million generated tables per
overflow setting. See [the audit response](AUDIT-RESPONSE.md).

The library comprises rows.lsrk and order.lsrk. The API byte helpers,
frozen records and group A come from the parent join. No additional
dependency fork is needed. The Rust executable and K test drivers are
scaffolding excluded from coverage.

| Scaffolding | Lines |
|---|---:|
| Rust vector harness, main.rs and memtable.rs | 354 |
| Rust timing harness, bench.rs | 89 |
| Forwarding adapter, adapter/rows.rs | 330 |
| Link glue and bypass probe, adapter/build.rs and control.rs | 90 |
| Rust differential and panic tests, adapter/generated.rs | 314 |
| K replay helpers and loan tests | 489 |
| Generated K vectors | 641 |
| Python check, integration, controls and mutation runners | 488 |
| Bash entry point and JavaScript Wasm runner | 30 |

Coverage uses newline counts from the pinned files. The check compares
the table with the assigned paths and reports SHA-256 for each file.
See [NOTES.md](NOTES.md) for the parent inventory change.
