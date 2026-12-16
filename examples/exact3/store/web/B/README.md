# Memtable rows

Group B covers the private module `store/web/src/rows.rs` and the two
Rust suites in coverage.csv. There are no externally public Rust items
in this module. The crate-visible interface and its private helpers follow.

| Rust | K counterpart | State and lifetime |
|---|---|---|
| BUFFER, LEAF, DELETE | SW_B_BUFFER, 256 slots per page, SW_NONE | Constants of the generation layout |
| CHECKSUMMED, COPIED, COMPARES, MOVES, CARRIED, Rows::count, work | sw_rows_count, slots 0 through 4 | Test observer holds cumulative u64 counters per generation |
| Handle, Default, Copy, Clone | four u32 words, sw_rows_handle, sw_rows_set, sw_rows_move | Generation owns page slots. Only live prefixes are readable |
| Rows, Default, buffers, capacity, open, room | SwRows and sw_rows_room with capacity, open index and requested capacity | Zeroed state. K chooses allocation and reuse of each buffer. The host lends the requested storage |
| Edit, key, edit | SwEdit and sw_rows_edit | Key and optional value borrow the handle's buffer. Tombstone and empty put differ |
| Place, leaves, handles, leaf, at | logical leaf and position, sw_rows_at | Two words per leaf give physical page and live count |
| apply, handle, entries, longest | sw_rows_apply, sw_rows_handle | K copies and publishes the edit length and historical totals |
| seek, get | sw_rows_seek, sw_rows_get | Caller holds a private search cursor and lends the requested key synchronously |
| link, insert | sw_rows_plan, sw_rows_link, sw_rows_split | K chooses pages, moves handles and returns prior value length and work |
| put_bytes, key_lengths, puts, max_key | sw_rows_put_bytes, sw_rows_puts, sw_rows_max_key | K counts live puts and trims the histogram. Superseded bytes live until generation drop |
| gather, gathered | sw_rows_gather | Six words per pending edit include its big-endian prefix |
| merged | sw_rows_merge | K discovers and merges rising runs. Scratch directory and second array live only through the merge |
| order | sw_rows_leaf_count, sw_rows_order, sw_rows_histogram | Publish unique handles and put totals after merging, then retire scratch |
| range, Edits, Iterator::Item, next, DoubleEndedIterator::next_back | sw_rows_bound, sw_rows_seek, sw_rows_next, SwEdit | Reader borrows a generation. Its exclusive back and inclusive front may meet once |
| seeded | split loss, stale tie, immediate insertion, extra copy and per-length allocation controls | Rust tests select the defect, production always supplies zero |

The ABI uses synchronous scalar and slice loans as the lead join does.
Rust must expose actual Vec buffers to the log and the allocation tests,
hold immutable iterator loans, satisfy K storage requests and release
the generation on drop. A refusal to extend a loan leaves the owner
responsible for retry or discard. No retained pointer crosses a call.
Keys and values are binary. The store validates key and batch limits
before reaching rows.

Run `./check.sh` with the port environment and RUST_TREE pointing at
the reference checkout. Run `./check.sh bench` for paired timings.
