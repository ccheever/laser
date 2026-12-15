# Store conformance

The two production files generate operations and coordinate a generic store
against a reference directory. The table defines the planned boundary.
See coverage.csv for what actually runs. The exported test helpers live
in Rust test files and stay with the tests.

| Rust interface | K counterpart | State and release |
|---|---|---|
| generate::Generator, new, pick, key_index, value, next | sc_init, sc_pick, sc_index, sc_value, sc_next | K advances SplitMix64 and owns the key pool and step layout in exclusive byte loans. The caller drops the loans after the last step. |
| Step::Commit, Get, Many, Range, Space, Maintain, Takeover | sc_next tags 1 through 7 | K publishes one step at a time. Borrowed keys expire before the next step. |
| drive, private drive_with_batch | sc_drive | K chooses operations and checks completions. The host supplies directory and batch interfaces and releases handles on failure. |
| drive_interleaved_many | sc_interleave | K schedules writes and checks snapshots. The supplied callback consumes the writer. |
| Difference { seed, step, operation, detail }, Display, Debug | sc_difference, sc_display | K selects failure and formats UTF-8 bytes. Caller owns the returned string and Rust Debug representation. |
| named_answers, same_epoch_answers | Rust tests/named/mod.rs | test owns handles and assertions |
| next::next_starts_at_one, next_fences_lower_open, next_is_exclusive, next_follows_ordinary_open, next_refuses_max | Rust tests/next/checks.rs | test owns lease probes and snapshots |
| next::write_row, read_row, two_call_next, split_creates_at_zero, files | Rust tests/next/checks.rs | test owns fixtures, callback and filesystem images |

Run ./check.sh in the lane. Use ./check.sh bench for paired release samples
of the generated schedule, checking identical encoded steps before timing.
