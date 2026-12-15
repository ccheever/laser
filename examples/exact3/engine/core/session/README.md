# Session: turn gates, documents and windows

Run `./session/check.sh` from the core directory with the environment in
the [crate README](../README.md). `./session/check.sh vectors` stops after
the Rust harvest, `test` after the seeded mutations, `mutate` runs
`kmutate` over `turn.lsrk` and `window.lsrk`. Only a full run writes
`evidence.json`.

The group covers `src/lib.rs`, `src/document.rs`, `src/stepped.rs`,
`src/window.rs`, `tests/slot_identity.rs`, `tests/txn_refusal.rs` with its
support, and `tests/release_observation/check.rs`.

## What K owns

`turn.lsrk`, the turn's verdicts in `CoreSession::run`, `run_open`,
`prepare` and their stepped twins in `stepped.rs`:

- A turn's admission. A writer already open is busy, a document open is
  the wrong phase, an epoch that would overflow is exhaustion, in that
  order. Otherwise the turn publishes at the next epoch.
- Whether a turn's new effects fit beside the held ones under the session's
  limit, the sum's overflow included.
- How a removed row retires: quarantined while a reader can still see it,
  recycled otherwise.
- What a refused completion becomes: a door's verdict is a stale scope,
  anything else exhaustion.
- A document's entry (`document.rs`): at the top, or nested directly under
  the open one.
- Which refused binding reads are no value rather than the turn's verdict
  (a division by zero, a read out of bounds, an overflow).

`window.lsrk`, the logical list's window (`window.rs`):

- The state, ten words: the list's length, the visible range, the receipt
  version and each request kind's queue head and tail.
- Each kind's request queue, a ring of (start, end) pairs addressed by
  sequence number. K checks the range and the sequence's overflow, and
  refuses a full ring so that the host grows it.
- The members, a ring of packed slots over the visible range.
- The range differences.
- Each seek's plan: the first row both ranges keep, the member arrivals are
  placed before (or the window's end), the next version, and the stale and
  exhausted refusals.
- Departures, which take a member out of the ring and refuse a missing
  one; arrivals; and the settle.

| Rust | K |
|---|---|
| `run`, `run_async`, `prepare` gates | `core_turn_admit`, `core_turn_effects`, `core_turn_retire`, `core_turn_finish_fault` |
| `document::enter`, `optional_binding` | `core_document_enter`, `core_document_optional` |
| `Window` and its queues | `core_window_new`, `_word`, `_queue`, `_queue_grow`, `_queued`, `_take` |
| `Document::apply` | `core_window_plan`, `_difference`, `_depart`, `_member_words`, `_members_grow`, `_arrive`, `_settle`, `_member` |

## What Rust or the host still owns

- The session itself: the composition of the other groups' state (arena,
  journal, scene, layout, demand, keyed), turn execution, `prepare`'s
  journal walk, publication, the async stepping with its budgets, and the
  guarded closures with their rollback. Those belong to the groups that
  own that state, or are control flow over closures.
- In a seek, Rust renders the arrivals, makes and places their layout
  nodes, and removes the departed ones. These are the layout and keyed
  groups' operations.
- The memory. K's rings are host `Vec<u64>`s. Where K refuses a full
  request ring, the adapter doubles it and asks again. Before arrivals,
  the adapter grows the members' ring to the `_member_words` K names.

## Evidence

- `oracle/session_probe.rs` is appended to a scratch copy of the
  unmodified sources as a child module of `window.rs`. The copy computes
  each gate's verdict as before, then records it. It also wraps the
  window's queue and seek, and records each seek's plan inside the
  original. The probe writes fixed 160-word records from the stack, so it
  never allocates. Records are taken while these run, one test at a time:
  - the crate's own tests;
  - the engine's library tests, which run documents and windows.
- Two replay files decide each record through K and compare it with what
  Rust did:
  - `oracle/turn_tests.lsrk` covers the gates.
  - `oracle/window_tests.lsrk` covers the queues and seeks. A full seek
    is replayed: plan, departures, growth, arrivals and settle, ending
    in the same state and the same members.
- `oracle/edge_tests.lsrk` covers what those tests do not reach:
  - each gate's order;
  - the epoch's and the version's overflow;
  - a spent queue sequence;
  - a full ring and its growth across a wrap;
  - members outside the visible range;
  - the short work areas.
- The adapter in `oracle/adapter/` replaces `lib.rs`, `stepped.rs`,
  `document.rs` and `window.rs`. `setup.py` generates each in the scratch
  copy from the original there, with asserted replacements
  (`oracle/adapter/make.py` and `make_window.py`); the generated files
  are not kept. These run unmodified against it:
  exact-core, exact-sdui-host, exact-core-plan, exact-core-engine (its
  library and every test target but `contract`, which does not compile on
  the unmodified tree either), and exact-core's release-only
  `release_observation` sizes check. That check fails on the unmodified
  tree (`CoreSession: 1552 > 1512 bytes`; its ceilings predate the pin),
  so `oracle/release_sizes.sh` runs it on both trees and requires the
  adapter to print the same sizes: K adds no byte to the session.
- No test of either crate refuses a turn's completion, so
  `core_turn_finish_fault` is reached only by the edge tests and their
  seeds. The integration audit does not require it.
