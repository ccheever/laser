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
