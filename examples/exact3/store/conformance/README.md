# Store conformance

The two production files generate operations and coordinate a generic store
against a reference directory. The table describes the implemented split.
See coverage.csv for what actually runs. The exported test helpers live
in Rust test files and stay with the tests.

| Rust interface | K counterpart | State and release |
|---|---|---|
| generate::Generator, new, pick, key_index, value, next | sc_init, sc_pick, sc_index, sc_value, sc_next | K advances SplitMix64 and owns the key pool and step layout in exclusive byte loans. The caller drops the loans after the last step. |
| Step::Commit, Get, Many, Range, Space, Maintain, Takeover | sc_next tags 1 through 7 | K publishes one step at a time. Borrowed keys expire before the next step. |
| drive, private drive_with_batch | sc_drive | K owns schedule progress, the reference registry, handovers, maintenance limits and scripted phases. Rust issues trait calls and gathers generic replies. |
| drive_interleaved_many | sc_interleave | K supplies the ordered keys and values. Rust invokes the consuming callback and compares generic answers. |
| Difference { seed, step, operation, detail }, Display, Debug | sc_difference, sc_display | K formats UTF-8 and truncates previews. Rust selects operation labels, renders Debug and owns the returned string. |
| named_answers, same_epoch_answers | Rust tests/named/mod.rs | test owns handles and assertions |
| next::next_starts_at_one, next_fences_lower_open, next_is_exclusive, next_follows_ordinary_open, next_refuses_max | Rust tests/next/checks.rs | test owns lease probes and snapshots |
| next::write_row, read_row, two_call_next, split_creates_at_zero, files | Rust tests/next/checks.rs | test owns fixtures, callback and filesystem images |

Run ./check.sh in the lane. Use ./check.sh bench for paired release samples
of the generated schedule, checking identical encoded steps before timing.

## Reproduction and limits

Source the lane environment and run `./check.sh` here. It builds the Rust
oracle and a separate scratch workspace, verifies the joined K library,
runs the differential and mutation tests and executes Rust integration
tests. The generated bindings are a private Cargo package in scratch.
`./check.sh bench` prints and saves raw timings and heap requests. This
is an experiment. The generic Rust API remains in place.

Only pass the pool from sc_init to sc_next. The 4,096-byte pool, one
state word and 112,000-byte output loan are private to the generator.
The first seven output bytes encode the tag, durability, two bound
kinds, limit, direction and visitor limit. A zero visitor limit means
unbounded. Keys and values use little-endian u32 lengths. An all-ones
value length means delete. A zero returned offset refuses a bad loan
before publication. Discard all work after an ABI trap.

The reference registry is local to one drive. Its two lease slots and
three 128 KiB buffers cover this generator only. K validates and sorts
the submitted entries, stages the merge and publishes on success.
The adapter supplies Rust trait values and retains control while a
visitor borrows a row. It still owns result collection, generic
comparison, the callback bodies and parts of the scripted checks.
The separate memory fixture uses explicit close and supports the
operations used by the named and next-writer tests only.

The Rust oracle and benchmark total 258 lines. The Rust adapters total
628 lines including 102 for the extra memory fixture. Another 49 lines
of Python splice the adapter into a scratch copy. Bootstrap, orchestration
and Wasm runner counts are separate from implementation. Neither the
scaffolding nor the unchanged vendor files count as translated source.

The file-host tests are split across packages. For all rows run this
check and `../sqlite/check.sh`. The latter runs the SQLite-backed
creation cuts, driver, exclusive schedules and inter-kind race. Each
crate's evidence.json records its own commands. A replayed row means
the production inputs of the Rust tests ran through the adapted path.
Test helpers, the other backends and control runs remain Rust.
