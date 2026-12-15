# State group audit response

The independent review confirmed all four source rows at rung 2. It
found two mutations the previous suite accepted. Both clean K results
already agreed with Rust. The new cases use the original engine in
`oracle/harvest.rs` and compare with K through `oracle/vectors.py`.
The replay gate requires a failed K test for each targeted mutation.
A compiler error alone cannot satisfy that check. With compiler
335a4d45 the full differential passed all 340 tests per mode and
rejected all 31 targeted faults, including both changes below.

## F1. Full queue clock floor

The harness queues arrivals 1 through 15 or 16 ms, reads the floor and
posts again. It records the floor bits, verdict and resulting queue
length. With 16 entries, posts at 8 and 15 ms must return `AppRefused`.
At 16 and 17 ms they must return `QueueFull`. With 15 entries, 8 ms is
stale and 15 ms fills the last slot. The six `queue_floor` observations
distinguish the time test from the capacity test. The seeded change
from `n>CE_STATE_QUEUE` to `n>=CE_STATE_QUEUE` loses the 16 ms floor.

## F2. Carriage return in a Debug name

The original `NonFiniteValue` refusal now supplies the name `"a\rb"`
without an action prefix. The expected bytes include backslash and
lowercase r in place of CR. Separate cases cover NUL, tab, newline,
double quote, backslash, plain x, U+000C and U+000E. The replay compares
the whole message. The targeted mutation removes the `c==13` branch.
The exhaustive Unicode interval test covers a different path.

## Additional limits and checks

* A new Rust observation at list depth 65 exposed a journal mismatch.
  The original K writer failed `test_ce_state_journal_18` in all three
  native modes, leaving 45 of 46 passing. With a growable K arena of
  sibling counts, all 46 passed. A 47th test now covers every short output capacity
  for a nested list and the exact fit. Depth 64 remains a control. The journal
  still uses the shared evaluator's atom and number writers.
* The first journal mutation run accepted `js: true` in the atom
  writer. This changes small and large decimals into exponential
  notation. The fixed test now replays samples 80903, 4283, 16843
  and 12703 from the Rust stream at decimal exponents −7, −6, 20
  and 21. The targeted fault repeats the exact mode switch.
  The repeat run rejected 39 journal faults. The only survivor
  rejects an empty value at the range check instead of at validation,
  before copying the name in either case. The other three modules
  rejected all 120 faults. No mutation timed out.
* `oracle/generated.rs` exercises Debug strings and the decimal
  navigation-key parser against Rust. `oracle/value_stream.rs` emits
  nested values and the pinned evaluator's untyped output in scratch.
  Both the single and batch journal writers are checked against those
  same bytes. The checks include invalid UTF-8, all 256 lone tag bytes,
  adjacent IDs, u64 limits, nested containers and short output buffers.
  No adapter type uses a serde serialization or deserialization derive.
* `oracle/adapter/skip.py` recompiles the scratch adapter with selectable
  early returns. The clean adapter reproduced all 311 observations in the fixed
  engine vector file. Each selected method must log its bypass and
  change the output or fail the test. All 25 were caught. Cargo identifies the test binary
  via its JSON artifacts. This diagnostic leaves the original suites
  and the rung 3 decision unchanged.

## Other observations

* **O1.** On exhausted clock identities K returns the reserved zero
  handle. The arm transition rejects it and the adapter asserts, as
  the Rust lease would. A fabricated overflowing turn count can trap
  in K while optimized Rust wraps. No valid engine history in these
  tests can reach either limit. No parity is claimed for such states.
* **O2.** The caller lends output buffers, handles and queue storage.
  The ABI uses u32 lengths. Short buffers require a retry or a refusal
  before publishing a row. The journal adapter doubles its output loan
  on a space refusal. K owns the transient container stack. Host clock
  calls, event objects and external session data remain with their
  owners. See the row notes in `coverage.csv`.
* **O3.** The obsolete text copy was replaced with base snapshot 006.
  The check verifies all 14 vendored base files before assembly.
  Generated Unicode intervals and reachable K dependencies are committed.
  The K build does not read a Rust checkout.
* **O4.** The lead's ledger no longer repeats these paths. The old
  warning was removed from `NOTES.md`. Only this group's coverage file
  counts the 1,434 assigned lines.

See [the run report](REPORT.md) for observed counts and the stock and
adapter contract failures, [evidence](evidence.json) for commands and
pins,
and [the mutation ledger](oracle/mutations.tsv) for individual
faults. Equivalent changes are listed in [the survivor table](mutation-survivors.tsv).
