# Queue findings

The first slice checks eight detach and reattach cycles with a busy
candidate against a harness linked to stock core. The first generation
and the failed cross-recording restore are observable. The high water
mark also has a private check. The initial result leaves root movement,
prefix release and capsule admission open. See evidence.json for Lean
and replay counts. The ABI uses a flat value for a move request. Shared
declarations and both explicit build targets still require the ordered
join (LLP 0041, Parallel handoff).

## Admission and packed log

The observer in oracle/harvest.rs surrounds the pinned input method in
a scratch tree. On the first run the 25 selected cases yielded 190
admissions and 51 distinct before and after frames. The check compares
these with the committed bytes. The unmodified crate also supplies the
guard and seeded trace streams. The Rust test games decide which opaque
argument value decodes and whether it requests pause. K orders argument
handles separately from events. The trace stores a serial and length
alongside the enqueue tick and event, so the byte usage exposed by the
API excludes 12 physical bytes per row. Prefix release depends on
monotone enqueue ticks within one history. Checkpoint restore installs
the previous prefix before recording resumes.

An initial attempt to include every Content function in a standalone
queue build failed with LSR0101 unknown type GcResourceSlot and LSR0102
unknown K function gc_world_new. The group build projects the actual
declarations it calls from the shared providers. The aggregate uses the
lead join without projections. No vendor copy or replacement definition
is needed here.

## Timing and memory

[The paired samples](oracle/paired.csv) measure 256 fresh batches of
32 pressed events, reading back every row, checking the cursor, dropping
the guard and checking empty. Simulation setup is outside the timer.
Both release programs use the same Rust harness and counting allocator.
After one warmup, nine alternating pairs gave median times of
14,620,554 ns stock and 36,666,998 ns with the adapter. The median paired
ratio was 2.57. A second stock invocation had median ratio 0.50, with
substantial scheduling noise. Both returned 8192. The Rust allocator saw
52,736 calls requesting 4,581,376 bytes stock and 113,408 requesting
12,734,976 bytes through the adapter. These are cumulative requests.
They exclude stack space and distinguish neither live memory nor peak
RSS. Encoding the pending press list and materializing tick and tag
arrays on each insertion are extra costs of this boundary. There is
no evidence of performance parity.

## Misses

A one-tick mutation of the insertion position survived the initial
rank check because both ticks landed in the same gap. The added
adjacent-tick case rejects it. A first Wasm replay failed the Lean
cutpoint check in the argument reader. The split pause reader and all
production paths now pass the gate. The first adapter run reported
`error: Bun 1.3.14 is older than the pinned Bun 1.4.5` and
`test result: FAILED. 558 passed; 1 failed; 17 ignored` for suite.
The only failure was every_test_file_is_registered. The runner now
selects the installed workspace Bun before running Cargo.

The log mutation at line 96 changed the minimum header check from
`<20` to `<=20`. A torn payload could already be detected, but the
suite also has to accept a complete 20-byte row when the private
writer receives an empty payload. The new boundary test and an exact
copy of the mutation are part of the 32 targeted changes in check.sh.
A receipt check run during that edit expected 32 while the previous
suite had 31. The subsequent full replay refused 32 with 75 unchanged
tests passing. Compiler 2f0700f0 produced identical native archive
and binding hashes to 378c10b8. Its Wasm output changed and was rebuilt
and executed separately. Each production target has 136 approved and
75 residual sites.
