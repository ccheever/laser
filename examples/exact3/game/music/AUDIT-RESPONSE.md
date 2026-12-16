# Independent audit response for music

## Round 3 on compiler update 7

The review found two gaps in the K tests and one offline build failure.
It reported no different audio sample or public result.

| Finding | Change and permanent check |
|---|---|
| R3-1 | `oracle/turn.sh` checks the actual `libm` rlib in Cargo's response file and reads the unique version from the locked package. It never runs a workspace dependency query. The comparison still requires 1,000,014 exact results for each trig function. |
| A1 | `test_music_pcm_negative_limit` checks −1, its adjacent f32 values, −2 and three values for which multiplication precision affects rounding. Changing the negative clamp to −32768 now fails all three arms. |
| A5 and X25 | `test_music_partial_credit` feeds two credits, consumes one block, refills one and tries again with a full ring. The fourth block is absent. It checks the 2, 1, 0 changes, two retained slots, next block 3 and cursor 1024. Changing the guard to `>` fails at step 3. Both faults are permanent entries in `oracle/audit_mutations.tsv`. |
| A6 | At equality both branches assign the maximum u64. The proof is in `mutation-survivors.tsv`. |
| A2, A3, A4, A7 and the earlier M4, M5, M8 | The metadata, exact-stride, bar, block-count, end seek, credit and eviction tests remain in the replay and boundary joins. |
| R12 | `game_music_plan` takes the full sample length. Each block carries the preceding IMA state. `game_music_fetch` returns a 64-bit offset. The adapter lends only observable header and block bytes and bounded stereo windows. K advances a scheduler fade once per original span. |
| R9 | `oracle/entries.py` requires an observed passing test and an individual disabled call for every listed adapter target. A second build substitutes the stock mixer. Its float-class test passes even when the binding is disabled, which violates the required failure in `disabled-mix.log`. The response distinguishes these two kinds of control. |

`oversized_loans` uses zero-filled virtual allocations on a 64-bit host.
It reads a final stereo block beginning at byte 4,324,327,464, checks
an overlong decode, rejects a 2³²-sample track with an invalid rate and
mixes a short prefix. It does not encode 16 GiB of PCM. The complete
music suite and the 137-record comparison also run with a 254-sample
loan ceiling. The K planning test covers the exact last byte and one
byte short. `test_music_partial_plan` distinguishes the largest u32
fetch from increment overflow and hits an exact IMA step.

The [sweep manifests](oracle/sweeps/inputs.json) bind the edited tests,
implementation, dependency sources, compiler and replay bytes to 80
seeded edits. Seventy were refused. The remaining ten are equivalent
as explained in the [ledger](mutation-survivors.tsv). Earlier samples
below remain historical evidence for unchanged files. The two million
generated decoder calls and the normal Rust suites run independently.


## Closed audit round, compiler update 5

R2-1 asked for a complete run on this host and the missing K side of
the edge checks. Both the standalone build and the full check passed
in a fresh git archive on Darwin arm64. The original reviewer scratch
files were unavailable. The reconstructed driver in
[refusals.rs](oracle/refusals.rs) compares 137 records from the input
families in the report. Each record comes from a public call on stock
Rust and the same call through the K adapter. It compares error data,
panic payloads, partial destination writes, surviving queue state,
sample bits with NaNs canonicalized, transition timing and layer order.

Five payloads initially differed. Four short outputs of zero through
three samples now report the length and the exact failing sample.
The K queue records that sample in a u64, including the offset of
later chunks. A checked increment after block u32::MAX now reports
the addition overflow. The two complete transcripts compare equal.
A separate test straddles the last possible underrun after a full
u32 chunk. All three mutations of its fast-path conjunction fail.

| Audit edit | Named failure in the boundary join |
|---|---|
| M4, M5, M8 | `test_music_seek_exact_end`, `test_music_credit_at_block_end`, `test_music_evict_first_minimum` |
| N1 | `test_music_tick_product_carry` crosses 2⁶⁴ in the product |
| N2 | `test_music_stereo_nibbles` exchanges the left and right signs |
| N3 | `test_music_metadata_order` checks zero rate and a valid rate of one |
| N4 | `test_music_lookahead_excludes_head` covers the head and a wrapped successor |
| N5 | `test_music_capacity_endpoints` covers zero, one and both sides of 94 |

N1, N2, N4 and N5 passed the earlier boundary join. N3 already failed.
N4 changes the private helper even though the current caller first
excludes a matching head. All eight reviewer edits are permanent
negative controls. The final run passed 54 distinct three-arm cases,
17 Wasm checks and 47 Cargo cases. It rejected 36 deliberate edits.
Disabling K failed 23 cases at a binding, including all 17 supplements.
Linux x86-64 remains unverified. See [evidence.json](evidence.json).

## Earlier review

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
