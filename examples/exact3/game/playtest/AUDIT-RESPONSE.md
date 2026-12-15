# Playtest response to both independent audits

The two reviews covered the same implementation at 71b5d2ab5. The
corrections below use the coordinator tree at 513a16a27. The findings
are numbered as in the later review, with the earlier identifiers in
parentheses. The audit inputs landed in 0bb8453dc before the fixes.

## F1 (earlier finding 1) — opposite signed zeros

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

## F2 (earlier finding 2) — private parser above the line cap

A valid 65,537-byte string reproduced `TryFromIntError(NegOverflow)`.
The private parser had returned an undocumented line error which the
adapter tried to render as a grammar failure. K now enforces the byte
cap only at the public JSONL boundary. It checks private workspace
sizes using wide arithmetic. The generator submits every input to the
direct parser. `parser_edges` compares both decoded strings and public
replies at 65,535, 65,536, 65,537 and 1,048,576 bytes. The K replay
independently tests the exact public limit and short private loans.

## F3 (earlier finding 3) — stock Rust bypass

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

## F4 — stale ID-pass rasterizer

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

## F5 — gesture ID byte boundary

`test_pt_lease_byte_limit` checks 127, 128 and 129 ASCII bytes,
64 two-byte characters, and truncated UTF-8 below and above the byte
cap. A supplemental request presses right in a fresh session with each
ID. The exact 128-byte inputs must succeed. The trace compares the
entire result, including errors, with stock Rust. Changing > to >=
now fails the K replay.

## Earlier findings 4 and 5 — escaped controls and capsule detail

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

## Additional mutations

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

## Verification on the updated compiler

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
