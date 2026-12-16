# Ownership and evidence follow-up

[The current report](REPORT.md) and [run evidence](evidence.json)
supersede the counts below. The five mixed rows retain their status.
The adapter now reads shared K rows for anchors, authored lines, pending
pins, drive plans and frozen content. Open Rust predicates, engine
resources, mutable derived public types and the facade still have Rust
owners. The [research notes](research.md) describe the integration
controls, arithmetic probe and historical mutation receipts.

# Third audit response (historical)

The independent review of 549c1a092f confirmed the claims in coverage.csv
and reported two evidence gaps. The reviewer found no differing result
on the unmodified code. I merged 03cc742837 and reran the work on macOS
arm64 with compiler Update 7. The independent Linux rerun had stopped
before the Wasm and manual mutation stages finished.

## F1. Snapshot identity at integration

I reproduced the failure on the merged tree before updating the vendor
directory. The build stopped with `AssertionError: vendor/base/006/cursor.lsrk`.
All five K files had the bytes of 007. Only INDEX.md differed. I copied
the published selection into vendor/base/007, updated the manifest, and
refreshed the game dependencies from the merge. I compared all 406 files
against their upstream sources. No private edits were made to the copies.

[The snapshot check](oracle/base.py) now requires the bytes to match
the latest published snapshot. An identical release with a new directory
name is valid. A scratch release numbered 008 with the same bytes passed.
Substitution of 004 text and a private edit each failed with
`edited or stale base`. The clean run used the repository's actual
snapshot directory without an override.

## F2. Shrink horizon, mutant N6

The old shrink replay passed 1/1 on the auditor's incorrect change from
`>=` to `>`. I extended [the Rust harness](oracle/shrink.rs) to record
one input at each tick 0 through 5 and first failure at each step 1
through 4. Each pair runs with both zero and one as the limit, since
Rust always performs an initial evaluation. These 48 additional vectors
include the exact cutoff, the preceding tick and the next tick. They
capture the probe log, shrunk horizon, number of inputs, their identities
and the failing hash. No second evaluation can mask the wrong first cut.

The original K passed both batches. N6 failed both
`test_sc_shrink_0` and `test_sc_shrink_32` on all native paths. The
[manual list](oracle/mutations.tsv) keeps the exact mutation. The K
comparison already matched Rust and remains unchanged.

## Resimulation input clock

The reviewer also found one wrapping addition left in the Rust delivery
adapter. Both speculative and committed deliveries now ask
[sc_resim_tick](run/rollback.lsrk) for the tick. The adapter only supplies
the starting tick and K's offset. The [test](oracle/protocols.lsrk)
checks offset zero, the last unwrapped value, wrap to zero, and the next
value. Checked addition failed `test_sc_resim_tick` with overflow at
18446744073709551616. The binding is required in the actual scenario
trace and is subject to a separate bypass test.

## Verification changes

[The parity gate](oracle/results.py) now checks Update 7's JSON report,
including the path, entry status, exact test names and terminal statuses.
An invalidated entry, missing test or compiler error cannot count as a
refused mutation. The driver passes a one-hour native timeout. On hosts
with an unversioned wasm-ld on PATH, the clang driver selects that linker
explicitly. I could not rerun the reviewer's Linux installation here.

[The incremental sweep](oracle/previous.py) compares the previous source,
vector and suite hashes, the test selector, the implementation bytes and
the exact K source selected for each file. A retained result carries the
compiler commit and binary digest from its own run. The normal sweep still
rebuilds all results without a previous checkout.

## Follow-up on partial files

K now stores private runner data in [nested records](types.lsrk). The
[storage tests](oracle/rows.lsrk) cover publication, counter deltas,
budget columns and screen snapshots. The [capacity tests](oracle/capacity.lsrk)
exercise malformed line stores and both sides of the 32-bit text limit.
A 24-byte prefix can now accept the last complete pair of hex digits
before the refusal sentinel. The [study](research.md) records the failed
first pass, the widened check and the remaining host responsibilities.

## Verified totals

Both targets approved 1,412 sites and retained 651 checks.
The suite passed 117 tests per path. The 43 control groups passed and all
188 manual mutations failed named tests. The combined mutation control
passed 132 tests per path. Across 18 files kmutate refused 652 of
667 faults, including compile failures. The other 15 changes have
[individual equivalence explanations](mutation-survivors.tsv). None timed out.

[The report](REPORT.md) gives the Rust comparisons, limitations and measurements.

---

# Second audit response (historical, compiler Update 5)

The review of 513a16a27 on Linux x86-64 confirmed the earlier five
repairs. This response covers the new findings. The implementation and
test changes use compiler Update 5 on macOS arm64. The independent
third check belongs to the coordinator.

## F1. Public FeedbackCoverage Debug

I added the reviewer's event and AudioCue at tick zero to
[the public API probe](oracle/feedback_probe.rs). Before changing the
implementation, equality failed with the following output.

```text
stock   FeedbackCoverage { events: [(1, Tick(0), "jump")], responses: {1: [(Tick(0), AudioCue)]} }
overlay FeedbackCoverage { events: [(1, Tick(0), "jump")], causes: [1], rows: [0, 0, 9223372036854775808, 0, 0, 0], used: 2 }
```

I removed the derived Debug from the private overlay. K supplies the
original type and field names and walks response keys in order. The
adapter passes those keys and each bucket's original response sequence
to Rust's formatter. This preserves caller-defined Debug implementations,
escaping, indentation, duplicate responses and the absence of unanswered
keys from the response map. An empty log and an event with no responses
do not acquire synthetic response keys.

The default check builds the probe against both crates and compares
complete stdout. It includes compact and pretty Debug, a cloned report,
a key with repeated responses, a response without an event, out-of-order
keys, control characters and Unicode. It requires runtime calls to K
and rejects a separate skipped call for each observed binding. The
private K tests also mutate the field labels and the ordered indices.

## F2. Feedback recording and report cost

The old implementation compared every key for each insertion and scanned
the entire response log for every event. [The K implementation](feedback.lsrk)
now maintains an AVL tree with stable response bucket numbers. K requests
the next opaque Ord comparison, attaches the new leaf, updates heights and
rotates nodes. Each event lookup visits one search path and reads only
the corresponding bucket. The host lends the backing vectors and typed
values. No Rust sort or auxiliary Rust map maintains the response index.

[The scale check](oracle/scale.py) compiles the same feedback module
used for integration with the stock optimization level. It inserts one
event and one response per distinct key, in increasing order, then
calls report(0). Every cause, event, tick and channel is checked. The
test counts Ord comparisons and fails above a logarithmic bound per
item. It does not assert wall time on a shared machine.

| Distinct keys | Correct rows per arm | Rust comparisons | K comparisons |
|---:|---:|---:|---:|
| 16,000 | 16,000 | 827,380 | 415,248 |
| 64,000 | 64,000 | 3,880,834 | 1,916,946 |

At 64,000 distinct keys the optimized run took 29.37 ms recording and
8.85 ms reporting in the K path. Stock Rust took 12.70 and 7.86 ms.
These are individual shared-host samples. The integrated probe compared
the public output byte for byte and rejected all 13 binding bypasses.

The K tests exercise all four rotation shapes, root and non-root changes,
parent links, stored heights, rejected insertions and sorted traversal.
As in Rust, many events sharing a large bucket may scan that group many
times. The policy check also scans its separate frame of policy rows.

## F3. Wrapped rollback offset (M2)

[The regression](oracle/regressions.lsrk) starts at u64::MAX with tag 9,
duration 2 and offset 1. The returned row must be [12, 0, 0], the next
tick 1 and the input cursor 1. A second call checks three adjacent
offsets around wrap. The clean audit group passed 5/5. Substituting
checked addition produced `FAIL test_sc_audit_rollback_wrap` and
`integer overflow: 18446744073709551616 outside Scalar(U64)`, 4/5.
The [manual mutation list](oracle/mutations.tsv) now contains this exact
fault. The public probe also advances the Rust scenario by u64::MAX and
requires the integrated rollback drive to match stock's enqueue tick [0].

## G1. Public Data implementations

I lowered [drive.rs](coverage.csv) to partial at rung 2. K owns
Drive::encode, the two decode sites inside scenario, plan expansion,
history and command progress. Generic callers of data::encode and
data::decode still use the original Rust Data implementations of Drive,
DriveInput, DrivePin and DriveHash. Those include nested readers, skip,
schema information and evolution through the core Cursor. A whole-drive
reader checking for trailing bytes cannot replace a field reader within
a larger record. The one-million-input differential establishes the
scenario wire results. It gives no credit for those public Rust traits.

## G2. Lean and compiler pin

The previous check skipped the residual comparison on a different
compiler. [The new gate](oracle/check.py) requires the compiler to match
[the reviewed baseline](lean-baseline.json) and checks both target counts
on the source-only, default and benchmark paths. Update 5 measured 1,396
approved and 649 residual checks on each target including the new AVL
and traversal code. The runtime wrap regression applies independently.

I tested the source-only build twice on a separate archive. With M2
the gate refused 650 residuals against 649 on native64. Restoring the
source and substituting a different baseline pin failed with
`review the Lean baseline for this compiler`. The [study](research.md)
breaks down the increase from 548 to 649 by function and records both
negative results.

## R13. Shared snapshots

I replaced 004 with 006 and checked the five published sources, including
text and number. [The snapshot check](oracle/base.py) prints every
matching version for every vendored base source and requires the newest.
In a scratch checkout it rejected 004 text in the 006 directory, then an
edited file that matched no snapshot. The restored text matched 005 and
006. The other vendored game sources were refreshed from the merge.

## Verification on Update 5

The [clean run](evidence.json) passed 109 tests on each of four paths
and rejected all 178 manual mutations. The stock and overlaid scenario
suites each passed 68 checks. The dependent playtest suite passed 19.
The first automated sweep found missing refusal cases for an invalid
parent and a mask of 16. I added both and reran the two affected joins.
The [final results](mutation-evidence.json) cover all 17 implementation
files. Of 627 changes, 611 were refused and [16 were equivalent](mutation-survivors.tsv).
No change timed out. The combined unmodified suite passed all 122 cases
on all four paths. [The report](REPORT.md) lists remaining ownership
and the distinction between replayed tests and complete source files.

---

# First audit response (historical, compiler Update 3)

The audit refuted the previous submission (57ddbe47c, Linux x86-64).
I marked drive, run/observe, sweep and why partial while repairing the
findings. The checks below run on the merged compiler 2f0700f0. The
coordinator decides the follow-up audit and rung 4.

## F1. Observation values and viewport

The old adapter converted values to strings and recomputed viewport
dimensions. In [the observation code](run/observe.lsrk), sc_observe_value
now renders integer and view IDs, float bits through base_display, booleans
and both Entity words. sc_target renders LookTarget. sc_look publishes
viewport width and height with the rectangle, safe area, size and verdict.
The adapter passes typed bits, borrows existing strings and uses those
returned dimensions. Render records, user predicate text and the external
engine's first-difference description still come from their owners.

The default check compares 4,105 float fields directly with Rust Display,
including both zeros, a subnormal, infinities and NaN. test_sc_audit_fields
checks the other forms and invalid values. The geometry and report vectors
compare the assembled answer. The viewport and boolean substitutions in
[the mutation list](oracle/mutations.tsv) must fail a named test.

## F2. Three surviving substitutions

I ran the new [regressions](oracle/regressions.lsrk) first. The two
unmodified tests passed. The independent substitutions gave these failures.

| Mutation | Input and expected result | Observed with fault |
|---|---|---|
| M1, omit right NaN guard | Union [10,10,20,20] with a rectangle whose right side is NaN. Right stays 20. Also check the left side. | FAIL test_sc_audit_rect |
| M3, zero on saturation | Left inset 1e10 at scale 1 must saturate to 2^32 as f32. Test the threshold and preceding float too. | FAIL test_sc_audit_rect |
| M6, checked tick addition | Start at u64::MAX. Release (tag 1) wraps to zero. Press (tag 0) also emits its release. | FAIL test_sc_audit_press, integer overflow at 18446744073709551616 |

The default check reapplies all three substitutions. A mutant must compile
and fail in its test family. The Lean check also rejects increases over
the recorded residual count for the same compiler pin.

The signed-zero note led to a separate failing test on this arm64 host.
Runtime Rust with black_box selected negative zero for min and positive
zero for max. sc_edge uses the target fact for that rule and preserves
the second operand on x86-64 as observed by the reviewer. test_sc_audit_zero
exercises both rules. The new run here covers macOS arm64.

## F3. Generated parser comparisons

[The generator](oracle/generated.rs) uses seed 0x5eed231100abcdef. Each
drive goes to stock data::decode and both K paths (contiguous and windowed).
Compare full re-encodings on success and error strings including offsets on
refusal. The K side uses sc_emit. No adapter derive encodes or decodes the
Drive envelope. The core InputEvent codec remains a dependency. The
generator composes nested events, arbitrary tags, bad counts, truncations,
trailing data, control bytes and invalid UTF-8. It also runs History::named
and drive_command against K, including non-Unicode OS arguments. Assertions
include the input and iteration. The default check records the measured
counts in [evidence.json](evidence.json).

| Entry | Success or recognized mode | Refusal or usage |
|---|---:|---:|
| Drive, same inputs through both decoders | 336,790 | 663,210 |
| History | 144,138 | 855,862 |
| Command | 205,545 | 794,455 |

Recognized modes include valid syntax followed by file or scenario errors.
The comparison includes those errors.

## F4. Skipping K

[The native gate](oracle/adapter/bypass.py) requires the committed binding
set to return at runtime. Passing stock-only Rust fails that gate. For
each observed entry a separate run omits K and returns Fail(9709). Require
the bypass marker, propagated error, failed process and no return for that
entry. A test that catches any panic originally accepted this fault. It
still runs in the main suite. Other callers witness its bindings. CLI
runs apply the same check. A separate [generated C control](oracle/paths.py)
requires replay to fail on an early return in each of the 141 scenario
bodies, including private helpers. The Wasm comparison checks pins and the
refusal text against the original example, then requires a skipped counter
increment to change the pins.

## F5. Widths and refusal fidelity

* sc_decode_window keeps absolute u64 positions and borrows up to 28
  bytes of the wire header at a time. sc_emit writes header, input and
  pin sections in packets. Individual encoded counts retain Rust's u32
  limit and panic text. Separate pin columns avoid a doubled loan length.
* sc_plan uses a u64 input cursor. Rollbacks lend up to 16,384 offsets
  at a time and advance the base tick on the last chunk. Only Wait returns
  0xfffffffe. Invalid tags, overflow and invalid loans use a distinct
  internal failure. Previously they all reported a portable wait.
* sc_worker, sc_capture and sc_fold operate on wide indices and steps.
  sc_merge_rank directs a stable merge by total error and original u64
  candidate index. Rust supplies the two index buffers, workers, engine
  callbacks and row reads.

test_sc_limits_large_cursor failed on the previous 32-bit limit. The
limits tests now check adjacent sizes, maximum encoded counts, an offset
beyond 4 GiB with exact diagnostic text, stride and rank ties, and distinct
wait and misuse results. These use continuation states and small loans.
They do not require a physical multi-gigabyte allocation. Ordinary data
also flows through the full adapter and the stock trace, ranking and
drive comparisons.

## Verification

The clean default run rejected 92 individual native bypasses, the Rust
fallback, 17 CLI bypasses and the Wasm no-op. All 40 manual controls
passed. All 173 substitutions failed a named test. Across 17 files, kmutate refused 612 of 627 changes with zero timeouts.
[The remaining 15 changes](mutation-survivors.tsv) are equivalent.
After adding tests I repeated the changed drive join and checked the
combined [sweep evidence](mutation-evidence.json) with a 118-test control.
