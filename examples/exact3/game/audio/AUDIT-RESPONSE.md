# Game audio audit response

The audit tested d45a2a5d3. Commit b054c5d7a records the failing
examples. Commit 2315ba5b4 repairs the three behaviors. The later checks
use Laser 2f0700f0 and Exact3 fa6a2bcc with rustc 1.100.1.

## F1. Signed zero in AudioFacts

Before the fix, the two new tests for F1 and F2 produced
`0/2 passed (Native -O3 == ASan/UBSan == Pilot)`. For one negative zero
at 48 kHz the stock client printed DC bits 80000000 and the adapter
printed 00000000. The diagnostic also lost the minus sign.

In facts.lsrk the binary64 sum now begins with negative zero. An empty
buffer still produces positive zero. `test_ga_dc_zero` checks lengths
zero through four, a mixed-sign pair and the bytes of
`dc offset -0.0000 exceeds max -1.0000`. The public client in
oracle/profile.rs compares the bits and check text in both profiles.

## F2. Empty crossing window

For 32 zero samples at rate 1, Rust panicked and the adapter returned
NaN. In modal.lsrk the original guards still return zero for rate zero
or fewer than 32 samples. For rates 1 through 9 after those guards, K
signals failure with the reserved negative result -1 Hz. The adapter
maps that result to the Rust panic
`slice index starts at 1 but ends at 0`. A direct K caller must handle
the sentinel. Ordinary frequencies are nonnegative.

`test_ga_crossing_window` checks both guards and windows of zero, one
and two samples. The public client checks 17 rates, six lengths and two
layouts. Each profile compares 204 outcomes including 54 panic texts.

## F3. Work counts in release

The original release adapter reported 800 mixed frames and 805 filter
reads on the third probe. Rust reported zero for both. The render hash
was 4897b3db491c7666 on both sides. Mixer construction now passes
`cfg!(debug_assertions)` to `ga_profile`. K clears the startup count
for release and gates increments in mixer.lsrk and voice.lsrk. Queue
length stays independent. `test_ga_rate_floors` checks startup and the
profile switch. Each public client checks all three counters and the
render digest for three successive ticks. The third tick now reports
800 and 805 in debug and zero and zero in release.

## F4. Mutation coverage

The previous three-arm run rejected four of the reviewer's 24 edits.
The targeted run in oracle/mutate.py now applies 23 of them to copies
of the affected K call paths. Each edited path runs the indicated test
on optimized native, ASan/UBSan and Pilot. F and T must report the
specific u64 overflows at 2^64 and -1 respectively, with native status
2 on both builds. Every other edit must return false on all three arms.
A compile failure or an unrelated trap fails the check.

| Audit edits | Test after the test_ga_ prefix | Observation |
|---|---|---|
| A, O, P | release_boundaries | End of fade, release flag at equality, half-length cap |
| B, Y | stereo_edges | Interpolation direction and stride |
| C | source_reasons | Odd stereo length |
| D, G, H | level_thresholds | Reset all meter words, values adjacent to and exactly at full scale and 2^-20 |
| E, M | pan_threshold | Binary32 words 358637bc through 358637be and seeded distance |
| F, Z | wrap_position | Last representable position, carry to zero, looping left channel |
| I, Q, U | signal_states | Noise bits, square midpoint and successive high-pass states |
| J | impact_0 | Modal cutoff |
| K | nan_seam | NaN in either channel or both |
| N | rate_floors | Rates 1, 1000, 1999 and 2998 |
| T | segment_edges | Pre-start saturating subtraction |
| V, W | ramp_sources | Prior bus gain and independent stereo endpoints |
| X, L | rms_tie | Signed RMS tie and the dB floor calculation |

O was undetermined in the audit. At equal lengths the premature release
changes the stored flag. X was thought equivalent. A public Level can
carry RMS of negative zero, and replacing the positive zero accumulator
on a tie changes its bits. The Rust client checks this too. Only L is
equivalent. Exactly at 0x358637bd both paths produce -120.0. The test
checks the expression and the neighboring inputs. The reason is in
[mutation-survivors.tsv](mutation-survivors.tsv) under audit L.

The check also regenerates eight two-tick schedules from stock Rust
with seed 0x5e174cc1. Their rates run from 1 through u32::MAX. They
exercise looping stereo PCM, pan near the threshold, pitch, gain,
filters and a bus change. The independent reviewer's long schedules
and exhaustive scalar runs belong to the audit. This run uses the
committed fixtures and the new seeded generators.

## Reproduction and coverage

Run `./check.sh` with the environment in [README.md](README.md).
The check compares the seven byte readers on one million generated
inputs each. The two clients stream length-delimited results including
re-encoded output, reuse state, rejection details and delivery panic
text. Seed 0x21638fc4 selects the input sequence. The first mismatch
prints the offending bytes. K owns encoding and decoding. The adapter
uses no serde derives.

The current bypass experiment and evidence are described below.
The original four checks alone missed complete Rust substitutions.

## Round 2 and round 3

The later audits covered the tree at 6f4016576. Both reports agreed
that the original F1 through F4 fixes held. The following changes use
Laser 91ed8193, the Update 5 compiler, with the same pinned Rust.
The reproduction and temporary coverage changes are in fa1cdb0dd,
the implementation and checks in f0cda948e and the final guard tests
and restored coverage in 8fceae450.

### R3-1. Reverse ring capacity

The public input in oracle/round3.rs pushes two stereo frames
`[1, 2, 3, 4]`, reads three, then checks an odd push, huge offsets
and clear. Before repair, capacity 2^31−1 agreed. At 2^31, 2^32−1 and
2^32 the adapter panicked at ring binding. Rust reported the requested
capacity, length two and `[3, 4, 1, 2]`. The old direct storage tests
also encoded the erroneous refusal. They now require success there.

In reverse.lsrk capacity, head, retained length, output offsets and
storage requests are u64. K validates the total number of samples
before binding and computes the range and size of each transfer.
Only a single contiguous loan needs to fit a u32 slice. The Rust
adapter allocates the backing Vec and passes those ranges. The
largest requested Vec is bounded by the signed byte limit of the
64-bit host. No extra copy of the full ring is made.

Follow-up probes found a second boundary. At 2^63 frames and above,
both versions panicked but the first fix reported capacity overflow.
Rust reported multiplication overflow. The direct test failed before
afa292701. K now distinguishes these errors and the public probe
compares both texts at 2^60, 2^63−1, 2^63 and usize::MAX.

The public comparison now agrees for seven capacities from zero to
2^32. The native test uses lazy zeroed allocations. It checks the
first frames of the large rings. `test_ga_wide_ring` independently
places the head near the end and checks both sides of wrap, short
loans, maximum requests and wide offsets on all three arms and Wasm.
`test_ga_ring_loans` checks the last capacity that fits a single loan.

### G1 and R3-2. Detect a Rust replacement

The original check instrumented 107 bindings and selected only
three individual entries. It accepted stock wire, ledger and reverse
implementations even though the shipped adapters did invoke K.

The replacement in oracle/bypass.py obtains the list of bindings
from generated code. It excludes the explicit list of 19 standalone
example and internal K calls. For example, ga_render runs inside
ga_render_finish. Capacity and allocation failures now use the same
render completion path, which calls ga_alloc_failure in K. There
are 109 ga_ bindings and 90 Rust adapter entry points in this build.
Removing a call from the overlay cannot shrink the required list.

The instrumented client first runs the unit tests, integration tests
and public regression tests without skipping anything. It records
the calling test for each entry. A missing witness fails this stage.
For every entry it then reruns a passing witness with just that call
returning a distinctive error before entering K. It requires the
reached call, failure of the selected test and the exact injected
error. A build failure or a crash does not qualify. All 90 individual
bypasses were rejected. The normal Cargo runs use unmodified bindings.

As a separate control, I copied the three Rust implementations into
a scratch overlay together and supplied the original tick helpers
needed by wire.rs. The six focused public tests still passed. Their
trace lost 18 calls, including ga_wire, ga_ledger_apply and
ga_ring_push, and the required-call check failed. This demonstrates
why matching the returned bytes alone was insufficient.

### G2 and R3-3. Missed mutations

| Change | Input and required observation | Short K test |
|---|---|---|
| M1_tie | ±0.03125 rounds to ±0.0312 and ±0.09375 to ±0.0938 | test_ga_decimal_ties |
| M4_fcut | Adjacent binary32 values around 1,000,000 Hz on both cutoffs, with 0x49742401 refused | test_ga_filter_ceiling |
| N1_ledger_clear | Retain 4,096 of 5,000 keys and reset the 904 overflow count on clear | test_ga_ledger_clear_overflow |

The public client compares check text for limits 0.01 and −0.00005,
both filter directions and all 5,000 pushes against stock Rust. The
short ledger test starts one push before the final overflow. It also
requires the previous snapshot length and fault seed to survive.
The three edits are part of the regular targeted mutation run.
Additional sweep tests cover the exact 256-byte receipt, one byte on
each side, invalid nesting, equality of different text and row
lengths, and an incomplete loan at the last narrow ring capacity.

### R3-4. Debug formatting of Refused

For an empty bank input, stock Rust printed an E0472 Leaf containing
Unsigned(0) and three empty slots. The old adapter printed the raw
words and text. The K formatter now emits both compact and pretty
Debug, including nested leaves and the argument tags. Rust lends the
address of its Display callback. The public comparison masks just
the process-dependent address. The stock generator in oracle/reasons.rs
also supplies a known address to `test_ga_debug_layout`, so those
digits, padding and all punctuation are checked in K. The separate
derived Debug of Audio still shows its K storage rows.

### Shared sources, coverage and the sweep

No game/audio entry appeared in STALE-BASE.tsv. I still refreshed
fields, number and text to snapshot 006. The check compares every
file with the latest published snapshot and verifies the locked
hashes, including in an isolated crate export. The source join uses
the shared math shader declarations as well as their expansion.

The [sweep](oracle/sweep.tsv) sampled 648 edits across 19 local K
files. Two had no candidates. The short cases ran in Pilot and both
full example digests ran in Wasm for all eight digest edits. There
were 627 refusals, 21 documented equivalent survivors and zero
timeouts. Broad refusals include compilation errors and traps.
The targeted suite uses the stricter rules described under F4.

The five rows challenged for behavior or bypass evidence and the
refusal row were marked partial during repair. All 12 sources and
two examples are now complete under caller-lent storage. Ten test
files are replayed. All 24 rows are at rung 3. Rust supplies physical
backing storage, world borrows, constant views and panic translation.
See [research.md](research.md) for the verification limits and
[evidence.json](evidence.json) for the measured results.

### Final reproduction on Update 5

The archive run of `./check.sh` passed all 135 cases on each of
four execution paths, 134 tests each on stock Rust and the K
overlay, and seven million generated comparisons. It rejected 90
of 90 individual adapter bypasses and 100 of 100 targeted mutants,
including M1_tie, M4_fcut and N1_ledger_clear. The supplemental
`bash oracle/full.sh` passed both streams on all three arms with
no fuel exhaustion. `python3 oracle/entries.py` reported 215 local
functions reached. All 118 archived crate files retained their
original hashes. See [the archive run](research.md#update-5-archive-run).

## Round 4

The round-4 audit (`$LANE_ROOT/AUDIT.md`) refuted the port under R12.
Each finding below names the change and the check that now covers it.
Counts come from the final `./check.sh` on compiler `3214567e`
(update 7). They are listed under [Final reproduction on update 7](#final-reproduction-on-update-7).

### F1. Large inputs: K now answers where Rust answers

The wire and bank paths no longer lend K the whole input, and no
length passes through a `u32`. Following the steer, K takes the input
in parts and its workspace grows with what it decodes.

* **Batch decode** (`ga_wire_begin`, `ga_wire_read`, `wire.lsrk`). K
  keeps a 24-word state with u64 offsets. It asks the host for the
  next window, given as a start and a length, and for a number of
  command rows. The host lends exactly that range. K decodes a command
  only when the window holds all of it (the longest command is 100
  bytes) or reaches the end of the input. So offsets, refusals and
  receipts equal a decode of the whole input. Rows are cleared before
  each read. The adapter (`oracle/adapter/wire.rs`) lends 100-byte
  windows that advance 4 commands at a time in the tests. K sizes no
  workspace from the input length, so a refusal at offset 0 allocates
  nothing beyond one window.
* **Batch encode** (`ga_wire_write`). K writes commands into a lent
  window and reports how many bytes it filled. The `count` header is
  written from a u64 count. A batch of more than 2^32-1 commands is
  refused as stage 4. The adapter turns stage 4 into the panic text
  stock Rust gives there (`a length fits in 32 bits:
  TryFromIntError(())`). The old 112-bytes-per-command reservation is
  gone.
* **Bank decode** (`ga_bank_begin`, `ga_bank_step`, `sound.lsrk`). The
  same window protocol, with a 64-byte minimum window. A sound row
  records the u64 offset and length of its samples, so the 4 GiB
  sample blobs are never lent to K during the decode. A name longer
  than one window is hashed in parts (`ga_named_part`). A full row
  buffer rolls back to the last whole sound.
* **Bank encode** (`ga_bank_write_begin`, `ga_bank_write`). The encoder
  is a staged writer that copies names and samples in parts. A section
  length above 32 bits is refused as stage 7, which the adapter maps
  to stock's panic text.
* **Registration and keys.** `ga_register` checks room with u64 name
  and sample lengths (`ga_bank_room` gives the row and byte sizes
  first). Names and samples are copied in parts through
  `ga_bank_text` and `ga_bank_samples`. `VoiceKey::of` for instances
  hashes the key in 1 GiB parts (`ga_key_begin`, `ga_key_part`,
  `ga_key_end`).

Covering checks:

* `oracle/large.sh` runs `oracle/large.rs` against stock and against
  the K overlay and requires identical output with no `PANIC`. It
  covers the three audit sizes and their neighbours: `decode` and
  `decode_into` at 1,744,830,450 and 1,744,830,451 bytes, 2^32-1 and
  2^32 bytes; `Audio::decode` and `decode_plain` at 2^32-1 and 2^32
  bytes; `encode` of 38,347,921 and 38,347,922 `Silence` commands
  (length and hash). It also covers banks whose refusal sits beyond
  2^32 (a far kind, bank, plain and trailing byte), names of
  4 GiB + 2 bytes for a sound and a bus, sample blobs around 2^19 and
  1.5M samples, and stream round trips of 0 to 2,000,000 commands.
* `oracle/windows.lsrk` (`test_ga_wire_windows`, `_window_refusals`,
  `_window_writes`, `_window_guards`) and `oracle/banks.lsrk`
  (`test_ga_bank_windows`, `_window_refusals`, `_window_rows`,
  `_window_skip`, `_window_writes`) run on all three arms and in
  Wasm. They decode every vector at every window from the minimum up
  and every row budget, and require the same answer as a whole
  decode. `_window_skip` refuses a bank at offset 4,294,967,317.
* `oracle/generated.sh` drives the one million generated inputs per
  parser entry through the window path with small windows.
* New targeted mutants in `oracle/mutate.py`: `largest`,
  `window_floor`, `row_clear`, `fields`, `skip`, `long_name`,
  `copy_room` and `pcm`.

Two rows stay partial because other buffers are still lent as one
slice with a u32 length. In each case Rust answers and the binding
panics. The audit tested neither.

* `mixer.rs`: `Audio::render` lends the whole bank data to
  `ga_render_finish`, so a bank holding 4 GiB or more of names and
  samples is refused. So is a mixer queue of 134,217,728 or more
  commands (32 words each), and `make_room` or a render that needs
  more than 2^32−1 elements in any buffer.
* `sound.rs`: the bus and sound row arrays are one slice each, 24
  words a row. A bank of 178,956,971 or more buses or sounds is
  refused. Rust would answer after a linear duplicate scan for each
  sound, about 1.6·10^16 comparisons, which I did not run.

### F2. K1 and K6

* K1 (ledger equality ignores the seed): `test_ga_ledger_seed`
  (`oracle/audit.lsrk`) compares a seeded ledger with a new one and
  expects them unequal. `oracle/round3.rs` `seed_and_silence` checks
  `Ledger::seeded(Fault::LedgerAliasesSource) != Ledger::new()` on
  stock and the overlay. Targeted mutant `K1` (`ga_ledger_equal`, `0..<3` to `0..<2`) is refused.
* K6 (silence at the threshold): `test_ga_silence_edge` renders 2^-20
  at lengths 1, 2, 3, 4 and 7 with no bus levels. It expects `silent`
  and the `peak=0.000001, -120.0 dBFS` finding. Mutant `K6` (`peak>=ga_silent`)
  is refused.

### F3. The bypass control now shows K's answer is used

`oracle/bypass.py` keeps its two existing faults for every adapter
entry: the call is skipped, or it returns an injected error. It adds a
third, the answer fault. Before the adapter returns K's answer, the
fault perturbs it. Integers are XORed with 1, booleans negated, f32
bits XORed with `0x4000_0000`, records field by field, and every
element of each `&mut` slice. The check requires the Rust tests or
the comparison clients to fail for every entry under each fault.
B7 calls `ga_ratio` and returns Rust's ratio. Under that adapter the
perturbed ratio reaches no caller, so the answer fault for `ga_ratio`
passes the tests. I reseeded B7 in a copy of the crate
(`overlay.py`: `{ let _ = k::ga_ratio(self.0).unwrap(); self.0 as f32
/ 65536.0 }`) and ran `oracle/adapter/run.sh` and `oracle/bypass.sh`.
The early-return probe still rejected 98 of 98 entries, as in the
audit. The answer fault then failed with `RuntimeError: Adapter
answers that ignore K ['ga_ratio']` (exit 1).
`oracle/round3.rs` adds `gain_answer` and `pitch_answer`, which check
`to_f32` bit for bit, so a perturbed ratio fails a test.

The first run of the answer fault found six entries whose perturbed
answers passed every test. In each case the adapter used K's answer,
but no test checked it exactly:

* `ga_crossings`, `ga_impact_defaults`, `ga_offset`, `ga_receipt`:
  `oracle/round3.rs` now has `modal_answers` (the default duration and
  rate, and the crossing rate of an alternating signal and of a
  synthesized impact, bit for bit) and `refusal_answers` (the
  `batch_refused` text with its offset, and the receipt bytes). The
  expected values were read from stock, and `round3.sh` runs these
  tests against stock as well.
* `ga_ring_request`, `ga_queue_room`: both answers are sizes the host
  allocates. Flipping the low bit makes an even size one larger, which
  is harmless storage. A second mode now applies to entries that pass
  the flip: integers step down by one. The ring bind then refuses
  `2*cap-1` floats, and `ga_push` refuses a queue one word short. Both
  entries are refused in that mode. `bypass/answers` records the mode
  for each entry.

### F4. Base directory name

`oracle/base.py` no longer requires the vendored directory to be named
after the newest snapshot. It compares bytes. The vendored copies
moved to `vendor/base/007/` and are byte-identical to
`examples/exact3/base/snapshot/007` (R13). From a crate-only export the
check falls back to the locked SHA-256 in `oracle/base.sha256`.

### F5. The web package

`coverage.csv` now has rows for `web/src/lib.rs`, `web/src/exports.rs`,
`web/examples/mixer.rs` and `web/examples/mixer_plain.rs`. They are
`untouched` at rung 0. The `wasm-bindgen` exports wrap the Rust audio
crate for the browser. Porting them needs a Wasm host binding that this
lane does not have. `check.py` counts every `.rs` file under
`rust/game/audio`, so the four files now count against 28 rows.

### Mutation sweep on update 7

I edited four implementation files: `wire.lsrk`, `sound.lsrk`,
`lib.lsrk` and `command.lsrk`. The tests of `ledger.lsrk` and
`facts.lsrk` changed for K1 and K6. I swept those six again with
`kmutate FILE --root . --run 'bash oracle/seed.sh'` (default seed, 40
faults) under pin `3214567e`. The other 13 rows of
[oracle/sweep.tsv](oracle/sweep.tsv) keep their update 5 results and
are marked `91ed8193`.

| File | First sweep | After new vectors | Survivors now |
|---|---|---|---|
| wire.lsrk | 34 of 40 refused | 39 of 40 | line 105, equivalent |
| sound.lsrk | 31 of 40 | 38 of 40 | lines 57 and 600, equivalent |
| lib.lsrk | 31 of 40 | 32 of 40 | the 8 recorded equivalences |
| ledger.lsrk | 40 of 40 | | |
| facts.lsrk | 40 of 40 | | |
| command.lsrk | 40 of 40 | | |

The repeat sweep chose the same 40 faults in each file. The new
vectors are `test_ga_wire_sweep_edges` (`oracle/windows.lsrk`), and
`test_ga_sound_sweep_edges` and `test_ga_lib_sweep_edges`
(`oracle/banks.lsrk`). Before each sweep was repeated, I reapplied
every survivor by hand in a copy and saw it refused. The three new
equivalences are in [mutation-survivors.tsv](mutation-survivors.tsv),
each with its reason. The survivors of the six tables match the
`kmutate` rows of that file exactly. One stale lib row (line 28,
`x>=2^64` to `false`, from the update 5 sample) was removed, because
the update 7 sample does not draw it.

The targeted suite in `oracle/mutate.py` had to change too.
`pcm_loan` and `version` named code that moved: the samples check is
now in `ga_register` against `samples`, and the version check in
`ga_wire_head`. Test helpers outside the library are now shared with
the mutant program, unrenamed.

### Merge, check from any checkout, and coverage

* I merged `origin/port/exact3`, which brought the update 7 compiler
  crates (`K_PIN` 3214567e). The paragraph of `examples/exact3/PORTING.md`
  that begins "An independent audit reruns every claim" binds this
  response. Every count and hash here comes from a run on that
  compiler.
* `check.sh` takes its tools and trees from the environment (`LASER`,
  `CARGO_TARGET_DIR`, `RUST_TREE`, `K_PIN` and the toolchain
  variables). `git grep` finds no lane or home path in any tracked
  file of the crate apart from Markdown. No K source is generated
  from Rust at build time. `./check.sh build` with `RUST_TREE` unset
  built the K library for native64 and wasm32 with Lean.
* `coverage.csv` has one row for each of the 28 Rust files under
  `rust/game/audio`. 24 are at rung 3: 12 complete, 2 partial
  (`mixer.rs`, `sound.rs`, each naming its remainder) and 10 replayed.
  The 4 web files are untouched at rung 0. `check.py` requires every
  partial row to say `Remaining:`.
* R9 to R13: the check fails when an entry is skipped or its answer
  is ignored (F3). The adapter has no serde derive. Seven parsers are
  compared on a million generated inputs each. Limits are compared as
  results (`large.sh`, F1). The base copies are byte-identical to
  snapshot 007 (F4).

### Final reproduction on update 7

The final clean `./check.sh` of 2026-12-15 ran on Linux x86-64 and
passed (exit 0, 886 s, 8.4 GB peak resident):

* 149 of 149 K cases on optimized native, ASan/UBSan and Pilot, and
  149 in Wasm. Both 96,000-frame example digests matched
  (`0x747643874a81c314`, `0x686a4f375328f7fb`).
* Lean approved 2,529 of 4,204 sites and verified 323 of 522
  functions, with 2,161 diagnostics and one counterexample (the
  private core helper called directly, as before).
* Stock and overlay each passed 134 tests. The dependent music crate
  passed 4 tests on each side.
* 36 large-input lines were equal, with no panic.
* Seven parsers matched on 1,000,000 generated inputs each.
* 98 of 98 adapter entries were rejected when they return early, and
  98 of 98 when their answer is perturbed.
* 109 of 109 targeted mutants were refused on all three arms.

The run's record is [evidence.json](evidence.json). `npm run check`
in the Laser root exceeded its 60-second gate on the shared host (ref-check:
`spawnSync python3 ETIMEDOUT`). Its four commands passed one by one:
budgets, caps tests 22/22, issue format, and ref-check with 0 errors
in 337 LLP documents. No macOS arm64 machine was available.

## Round 5: what Rust still owns (compiler 3214567e)

### Review items from WORKAROUNDS ("What 31 reviews found most often")

* R9 per entry. `oracle/bypass.py` now puts an entry guard in every
  function of the overlay copy. `AUDIO_ENTRY=name` perturbs every K
  answer made beneath that function. Each function that is seen on
  the stack of a K call must then fail one of its witness tests. The
  check passed: 103 of 103 functions reaching K refused, of 173
  functions. The first run found three entries that no test checked
  exactly: `Gain::new`, `Pitch::new` and `Mixer::filter_reads`. They
  survived because the tests compared only differences. The public
  test `count_answers` now checks their absolute values.
* R13: the vendored base copies are byte-identical to snapshot 007, as
  before.
* A limit below the binding's own. `Sound::grow` doubled a capacity
  past u32::MAX. Doubling is now capped at the larger of u32::MAX and
  the request.
* overflow-checks: the game workspace sets `overflow-checks = true` in
  every profile, release included, so stock and overlay panic alike.
  `f32::min` and `max` signed-zero ties: the port uses neither
  directly.
* Cached mutation results record hashes (see below). The check can
  pass, and does.

### mixer.rs: make_room moved to K

`Mixer::make_room` used to call `ga_room`, which sizes K slices. It
panicked with `mixer storage exceeds K slice` at 2^31 frames or 2^27
commands, where Rust succeeds. It also panicked with a
`TryFromIntError` text where Rust panics `capacity overflow`.
`ga_make_room` (mixer.lsrk) now computes every reservation over the
whole u64 range. Words past u64 saturate, and it names the arithmetic
panic Rust reaches first (`frames*2` before `SLOTS+commands`). The
adapter reserves exactly those sizes, in Rust's order, on the same
Rust element types, so Rust's capacity checks fire at the same
requests. The queue is reserved, no longer zero-filled. K's scratch is
warmed only where it fits; a render reserves it again. The render
buffers now use `try_reserve` where Rust does.
`oracle/large.rs` adds 11 `room` lines, equal on stock and overlay:

* 5 that succeed and then render, among them 2^31 frames, 2^27
  commands and 2^28 ticks;
* 6 overflows that panic with Rust's exact message.

The round 3 test `room_answers` puts make_room under the per-entry
control. `test_ga_make_room` probes each guard and saturation on both
sides.

### Vectors for every mixer survivor

The mixer re-sweep found 8 survivors. Seven were real gaps: the K
vectors never filled the 256 slots, never carried a filter across
renders or through a rebuild, never summed three voices, never
seeded a fault, and never held frames after a shift while a voice
ended. `oracle/scenes.rs`, built against the debug stock mixer, writes
24 K tests (`oracle/scenes.lsrk`) from four scenes under six seeds:
none, ReverseOrder, MixIdleSlots, DropSilently, FilterForgets and
RebuildRestsFilter. Each test checks two render digests, the
span, drop and late counts, the work counters and the queue. The
overlay writes the same file, and `round3.sh` compares both with the
committed copy. Each of the seven mutants now fails a scene. The
eighth (`>` to `>=` on the peak meter) is an equivalence: the peak
word holds only +0 or a value with its sign cleared.

### Sweeps recorded with their hashes

`oracle/sweep.py` sweeps with `--fast` (the Pilot runner), `--max 40`
and `--jobs 2`. For each file it records the counts, the pin, the
file's sha256, one hash over everything else the sweep reads (the
other joined K, the vendored K, the vectors and the scripts) and the
raw table with its sha256, under oracle/sweeps/. `check.py` calls
`verify()` instead of sweeping. It fails on any changed hash, any
pin other than the current one, a table that disagrees with its
counts, or a survivor missing from mutation-survivors.tsv. Because
this round changed the shared vectors, all 19 files were swept again
under 3214567e: 648 seeded, 624 refused, 0 timed out, and 24
survivors, all documented.

### Coverage and the remaining capability

The four web files moved to the web lane's `web/coverage.csv`.
`check.py` asserts that the two tables split the Rust files between
them. This table has 24 rows (10,199 lines), all at rung 3: 12
complete, 2 partial and 10 replayed. mixer.rs and sound.rs stay
partial for one reason: a K slice length is u32. The lane's
BLOCKERS.md names that capability, with the repro
`repro/wide_slice.lsrk`. It holds back 254 of mixer.rs's 1,013 lines
and 197 of sound.rs's 715.

### Final check

`./check.sh` of 2026-12-16 (16 min 13 s, 8.4 GB peak) passed every
stage up to the table check. That check then failed: a partial row
lacked the literal `Remaining:`. I fixed the note and reran
`python3 oracle/check.py` on the same run's logs. It passed:

* 174 of 174 K cases on native -O3, ASan/UBSan and Pilot, and 174 in
  Wasm. Both example digests matched.
* Lean approved 2,544 of 4,227 sites and verified 323 of 523
  functions, with one counterexample: the private core helper, as
  before.
* 134 tests on stock and 134 on the overlay; 4 on each side for the
  dependent music crate.
* 47 large-input lines equal.
* Seven parsers equal on 1,000,000 generated inputs each.
* 99 of 99 bypasses and 99 of 99 answer faults refused. 103 of 103
  functions reaching K refused under an entry fault.
* 109 of 109 targeted mutants refused on three arms.
* The cached sweep record verified: 19 files, 624 of 648 refused.
