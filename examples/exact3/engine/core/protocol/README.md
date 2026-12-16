# Completion and transaction protocol

The session lends each door its own ticket arena and status pool.
Issuance allocates a page of 64 tickets before allocating the shared
status. Only the issuing door writes a status. A binding retains a
handle until it releases it, including after reuse of the ticket.
Closing a maximum generation retires that slot. Durable operation
identifiers stay sorted, independently of the active ticket pages.

The journal's log is the crate's published K (`../shared/journal.lsrk`,
[EXPORTS.md](../EXPORTS.md)). K keeps each record's tag, key, image word
and the mark it displaced, and the turn's stamp and its own two marks.
First touch checks both turn and nested watermark. The adapter's
`TxnJournal` (`oracle/adapter/journal_impl.rs`) keeps K's words. It keeps
each writer's preimage in a second list at the record's index, so the
elements stay no larger than Rust's `Undo` and `trim` keeps what it kept.
Replay asks `core_journal_undo` for each record's tag: K restores the
heads and keyed marks and hands back a column's or carried mark, and the
session's writer undoes the change. The paged preimage list, the
scratch's reset step and the outcome record's finish also take K's
answers. Within this group the Arena form (`journal.lsrk`,
`core_journal_before`, `core_journal_replay`) keeps the typed images as K
arenas. The ticket writer consumes its retained image with
`core_door_settle` on either rollback or commit. Pending outcomes become
visible only after ticket finalization.

`check.sh` gathers private Rust observations from scratch copies and
links the shipped door subject and model using Cargo's test artifacts.
The model is an oracle. K runs the finite fixture scripts in
`oracle/schedule_tests.lsrk` and owns the packet ledger and scalar
observations in `oracle/subject_tests.lsrk`. These tests do not yet
publish a layout or run the demand observer. The adapter replaces
clock, admission, identity and stream advance decisions and the
journal's log in a fresh copy. The Rust session still owns the door's
live tickets and each writer's state.

`log.bin` drives 100 seeded turns of journal calls on a fresh session:
begins, nested scopes, heads, keyed, meta, node and layout first touches
with and without pages, plain records and replay steps from three starts
with six budgets. After each call it records the result, the record
count, the last record, the stamp, both journal marks and eighteen column
marks. Insets and the layout environment restore only into linked
safe-area state, which a fresh session lacks, so they are not in the
stream. No layout row stands in a fresh session, so the stream never has
a preimage to pop; the crate's suites have. `paged.bin` and `resets.bin`
cover the paged list and 600 reset steps.

`oracle/adapter/controls.sh` checks that the crate needs K's answers. It
installs the adapter, changes one K call and runs exact-core. The
unchanged adapter passes 233 of 233. The suite fails each time K's
first-touch answer is replaced, its note or begin call is skipped, its
replay bound is replaced (a refused turn never finishes), or the mark it
restores is replaced (one test). See `../research.md`.

The protocol-specific scaffolding is 563 lines of Rust observations,
53 lines of Python preparation, a 175-line Python adapter with 490 lines
of Rust it installs, a 55-line control script and a 96-line benchmark
with its build script. The
group runner is shared with fonts, order and style.