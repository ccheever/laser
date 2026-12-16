# Fourth independent audit

The audit found no answer mismatch. It reproduced a broken vendor
check and three gaps in the controls. The counts below apply to
individual paths. All 14 source rows remain partial and the three
Rust test rows remain replayed at rung 2.

## F1. Vendor drift

The integrated checkout at aa4e82d684 reproduced the assertion for
vendor/num/piece.lsrk. Commit 4161e5e638 copied piece.lsrk,
num/records.lsrk and plan/analysis/authority.lsrk from their upstream
directories. The full checkout checks all 178 vendored K files,
including the three outside the joins. The seven base files match
snapshot 007. The standalone build checks the committed base hashes.

## F2. Even cancellation lists

Before the new cases, the auditor's shorter sift loop passed the sole
focused case. It now fails two of four cases on the three-arm replay.
[The cases](oracle/cancellations.lsrk) include both orders of [1, 2],
a singleton, duplicate tickets, the maximum ticket and ascending
three- and five-element inputs. Those last two expose wrong child
arithmetic found in the new sweep. [Rust probes](oracle/path_cancel.rs)
issue two capabilities, visit their resources in both orders, close
them and check both the prepared list and the list taken after install.
The plain and sending Books must each fail when the wrapper reverses
the actual output slice while keeping the success flag.

## F3. First append

The auditor's changed guard passed the original focused case and now
fails test_cd_first_append. [The mode vectors](oracle/transitions.lsrk)
cover indices zero, one, two and the last representable increment.
[The caller test](oracle/path_projection.rs) installs a cached aggregate,
checks chunk count and reads the previous aggregate after installation.
One control corrupts the count. Another changes only the invalidation
bit at index one. The latter must fail cd_path_page_install.

## F4. A call whose output Rust discards

A scratch overlay called K on a clone and used sort_unstable on the
published list. Recomputing the overlay pins changed exactly lib.rs
and mutations.rs. Both wrong callers ignored the reversed K answer.
The [behavioral gate](oracle/adapter/checks.py) rejected that overlay
because the deliberately corrupted call still passed.

Every observed binding has an early-return check and a separate result
or state control. The 60 ALTER controls and 69 independent changes
overlap on 17 entries. For mutable buffers, change bytes, offsets,
indices, tickets or counts. For write-only methods, simulate success
while leaving state unchanged, then check the next read. Predicates
and selectors return their answer directly. Public vector emission
and private trace comparisons also detect wrong answers when the
Rust process returns success. Direct control tests cannot fill in a
missing path. The const viewport constructors are Rust with direct K
comparisons, as recorded in coverage.csv. The single dependent entry
remains cd_failure_new.

## Other observations

- The decoder now compares adjacent sorted names once. On a decrease
  it heap-orders name offsets in the recoverable key column, compares
  successive maxima and restores offsets in wire order. It takes no
  extra allocation. The tests cover separated duplicates, sorted and
  unsorted inputs and every returned offset. The release scale test
  checks the audit's 4,000 and 9,500 unknown names in both orders.
  See research.md for paired measurements and remaining costs.
- Live reservation now maps both a failed K call and a returned false
  to CoreFault::AllocationRefused. A separate test uses a 256-byte K
  arena and checks a previous live ticket after refusal. Member issue
  preparation uses fallible Rust reservations and returns CoreFault on
  a refused K permutation. Infallible constructors and other allocations
  can still panic. Very large slices remain outside the comparison.
- The poll step uses the Rust build's checked addition at the overflow
  boundary. K wraps when checks are off. The original and installed
  probes run with checks on and debug assertions off, then the inverse.
  They check the sequence, deadline and Value after wrapping or a
  caught panic. The clock oracle compares NaNs by class and all other
  results by bits.
- Four fresh sweeps used 40 faults per file and at most two jobs.
  [The inventory](oracle/sweep-hashes.json) protects the current
  replay inputs and the retained compiler-specific records. See
  [the reproduction guide](README.md#mutation-audit) and
  [the equivalences](mutation-survivors.tsv) for the counts and the
  ambiguous operator on kept.lsrk line 132.

## Clean checkout results

The clean archive 1299733d44 passed ./check.sh all. Pilot, sanitized
native and optimized native each passed 352 tests. Wasm passed
117 portable tests and 352 full tests. All 84 permanent edits
were refused. The original and installed builds matched 38 fixed
observations. The release comparison matched 21 million generated
cases in 21 families with shared inputs. The overlay passed 10
core-data and 32 core-fetch tests. Each of 112 bindings has an early
return and a result or state control. The dependent only exercises
cd_failure_new. Lean approved 2,655 sites in the data library with
1,572 residual checks, 70 with 50 residual in the Book owner and
136 with 63 residual in the directory. The standalone K archive built
without Rust sources or lane variables.

# Third independent audit (historical)

The reviewer found no wrong answers in 3,000,120 generated and 46 directed
reader cases. The local clean build reproduced the two stale-tree failures,
first at digest.lsrk and then at engine/core/types.lsrk. Both comparisons
remain mandatory in the full checkout.

| Finding | Change and check |
|---|---|
| F1 | Republished the seven byte-identical files under base/007 and regenerated the manifest. The gate verifies the pinned inventory and hashes and compares every file to the newest snapshot present, even when an older snapshot has been removed. |
| F2 | Copied the 14 changed Plan files and Core types from the integration branch. The full checkout checks every vendored K file. None of those 15 changes alters the joined library. |
| F3 | On Darwin, native test invocations use xcrun's clang with its SDK linker, including the sanitizer runtime. This avoids the lld 21 SDK stub error. The pilot, optimized and ASan/UBSan arms are all required. The audit machine and its sanitizer stall were unavailable for retesting. |
| A, C, D | Reject a lone low surrogate and raw byte 31, accept the scalar before the surrogate range and raw space, and check both extremes of paired decoding and consumed lengths. |
| B, F | Accept CR and 1.0, reject FF and 1. at the scanner and object boundary. |
| E | Compare distinct deadlines and ties where the later operand wins on kind. |
| G, H | Compare a full triple with one extra word and a full destination with one missing slot. Check refusal before writes. |

The auditor could not execute A–H. In local focused replay before the new
tests, C, F and G survived and the other five failed. All eight failed
assertions with [the new tests](oracle/third.lsrk). They also run as
permanent seeds in [the gate](oracle/mutations.tsv). Long common prefixes
still make the object key check expensive. Keep Rust for shipping.

## Additional checks and ownership

The third audit’s [mutation inventory](oracle/mutation-pins.tsv) separates the
four newly sampled files from 25 inherited results. All 32 new edits
were refused. The combined sample has 224 edits. Four remain equivalent
after replay. NM11 is from a separate campaign.

The runtime probes change a successful result for each terminal owner
operation, the default, the schema and the projector. Each must reach
a failed assertion through the installed caller. The existing early
return controls remain separate. Digest checks run before probe injection.
The unmodified dependent still reaches only cd_failure_new. This leaves
the 14 source rows partial and three test files replayed, all at rung 2.

K owns the terminal row IDs, membership, sample bytes and replacement.
The stored runtime callback and a stable borrowed slice remain in Rust.
The generated host refuses slices larger than i32::MAX. The separate
owner test checks invalid UTF-8, untouched output on refusal, high
counters, field boundaries, repeated and shrinking replacements and
session isolation. See [the measurements](research.md) for the memory
cost and the time comparison. Earlier audit sections below describe
the revisions examined at the time.

# Core data response to the second independent audit

The second audit examined f871cbfb9. The current coverage remains 14 partial
sources and three replayed tests at rung 2. Keep shipping Rust. The first
audit's response follows as history.

## Evidence for the second audit

I ran the four new K regressions against the old implementation first.
All four failed in the Pilot, optimized native and sanitized native arms.
Commit 8ab85160d records the inputs before the implementation change.
[The Rust probes](oracle/second.rs) vary the same inputs in 15 ways.
[The answer file](oracle/audit.txt) retains all 38 observations from
both rounds for replay against original Rust and the partial overlay.
[The K regressions](oracle/regression.lsrk) run without the Rust adapter.

| Finding | Repair and check |
|---|---|
| F1, E01 | For an unrecognized field the poll now checks list element presence while constructing the zero value. The `other` probe checks both a missing descriptor and an empty list with a valid element type. |
| F2, E02 | The conformance requirement follows the default through nested records. `nested` checks both shapes. Missing surface values retain Rust's separate zero semantics. An invalid first field also prevents emission of the following timestamp. |
| F3, E03 | All interpreted fields share one input list. K takes the minimum nonzero maximum. The delivery probes try limits (1,3), (3,1), (2,3), (1,0) and (0,2) with two elements. |
| F4, E04 | Window observation uses field names regardless of root kind. Page projection still requires a record. A String choice named hasFocus exercises the no-change-argument, unchanged, changed and projection cases. |
| F5, NM8 and NM12 | The cache accepts exactly two items at a limit of two and refuses three with the expected program counter. Empty samples require a list element descriptor. Both mutations are now permanent seeds in [mutations.tsv](oracle/mutations.tsv), as are NM1 and NM2. The direct tests exercise both sides of depth 32 for parsing and typed decoding. |
| F6, Q1a–f | The three path tests in oracle/path_*.rs invoke the installed Rust callers. The check requires the eight formerly control-only bindings and finite to execute here. It separately forces each entry to return an error and changes successful answers one at a time. That includes changing the seal bytes and turning a valid page landing into a miss. Each change must reach an assertion. Direct wrapper tests remain separate. [Installed source hashes](oracle/expected_overlay.json) also protect unexercised branches against a change to an adapter body. |
| F7, E05 | Each closed JSON object gathers its immediate children's key offsets into reusable storage. A heap sort compares decoded scalars, then adjacent keys are checked for equality. This bounds comparisons by O(n log n) and leaves input order intact. The 64-key test checks the comparison budget. [The release probe](oracle/wide.rs) tests escaped duplicates and times valid 2,000- and 20,000-key objects against the original Rust parser. |
| F8, E19 | Refreshed base to 006, including fields for the decimal reader. Removed the private leading-plus workaround, updated shared Plan and engine sources and retired the deleted trig file. The check prints snapshot matches, compares the pinned base inventory and digests, and compares all vendored K files with sibling sources when available. The platform test compares upper and lower case for every Unicode scalar with the pinned Rust toolchain. |

## Final rerun

The [Update 6 results](research.md#verified-update-6-run) use the
current compiler and the [raw evidence](evidence.json) from a clean
archive. All 336 replays passed in each arm and in Wasm. All 74 seeds,
71 entry skips and nine altered successful results were rejected. The
20,000-key medians were 12.758 ms in K and 3.137 ms in Rust. The
quadratic scan is gone. The remaining time gap prevents adoption.

## Limits of these checks

The old exported case function disagreed with Rust on 20 lowercase and
21 uppercase inputs. The new table matched all 2,224,128 scalar mappings.
The native scalar page helpers now cover the 32-bit boundary. Retained
arena indices, generated slice lengths, packed Plan offsets and some
bridge conversions still require representable inputs. Larger native
workloads may panic at a conversion. Coverage stays partial for these
paths. The direct wrapper controls, injected probes and dependent tests
do not establish whole-crate integration.

---

## First independent audit, historical response

The December 15 audit refuted seven complete rows. I withdrew all seven.
[Coverage](coverage.csv) now has 14 partial sources and three replayed
test files at rung 2. The shipping implementation remains Rust.

## Reproduction

The auditor's scratch checkout was on a different host. I reconstructed
the reported inputs in [audit.rs](oracle/audit.rs) and
[local.rs](oracle/local.rs), captured [the original Rust answers](oracle/audit.txt)
and committed them in 5bb3afe0e before repairing the implementation.
The old overlay disagreed on 11 of these 23 observations. The failing
rows were 01, 03, 06, 07, 10, 11 projection over the limit, 12, 13, 14,
16 with positive infinity and 26. Both the reference and the repaired
overlay must reproduce all 23 rows on every full check. Large record
comparisons retain the output length and a rolling checksum. Other
records retain all bytes. This reruns the reported failures and selected
controls from the audit, which had 75 assertions in total.

Run `./check.sh all` as described in [README](README.md). The
[run record](evidence.json) separates the original suites, additional
probes, controls, differential runs and mutations.

## Findings

| Finding | Change | Regression check |
|---|---|---|
| F1 | K derives delivery field shape and permitted choices from the type and field tables. A missing element type refuses even an empty list. A nonstring type accepts only the empty list. | 01–05, test_cd_delivery_shape, generated delivery |
| F2 | Check depth before processing an absent leaf. Start the separate zero-value walk at its own depth. | 06–09 cover absent leaves at 33 and 32 in both projection and validation. test_cd_surface_zero_depth checks the separate expansion limit. |
| F3 | Identify the root by its JSON node so unwrapping Option preserves the linked flag. | 12–13 with default and explicit activities, generated activities |
| F4 | Apply the inclusive 16 MiB guard at validation. Direct projection can parse larger objects. | 11 compares validation and projection at 16,777,216 and 16,777,217 bytes. |
| F5 | Accept a leading plus and three hex digits in a four-byte escape, as Rust's radix parser does. | 10, test_cd_quad_sign, generated JSON |
| F6 | Require a list element type when decoding a present array, including an empty one. | 14 and the valid empty arrays in generated JSON |
| F7 | Keep marker presence separately from its IEEE bits in the poll state and wire record. Preserve sequence advancement on conversion refusal. | 16 with absent, negative zero, both infinities and NaN, test_cd_poll_option_and_nested_zero |
| F8 | K inspects actual read cells before requesting root data. An all-local join leaves the callback untouched. | 26 checks zero calls and unchanged order for cell 3 below ten local slots. test_cd_need_roots covers the other side. |
| F9 / M1 | Seed removal of the validation guard at its new location. | test_cd_surface_budget and the full-size inputs in 11 |
| F10 / M3 | Seed a 33-word viewport scan. | test_cd_hinge_height changes only word 33 and verifies the old and new samples. |
| F11 / M6 | Seed rejection of a list exactly at capacity. | test_cd_delivery_capacity, test_cd_delivery_shape and 04–05 |
| F12 | Removed every complete and rung 3 claim. Require each suite to retain its own runtime calls. Report extra probes separately. | expected_bindings.json, per-binding early returns, source restoration and coverage checks |
| F13 | cd_host_shape in K resolves record, element, choice and interpreted-field logic. Rust still supplies Plan metadata including raw maxima, nontext defaults, target settings, live facts and Value conversion. | 01–05, generated delivery, host default and schema tests. The row stays partial. |
| F14 | Replace the four eager 64 MiB buffers with 256-byte initial storage and checked growth only on CE_SPACE. Discard intermediate output and keep poll words unchanged on a retry. | 11 exercises repeated growth. test_cd_short_field_or_output and cd_control_poll_retry check shortage, exact capacity and a single sequence increment. |
| F15 | Follow target OS overrides. Use the native OS string only with native std. Wasm uses the web value from the Page contract. Other native no_std platforms supply no platform and K refuses that field. | test_cd_host_invalid_shapes and cd_control_platform compare the web value with Page::field and check the empty case. The full overlay ran only on native macOS. |
| F16 | Retain the original two Rust const constructors. K equivalents run separately in a diagnostic probe. | cd_trace_const_viewport constructs a const point sample, uses the original environment constructor and compares both packed results. |

## How to interpret the evidence

- The original core-data and core-fetch suites precede private probes.
  The dependent reaches only cd_failure_new. The partial overlay still
  needs the Rust host, transaction and borrowed value interfaces.
  In particular, Rust enumerates root callbacks eagerly after K requests
  nonlocal root data. General callback scheduling remains open.
- The check records one forced early return for each distinct binding
  exercised across the five groups. A missing trace, unexpected success
  or missing skip marker fails the check. The direct binding controls
  cover otherwise unused wrappers and earn no integration credit.
  No adapter uses a serde derive.
- Seeded generators compare one million inputs per reported operation.
  Some share the same input stream. Original Rust decides whether bytes
  decode before a view is collected. In-memory finiteness has its own
  comparison. The header policy counter counts positive policy matches.
  The other counters measure successful parses, matches or predicates.
  These checks do not establish exhaustive equivalence.
- The independent mutation sample in oracle/mutations covers all local
  implementation files. The 336 seeded changes yielded 305 initial
  refusals and 31 accepted edits. Repeated tokens expand the latter
  to 36 positions. Of those, 23 fail the expanded tests and 13 have
  [individual equivalence arguments](mutation-survivors.tsv). No
  timeout was reported. Initial refusals can include build failures.
  The 66 faults in the main check must actually fail a test.
- The adapter still uses 32-bit indices and slice lengths. It supports
  bounded Plan inputs. Oversized native IDs, table offsets, or snapshots
  can exceed the bridge representation and some conversions can panic.
  The poll lookup uses 64-bit resource identity. A checked conversion
  elsewhere is not a proof of native usize equivalence. The owner,
  sweeps, reload and general Value boundaries remain experimental.
  Neither hosted Wasm nor full no_std integration was verified.
