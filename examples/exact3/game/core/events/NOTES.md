# Integration

Append the files in join after the core prelude. Input wire tags use
the released order in types.lsrk. Keep the two-contact option explicit.

## For the lead

No changes requested to types.lsrk.

The integrated join now uses the GDReader, codec and shape definitions
provided once by base/data.join before events. Local
standalone builds use event vendor copies. Only append commands.lsrk
for development. Select GC_DEVELOPMENT_DELIVERY=false in that build.
No other configuration requires editing the input wire format.

The aggregate at 9a723f226 with this Events join built on 2f0700f0.
All 140 sources passed both targets with 4,870 approved sites and
4,092 residual checks per target. The development
ABI test library is separate from the production manifest. InputFault
uses a one-based u32 in GcInput.fault with zero for normal execution.

For queue and history, gc_events_insertion returns the insertion
index in the low word and the argument rank in the high word.
gc_input_admit needs detached candidate storage and the count of
decoded arguments. Only a zero status commits length and arguments.
The frame layout and the remaining mutable Rust Vec loans
are described in README.md.

### Typed input storage that other groups read (2026-12-16)

Input's pending rows stay Rust Vecs of InputEvent, Press and Held
because other groups' code reads them as those types: saves and
migration call `Pending::read` and `validate`, history clones and
assigns `Input.pending`, `moves` and `anchors`, tools takes
`Pending::shape()` and `queued()` borrows, and queue sets
`Input.volatile`. Each row carries a name or payload, which no K
record can hold (BLOCKERS.md, repro/typed_rows.lsrk). Moving them into
K needs those callers to take K-owned rows or frames instead; nothing
here waits on a shared type. Contact anchors carry no text and move
into K rows without a caller change.

### input::Pending / InputEvent on shared/pending.lsrk (2026-12-16)

`src/input.rs` (1,212 lines) stays partial. Three needs, each
checked on compiler 3214567e at merge 0049eb8a64:

1. **A host-held directory.** `gc_pending_push`, `gc_pending_edit`,
   `gc_pending_remove`, `gc_pending_copy`, `gc_pending_at` and
   `gc_pending_argument` edit an `Arena[GcPendingRow]`. The Rust
   adapter keeps the queue between ticks, so the arena must cross an
   export. Such an export checks, but its generated Rust binding is
   only "C only. No Rust ABI" ([repro](repro/arena_export.lsrk)).
   What works: the adapter lends `Slice[GcPendingRow]` with a count,
   and an events export copies the rows into a per-call arena, calls
   `gc_pending_push` and copies them back. That costs one copy and one
   allocation per call. Needed: slice-and-count forms of the six
   functions, as `GcPendingRows.count` already describes, or a
   Rust-bindable arena loan.
2. **Callers that borrow the typed values.** Code outside events,
   unchanged in the integrated run, borrows these straight from the
   storage the directory would replace:
   - `Sim::held_moves() -> &mut Vec<InputEvent>`: the frozen tests
     take, push, reverse, clear, assign and compare through it
     (`tests/held.rs:47-148`, `tests/save_loading.rs:324,331`).
   - `input.moves` is cloned or assigned as a Vec
     (`src/checkpoints.rs:113,155`, `src/save.rs:909`) and lent to
     `Pending::write` (`src/save.rs:618`, `src/save/autosave.rs:470`).
   - `Pending::arguments()` yields `&mut Vec<u8>` that Saves rewrites
     in place (`src/save.rs:900`, `src/save/migration.rs:757`).
   - `Pending::queued()` yields `&InputEvent` to `src/why.rs:85`.

   Until those sites call `gc_pending_at`, `gc_pending_argument` and
   `gc_pending_copy` in their own groups' adapters, a K directory here
   would only mirror Vecs that Rust must still keep. The public
   `held_moves` signature cannot change under the frozen tests, so the
   held moves stay a Rust Vec in any case (the 11 lines already in
   BLOCKERS.md).
3. **The admission fault.** `gc_pending_push` always consumes
   superseded held moves. The debug fault `AdmissionKeepsHeldMove`
   (`InputFault` 14, `GcInput.fault` 14) must keep them;
   `tests/held.rs:173` injects it. Needed: a `keep: bool` (or the fault) argument.
   Otherwise its rule agrees with Rust's `Input::push`, by reading:
   - a pointer supersedes only pointers, and a contact only the same
     slot, at the same tick, player and view;
   - the rank counts arguments at or before the tick;
   - insertion comes after equal ticks.

   K inserts before it consumes, Rust after; the results are equal
   because K refuses before consuming.

No row is freed by the published form yet. `src/input.rs` waits on
items 1 and 2, and item 3 is needed for its fault tests.
