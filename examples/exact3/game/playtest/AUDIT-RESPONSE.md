# Playtest response to the audit of d2b7df027

The Darwin reviewer confirmed the six complete sources, four partial
sources, three replayed test files and one unported namespace. The
review found no wrong result in the shipped K. Live AArch64 Rust
reproduced the arm profile, including the six signed-zero differences.
The following sections address the remaining evidence gaps.

## F1 — surrogate pair checks

[The Rust oracle](oracle/json.rs) now supplies the result and complete
refusal text for a high surrogate followed by U+DBFF, U+DC00, U+DFFF
or U+E000 as the second escaped value. It also covers a backslash
followed by n, with and without DC00, and a doubled backslash before
u0041. The accepted pairs include the endpoints U+10000 and U+10FFFF.
[Public requests](oracle/additional.rs) compare the actual checkpoint
replies. This catches accidental admission as well as a changed error.

Both N4, which admits U+E000, and N6, which ignores the escape letter,
fail test_pt_parse_72 and test_pt_parse_96. The raw tape expects keys
in input order, while the Rust map iterates in sorted order. The
successful tape fixture supplies name before op. The public check
also sends op before name as the reviewer did.

## F2 — the first owner key byte

[The owner fixture](oracle/stock.rs) takes the first two looks from
the seeded snapshot and a cap of eight. It compares an Entity with
index and generation 1 against an Instance with scope (1, 1) and an
empty key. Only the tag byte differs. Rust keeps the occluded Entity
and the actionable Instance at (50, 30) separate. With both tags set
to Entity it merges them. N7 skips the first byte in pt_same and fails
test_pt_owners_48. Both target profiles include the new rows.

## G1 — reproduction across coordinator merges

All 18 base files were recopied from snapshot 007, including the
three on the stale list. Their bytes also match 006. The check now
reports the newest matching snapshot and still requires the latest
published bytes. All game copies were refreshed from e8e8008207.
[Vendor verification](oracle/library.py) checks every local digest.
If a game module in the join changes upstream, substituting the newer
source must preserve both the production and guard joins exactly.
An unrelated change outside the selected definitions no longer
prevents an audit. The refresh itself left the previous join unchanged.

In scratch, the verifier accepted an isolated crate, a 006 label with
identical 007 bytes, and an unused sibling change. It rejected a
changed live ID-pass predicate and an edited vendor file.

The reviewer confirmed the Darwin linker override worked and observed
a separate macOS 27 sanitizer startup hang. I could not reproduce a
Darwin runtime problem on Linux. Update 7 native runs use the extended
timeout and record JSON status for every expected test. A timeout is
retried once. An invalidated or incomplete entry never establishes a
pass or a mutation refusal. The sanitizer arm remains mandatory.

## G2 — successful K calls with discarded output

[The result probes](oracle/outputs.py) modify a successful K output
after the ABI status check. They target scalar returns, record fields
or data written into borrowed buffers. Each required entry must have
a caller whose test fails or whose trace differs from stock Rust.
A marker proves that the change occurred. Timeouts and process crashes
cannot stand in for observed result changes.

[The two quote controls](oracle/cases.py) replace the quote adapter
in scratch. One returns stock Rust directly and fails the call gate.
The second unwraps a real K call and returns stock Rust. Its call
sites and trace bytes still match. Altering the first K output byte
leaves those bytes unchanged, so the output gate reports an unused
pt_quote result. The ordinary adapter propagates the change. These
checks cover one observable output per binding. They do not prove
every field is used on every path.

## Further work on partial files

[The drive encoder](drive.lsrk) now writes the drive header, recorded
input, event and final pin fields in K. The replay comparison uses the
same event layout. Rust lends scalar inputs and copies borrowed payloads
at K-selected offsets. The stock oracle supplies 30 vectors including
axis NaNs, signed zero, all pointer phases with and without rays, and
the recorded and plain forms of all seven input variants. The public
Data traits, caller-specific game, retained log objects, external
callbacks and I/O still belong to Rust. See [coverage.csv](coverage.csv).

The [per-file sweep](oracle/review.tsv) contains 709 refusals out of
713 changes. The four equivalent survivors are documented in
[mutation-survivors.tsv](mutation-survivors.tsv). The four changed
families each refused 40/40 on 3214567e. Two initial drive survivors
required testing buffer preservation after invalid lengths. The other
14 modules retain the 91ed8193 results, recorded individually in
[review-pins.tsv](oracle/review-pins.tsv).

## Clean archive results on 3214567e

The [full check](evidence.json), [standalone builds](oracle/standalone.json)
and benchmark passed from git archive e9541bd2d9 on Linux x86-64.
All 60,631 archived files retained their names, contents and modes.
The main check started with fresh build and compiler cache directories.
Both standalone targets used only committed K with both Rust source
variables unset. The benchmark reused Cargo output.

- Native64 and wasm32 each had 1,285 Lean approvals and 896 residuals.
  Platform and shared libm rounding agreed on all 23 inputs.
- The live Rust run matched 1,499 vectors. Seventy-two alternate owner
  rows brought replay to 1,571 vectors in 45 families. All 132 tests
  and two guards passed on optimized native, ASan/UBSan, Pilot and Wasm.
- All 196 selected changes failed named tests. None was invalidated.
  The 72 independent smoke mutations were refused. They form a subset
  of the per-file review.
- 10,010,000 generated comparisons matched across ten entries. This
  includes 500,873 parser errors. Separate checks covered 256 sign
  combinations, four long strings, two capacity panics and 30 codec
  window cases.
- All 19 original playtest cases reached K and passed. All 16 Drift
  cases passed and four reached K. The original cases matched across
  1,048 calls and 3,046,644 bytes. Another 36 calls and 11,045 bytes
  matched in the supplemental and provider cases.
- The 105 binding sites required 80 entries. All 80 early returns
  caused failures. Changing a successful result failed a calling test
  at 60 entries and changed the stock comparison trace at 20. Both
  quote controls were detected. All 138 local functions are statically
  reachable from both the runtime inventory and the replay suite.

## Previous audits of 71b5d2ab5

The two reviews covered the same implementation at 71b5d2ab5. The
corrections below use the coordinator tree at 513a16a27. The findings
are numbered as in the later review, with the earlier identifiers in
parentheses. The audit inputs landed in 0bb8453dc before the fixes.

### F1 (earlier finding 1) — opposite signed zeros

The union kept the later equal bound on every host. That matches the
reviewed x86-64 behavior. For AArch64 it gave the wrong bits on six
owner vectors. The mixed-sign rectangle pair from the review failed
`test_pt_owners_arm_zero` on all three test arms before the correction.

The binding now supplies the target's ordering of equal zeros. The same
K function selects the later operand on x86-64 and combines the signs
on equal finite bounds on AArch64. Lower bounds keep negative zero,
upper bounds keep positive zero. The clamp preserves an incoming zero.

Every replay runs the two complete owner profiles. The committed arm64
expectations reflect the six audited differences. The check requires
identical input bytes across profiles and restricts any differing words
to opposite zeros. It then compares the live stock Rust vectors byte
for byte with the profile selected from rustc's host triple. Separately,
`zero_bounds` compares the actual target binding to the stock resolver
for all 256 sign assignments across the eight coordinates. The Linux
run exercises the AArch64 data through K. A Mac rerun is still needed
to confirm the native Apple toolchain and the host's actual Rust output.

### F2 (earlier finding 2) — private parser above the line cap

A valid 65,537-byte string reproduced `TryFromIntError(NegOverflow)`.
The private parser had returned an undocumented line error which the
adapter tried to render as a grammar failure. K now enforces the byte
cap only at the public JSONL boundary. It checks private workspace
sizes using wide arithmetic. The generator submits every input to the
direct parser. `parser_edges` compares both decoded strings and public
replies at 65,535, 65,536, 65,537 and 1,048,576 bytes. The K replay
independently tests the exact public limit and short private loans.

### F3 (earlier finding 3) — stock Rust bypass

The required bindings previously came from the adapter being checked.
Removing a call could shrink the requirement. [The committed contract](oracle/bindings.tsv)
now fixes 104 call sites across 79 entries, including vendored K. A
scratch copy with stock Rust in place of the quote adapter fails the
site check on `json/encode.rs` and `pt_quote`.

The runtime check independently requires the complete binding set and
injects an early error at each entry. A second scratch build substitutes
the stock Rust quote function after instrumentation. The check requires
unchanged supplemental trace bytes and requires the same runtime gate
to reject exactly the missing `pt_quote` call. See `quote_bypass` and
`skip_rejected` in [the evidence](evidence.json).

### F4 — stale ID-pass rasterizer

The old copy dropped a vertex when the reciprocal of an infinite
projected w was zero. `test_pt_projection_0` failed in all three arms
before the refresh. The refreshed ID-pass code carries a separate
validity flag. The adapter now uses the published ID index for picks.
The stock oracle records every pick in three 8×8 scenes. The audited
projection covers 20 pixels, including ID 1 at (4, 4). The unit-w
control covers eight pixels. A flat triangle covers 32. The targeted
mutation restores the old reciprocal test and fails this replay.

All 18 published base files, including the license, matched snapshot
006 after recopying. The stale list named codec, number and radix.
Checks compare against the newest snapshot and the sibling game
sources, with a frozen digest manifest for isolated crate copies.

### F5 — gesture ID byte boundary

`test_pt_lease_byte_limit` checks 127, 128 and 129 ASCII bytes,
64 two-byte characters, and truncated UTF-8 below and above the byte
cap. A supplemental request presses right in a fresh session with each
ID. The exact 128-byte inputs must succeed. The trace compares the
entire result, including errors, with stock Rust. Changing > to >=
now fails the K replay.

### Earlier findings 4 and 5 — escaped controls and capsule detail

- M3 now fails `test_pt_parse_0`. Rust supplies both the status and the
  full diagnostic for a backslash followed by each literal byte from
  0 through 31. The grammar generator also emits a single backslash
  before random ASCII.
- M7 now fails `test_pt_protocol_detail_limit`. It covers 1,800 input
  bytes and zero state bytes, 1,799 plus one, both ways to exceed the
  cap by one, and a maximal input length.
- The later MD mutation was already rejected by generated inputs.
  `test_pt_schedule_axis_y` now rejects it directly. The later MF
  multiplication change is equivalent by range and is recorded in
  [mutation-survivors.tsv](mutation-survivors.tsv).

### Additional mutations

The first full seed-1 run reported two uncovered guards in each of
actionability.lsrk and parse.lsrk. It exited with a review failure.
The other 15 modules had only the four equivalent survivors below.

- `test_pt_owners_guards` checks a rectangle with an infinite endpoint
  and distinct owner keys where one is a prefix of the other.
- `test_pt_parse_unicode_edges` checks an escape with three, four
  and five bytes left, the first low surrogate in isolation, and the
  same low surrogate after a high surrogate.

I ran the full default sample again for each of the two affected
modules. Both refused 40/40. [The resulting table](oracle/review.tsv)
combines those reruns with the other 15 modules. I checked every
sampled location, source line and replacement against the final
implementation with the same seed. Of 673 changes, 669 were refused
and none timed out. Changing the decimal digit test cannot affect a
zero count because the function only returns a positive count or -1.
The three changes to channel masks each add an already-set bit.
[The equivalence notes](mutation-survivors.tsv) include these four
cases and earlier equivalent changes.

### Verification on the updated compiler

The [full check](evidence.json) passed in an archive of 15d9bf5a8 on
Linux x86-64 using compiler 91ed8193 and pinned Rust 1.100.1. All
49,122 files retained their names, modes and contents. The native
and Wasm [standalone builds](oracle/standalone.json) used the same
library hash with both Rust source variables unset.

- 128 replay tests over 1,498 vectors, plus two separate guards, passed
  on optimized native, sanitizer, Pilot and Wasm builds.
- 190 selected mutations caused named failures. The 68-change smoke
  subset of the larger sample also passed.
- 10,010,000 generated comparisons matched Rust across ten entries.
- All 19 unmodified playtest and 16 Drift tests passed. All playtest
  tests and four Drift tests called K. Skipping any of the 79 required
  entries failed a calling test. The additional stock quote control
  matched all 8,141 trace bytes and failed the runtime call gate.

Six source rows are complete, four are partial and three test files
are replayed at rung 3. The Rust namespace remains untouched. See
[the ledger](coverage.csv) for the host work and [storage limits](README.md#storage-and-failure)
for the single-slice limit, including very large gesture budgets.

The macOS audit also reported a missing offline x11rb index entry
and an SDK that ld64.lld could not read. The check documents the
cache prerequisite and asks Clang for the SDK default native linker
on Darwin. Native macOS validation is still pending.
