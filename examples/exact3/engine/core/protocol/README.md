# Completion and transaction protocol

The session lends each door its own ticket arena and status pool.
Issuance allocates a page of 64 tickets before allocating the shared
status. Only the issuing door writes a status. A binding retains a
handle until it releases it, including after reuse of the ticket.
Closing a maximum generation retires that slot. Durable operation
identifiers stay sorted, independently of the active ticket pages.

A journal record names a typed image in the writer's stack. First
touch checks both turn and nested watermark. The session takes the
last record, selects the corresponding mark column and calls
`core_journal_replay` before dispatching that inverse to the writer.
The ticket writer consumes its retained image with
`core_door_settle` on either rollback or commit. Scratch extents
define which suffixes to drop in a step. Rust still owns the other
writers' physical stacks and the layout preimage page allocator.
Pending outcomes become visible only after ticket finalization.

`check.sh` gathers private Rust observations from scratch copies and
links the shipped door subject and model using Cargo's test artifacts.
The model is an oracle. K runs the finite fixture scripts in
`oracle/schedule_tests.lsrk` and owns the packet ledger and scalar
observations in `oracle/subject_tests.lsrk`. These tests do not yet
publish a layout or run the demand observer. The adapter replaces
clock, admission, identity, stream advance, first touch and budget
decisions in a fresh copy. The Rust session still owns live storage.

The protocol-specific scaffolding is 313 lines of Rust observations,
45 lines of Python preparation, and a 79-line Python adapter. The
group runner is shared with fonts, order and style.
