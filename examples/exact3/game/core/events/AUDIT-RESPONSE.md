# Audit response: game/core events

The audit is `AUDIT.md` in the lane (reviewer fable, 2026-12-15, laser
`3b5476346`, compiler `2f0700f0`), verdict VERIFIED WITH GAPS. This
response covers commits `b50ac5813` to the one that commits this
receipt. The check ran last on compiler `335a4d45` (Update 6, which
includes Update 4's `9d7587d8`), on `port/exact3` merged at `549c1a092`.
Every check named below runs inside `./check.sh`, which passed whole
in 45 minutes from a `git archive` of the crate; the receipt is
[evidence.json](evidence.json).

## F1. Four faults in contacts.lsrk passed every stage

| Fault | What now refuses it |
|---|---|
| M01 `<<33` to `<<32` (key order across players for views of 2^31 and above) | Rust SLOT vectors from `oracle/topics.rs` with keys of players 5 and 6 at the same view and slot and cross-player keys at view 0x8000_0000 (`test_gc_events_slot12` to `slot19` fail) |
| M10 owned flag read with `take` (no bool check) | Rust ANCHOR vectors with owned bytes 2 and 255, which Rust refuses as "a bool" (`test_gc_events_anchor34`, `anchor35`) |
| M11 `count==0` without `primary==0` | a Rust SLOT vector that releases the last slot while a primary anchor is held (`test_gc_events_slot26`) |
| M12 `13*primary` to `12*primary` | Rust SLOT vectors that admit with one and two primary anchors present (`test_gc_events_slot24` to `slot26`) |

Each was applied to a fresh copy and refused by the committed tests
(`scratch/whokills.py` in the lane applies one edit to a copy of the core and lists the failing tests). The auditor sampled; the rest came from running kmutate
on every possible fault of each of the 13 K files (below). Each
survivor got a vector or test, or one ledger line saying why the
changed program is the same program.

## F2. Rung 3 did not reach every claimed body

- advN2 (`capsule_input` returning without K): `oracle/queries.rs` now
  calls `development::capsule_input` in a `capsule` test whose CAPSULE
  lines the adapter run must reproduce (`oracle/adapter/compare.py`).
- advN3 (`Anchors::canonical` returning its input): the adapter's
  `canonical` builds the `DecodeError` from K's status and offset, with
  no Rust decode, and Rust's own `read`, `is_empty` and `write` go
  through it.
- For both, and for every other K entry the adapter claims,
  `oracle/adapter/skip.py` runs the Rust suites against a binding that
  returns early from one K function at a time. All 44 K entries the
  adapter calls were skipped in turn and each made some Rust test fail
  (`evidence.json` `bypass_symbols`). Entries named in `skip.py`, among
  them `gc_development_capsule_input` and (since the anchors became K
  rows, below) the six `gc_events_rows_*` exports, are required to be in
  that set, so a binding that stops calling one fails the check.

## F3. contacts.rs was claimed complete

The row is now `partial / 3`. Remaining in Rust: the `Anchors` struct
and its two Vecs between calls, re-encoding them for each call and
decoding K's output back into them. K validates, canonicalizes, looks
up and transitions the lists and supplies every refusal class and
offset; the `DecodeError` the caller sees is built from K's status.

## F4. Minor gaps in development.rs

- The wasm32 release refusal (`Fragment::delivery`, no text) now has an
  adapter branch under the same cfg. No stage builds the Rust crate for
  wasm32 release, so the branch is compiled by no check; the coverage
  note says so.
- Choosing the `Message` variant before calling K, the game's own Data
  decode of a selected command, and the overlay's two edits to
  dependency crates (the Writer scalar sink and the InputKind tags) are
  unchanged and stated in the coverage note and the README.

## F5. slot_anchor is linear per query

Not changed. K re-parses the lent bytes and scans them on each query.
Answers are equal; the cost is recorded in research.md as an open cost.

## The check's weak spots

- The wasm arm ran only `gc_input_admit`. It now also replays 119
  topic, capsule, anchor, trim and contact vectors and 1,800
  Rust snapshots (holding and contact cancellations).
- kmutate covered 5 files at 40 faults each. Every possible fault of all
  13 files was run: 3,388 faults, of which 3,270 were refused, 9 timed out and 109 survived (100 distinct ledger keys; kmutate repeats a key where the same edit fits twice on one line). The tables are in
  [oracle/mutations/full](oracle/mutations/full); the check requires
  each to match its current source line by line and its survivors to be
  exactly [the ledger](mutation-survivors.tsv). The 40-fault samples of
  all 13 files also run inside the check.

## New Rust references

The kmutate survivors showed which Rust behaviours no committed vector
fixed. Each was closed with Rust's answer, not a K expectation:

- `oracle/corpus.rs`: every truncation, one extra byte and per-byte
  replacements of 11 InputKind encodings, decoded by Rust in both slot
  modes (3,082 cases).
- `oracle/pending_corpus.rs`: the same edits of five pending checkpoints
  (held axes, queued axis and content, buffered presses, three contacts
  and anchors, a v3 checkpoint with held moves, a slotted checkpoint) and
  whole limit cases around 256 names per player. Each case records
  `Pending::read`, `write`, `hash_encode` and `validate`.
- `oracle/generated_admissions.rs`: seeded admissions through the
  recording wrapper with every fault, folded and live ticks, held moves
  the host keeps, pointer and contact bursts, and scripted fold ticks
  whose streams arrive in reverse key order. After each admission it
  records Rust's `holding`, `contact_cancellations` and held-move digest.
  Native and wasm replay all 2,823 admissions and 1,800
  snapshots; the small ones are committed as K tables for kmutate.

## A wrong answer found and fixed

With `ArrivalOrderedPresses` (fault 3), a name pressed again while still
buffered was found by binary search over press rows that this fault
leaves unsorted, so K kept two presses where Rust keeps one. The
generated trace showed it first (admission 974). The scripted re-press
sequence now in `generated_admissions.rs` failed on native before the
fix in `state.lsrk` (a linear scan, as Rust's `retain`) and passes on
native and wasm after it.

## Rules R9 to R13

- R9: `skip.py` above.
- R10: no serde in the adapter. Where the crate's Data derive still
  encodes or decodes for K, the row is partial (`input.rs`,
  `contacts.rs`).
- R11: `oracle/generated.rs` compares a million generated inputs per
  entry point (InputKind codec with slots, anchors, contact admit,
  pending, validate, inbound value, shape value, topic, select) with the
  pinned Rust, refusals and offsets included.
- R12: no trap where Rust answers in any run. Open: an input of 2^32
  bytes or more makes the generated ABI wrapper return `OverflowTrap`,
  which the adapter unwraps; Rust would answer. Recorded in BLOCKERS.
- R13: `STALE-BASE.tsv` lists nothing for game/core.

## check.sh from any checkout

`check.sh` takes `LASER`, `LASER_LEAN_CHECK`, `RUST_TREE`,
`CARGO_TARGET_DIR` and `LASER_CACHE_DIR` from the environment and names
no lane or absolute path. `./check.sh build` builds both targets with
`RUST_TREE` unset; every generated table is committed as K. From a `git archive` of the crate directory with `RUST_TREE` unset, `./check.sh build`
built both targets (Lean 881 approved, 558 residual sites per target) in 44 s.

## After the audit: contact anchors as K rows (2026-12-16)

- F3: Rust no longer re-encodes the anchor lists for K or decodes K's
  output back. Each anchor and held contact is a K record row
  (`GcEventsAnchorRow`, `GcEventsHeldRow`) in a Vec that `Anchors`
  lends. K reads, writes, finds, admits and prints the rows: the six
  `gc_events_rows_*` exports. What Rust still does, and the row's
  status, are in [coverage.csv](coverage.csv).
- F5: `slot_anchor` is a binary search over the lent rows
  (`gc_events_rows_find`), as in the original, not a scan of
  re-encoded bytes.
- The bypass check found one K entry no Rust suite reached,
  `gc_events_rows_primary` behind `Sim::contact_anchor`. The
  `held_anchor` query in `oracle/queries.rs` now reaches it.
- The whole check passed again on compiler 3214567e from a `git
  archive` of 98732bc8b6. The full kmutate tables now hold 3,790
  faults: 3,623 refused, 17 timed out and 150 survivors, on 138 ledger
  keys. `contacts.lsrk` was swept again in full (738 faults, 49
  survivors, each ledgered). All 48 adapter early returns were refused.
  `contacts.rs` is `complete / 3`.
