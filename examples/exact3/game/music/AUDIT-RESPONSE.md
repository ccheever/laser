# Independent audit response for music

The earlier review found a Linux link failure, three accepted changes to behavior
and an unverified copy of the math port. The fixes below run in
`bash check.sh`. The clean archive on Darwin arm64 also passed
`env -u RUST_TREE bash check.sh k-only`. The file hashes in the archive
were identical before and after both commands. Linux was unavailable for
a direct rerun.

| Finding | Change and evidence |
|---|---|
| F2 | The freestanding LLVM build could emit an unresolved `memmove`. The Wasm clang launcher enables bulk memory, which supports overlapping ranges through `memory.copy`. The linker receives an 8 MiB stack. Node instantiates the release module without imports and runs all 17 exported checks, including two arena cases. |
| F3, M4 | Seeking to exactly the number of frames selects the last frame for a nonempty track. The boundary test checks positions on both sides, the new generation and an empty track. Changing the inclusive comparison fails `test_music_seek_exact_end`. |
| F4, M5 | Rendering exactly 1024 frames consumes the head block and restores credit at the boundary. The strict comparison mutant fails `test_music_credit_at_block_end`. |
| F5, M8 | With tied minimum gains the first minimum must be evicted. A fifth play makes the identity audible. The last-minimum mutant fails `test_music_evict_first_minimum`. |
| F6 | Removed the renamed sine implementation. Both crates now join identical game/math types and turn sources with the original license. The driver links Cargo's libm 0.2.16 artifact and checks each binary32 result, accepting NaNs by class. Both functions matched on all 1,000,014 inputs. On this host the platform library differed 59 times for sine and 105 times for cosine, each by at most one ULP. |

## Public API review on compiler 9d7587d8

### M-1. Public widths

The seven new tests in `oracle/refusals.rs` passed against stock Rust
before the change. The old adapter panicked on all seven. Both now pass
all 16 supplementary cases. K directly checks the same boundaries in
`test_music_public_widths` and `test_music_block_number_limits`.

* E67, E68, E70 and E76 exercise public headers through u64::MAX. K keeps
  the frame number wide, truncates the block quotient as Rust does, and
  distinguishes checked overflow when incrementing the last queued block.
* E79 renders 2³¹ missing frames into an empty slice. The cursor ends at
  2648 with exactly 2³¹ underruns. K skips complete silent cycles when the
  clock additions fit. A direct K case also crosses 2³² frames.
* E91 and E92 pass tracks above u32 through immediate and NextBar playback.
  The scheduler, pending command and callback carry the full ID. The
  session uses the former reserved word for its upper half.

### M-2. Accepted mutations

The check compiles ten cases in `oracle/audit_mutations.tsv` in addition
to the original twelve controls. It requires a runtime failure in the
named test. A6 fails on a three-frame decoded loop with one slot. A
second mutation exercises the partial-destination path. A7 fails on
exactly −1 with a one-ULP neighbor on either side. The positive endpoint
has a separate mutant. A10 fails on an initial step index of 87 bracketed
by 86 and 88. Stock and integrated tests also compare PCM, clip count
and the encoded step byte.

### M-3. Integration accounting

The full bypass runs every executable with `--no-fail-fast`. It forces
a panic at the disabled entry to prevent the music bridge from spinning.
The independent default-return clock control remains. Evidence joins the
executable and test name across runs and requires the failure marker.
All four music tests, two audio-player cases and all 16 supplements pass
normally and fail at a disabled binding. The other 24 player tests are
reported only in the 46 Cargo passes. The credited count is 22.

## Further checks

* R9. A scratch copy of every generated Rust binding has an early return
  controlled by `PORT_SKIP_K`. The check requires the clock test to fail
  and its output to identify the skipped K entry. A build failure alone
  cannot pass the control.
* R10. The adapter has no serialization derives. K owns parsing,
  decoding, scheduling and ring updates. Rust lends buffers, invokes
  callbacks and constructs public result and error values.
* R11 and R12. The seeded generator compares a million headers and a
  million blocks, including exact error payloads and destination contents.
  Rust and K agreed on 770,510 header refusals and 488,178 block refusals.
  The generator prints a differing input before stopping. Integration
  counts come from Cargo logs. The evidence includes the compiler pin
  and the Rust compiler version used in the run.

Four implementation files and one replayed test file qualify at rung 3.
The portable ABI addresses slices with u32 lengths. This check makes no
claim about a wider address space.
