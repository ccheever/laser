# Web events on compiler 3214567e

Keep shipping Rust. Of 13 assigned files (3,675 Rust lines), five
source files have complete K implementations. None has passed the
package and dependent gate. The independent audit was supplied by
the coordinator. This lane convened no additional reviewers.

| Highest rung | Status | Files | Rust lines |
|---|---|---:|---:|
| 2 | Complete source | 5 | 957 |
| 2 | Partial source | 3 | 1,139 |
| 0 | Replayed tests | 3 | 267 |
| 0 | Partially replayed tests | 2 | 1,312 |

There are no rows at 1, 3 or 4. File sizes include the portions still
in Rust. See coverage.csv for individual ownership and status. The five
complete sources are events, press_haptic, press_rows, shortcuts and
tooltip. The new complete row is events.rs. K owns handler ordering,
event parameter checks, gesture decoding, lowering and emission. Rust
converts plan rows and preserves returned strings for static references.
The reach and row template implementations live in other source files.

The policies now use tagged manifest values and retain indexes into
their own tables. K checks the schema and returns bytes or a refusal.
The page and facts owners apply the results.

## Differential evidence

The rustc 1.100.1 reference at fa6a2bcc regenerated 2,028 observations
byte for byte. All 2,085 checks passed on optimized native, ASan/UBSan,
Pilot and wasm32. Two census consumer tests passed on the same paths.
Eight provider and trace examples passed separately. They demonstrate
the remaining dependencies and are excluded from the differential count.

On both targets Lean approved 1,323 of 1,706 sites. The remaining 383
keep runtime checks. Three dynamic production needles and one replay
needle have same-length negative examples. The audit found no duplicate
declarations or coverage paths, f32 literals or signed 64-bit slices.
The largest fixed numeric arrays were 92 bytes in production and
20,593 in the replay. All six base files match snapshot 007.
The driver checks that every named file ran to completion under
the compiler's version 2 test report.

A million trials each compared hook edits, target decoding, shared
route segments, focus escaping and ambiguity messages. Two more sets
of one million compared the shortcut and tooltip policies, including
799,597 and 786,464 refusals respectively. Another million compared
numeric answers and refusal text on 250,000 unsigned integers, 250,000
negative integers and 500,000 finite binary64 inputs. A separate million
varied route plans including aliases and multiple fallbacks. The first five
checks include reconstructed Rust operations as detailed in research.md.
The policy references use the original Rust derives only in the oracle.

The seeded event tests compared 1,020,000 gesture programs and
1,020,000 control inputs. They exercised all byte tags, truncation,
valid string indices, close spellings, empty values, invalid UTF-8
and controls. The plan generator stays within the plan loader's
string-ID contract. The host requires a valid plan.

The tests rejected 39 binding bypasses, skips of five generated
operations and the policy reader, and 37 direct adapter faults.
These include substituting every public event entry with its original
Rust implementation. The direct test compares original and adapted
answers in the same process and requires specific K calls inside
each invocation. It rejected the original Rust install function
separately. Each of ten reviewer mutations failed a named assertion.

The sweep reran only command_walk, event_view, focus_view and ink_view.
It rejected 151 of 160 changes. The nine equivalent changes are
documented in mutation-survivors.tsv. Across 22 files the ledger
records 838 rejected and 18 equivalent changes from 856 seeded faults.
The unchanged 18 results retain their original pins and input hashes.

## Integrated checks

| Suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Full exact-static-web | 1,040 | 44 | 250 |
| exact-web-routes-check | 86 | 5 | 21 |
| Four assigned targets, including hourly cases | 32 | 4 | 0 |
| Hourly subset | 2 | 2 | 0 |
| Command unit tests | 9 | 0 | 0 |
| Native controls | 49 | 0 | 0 |

Counts overlap. The trace recorded K calls for 31 of 36 assigned
test threads, eight of nine command tests including both popover
cases, and 46 of 49 native controls. No unchanged test was given
a dummy call. The three replayed rows cover both cases each in
dialog_commands, dynamic_controls and dialog_popover_tests.

The four assigned failures are a 7,138-byte draft against the 6,916
limit in web/ratchets/draft.toml and three publication comparisons.
The dependent fails two missing-record checks, a split byte delta,
the hostless keyboard comparison and the tabs source ceiling. The
full web suite includes browser fixtures missing playwright-core.
No dependency was installed and no recording or bound was changed.

The first linked mechanism matrix reported a TextColor error on
native-readonly + design-mode at web/tests/mechanism_matrix.rs line 208.
The identical executable passed the exact case on a second run with
2,694 accepted cases and seven unsupported cases. The original failure
stays in the total. See oracle/failures/web.txt and oracle/matrix-repeat.txt.

The unmodified stock control reran the failing cases. The prior 43 web,
five dependent and four assigned failures recurred by name and panic
location. The matrix case passed in stock Rust too. The cause of the
first failure remains unresolved. The 89 assigned publication-change
lines and the draft size matched after sorting. This comparison covers
the reported diagnostics. It cannot rule out other changes in
the output.

Both `./check.sh check` and `./check.sh report` exited 3 for web,
dependent, hourly and assigned. The checkpoint command
`./check.sh rung2-report` exited 0. In the earlier audit, removing the
install trace in a private copy made the checkpoint check exit 1.
See AUDIT-RESPONSE.md,
evidence.json and oracle/failures for commands, traces and output.

An initial Update 7 run failed E0432 when the standalone test included
src/events.rs without the library root. The converter now belongs to
the events module and the library re-exports it for group siblings.
See oracle/failures/update7-test-import.txt. No test was modified.

The direct and linked builds use separate Cargo build-script targets.
An earlier linked attempt reused a stock script and failed with E0463.
See oracle/failures/update6-stock-build-script.txt. The provider
examples use the regions reader and its unchanged private comparison
helper from regions/bytes.lsrk.

## Remaining ownership

The following spans include functions that already make decisions in
K. They bound the area that relies on the missing capability. They
do not measure lines still written in Rust. The minimal K consumers
in repro demonstrate which results vary. The provider checks use the
merged census, regions and windows implementations where available.

| File | Affected spans | Share | Required capability | Reproducer |
|---|---|---:|---|---|
| web/src/commands.rs | 73–128, 133–223, 239–301, 396–421, 449–461, 543–588, 647–674 | 323/819 (39.4%) | Cold root and module tables plus a session committing captures, aliases, ordered refusals and publication effects. | commands.lsrk |
| web/src/focus.rs | 7–59, 76–131 | 109/200 (54.5%) | Scoped constants, computed ID spellings, alias state and live inclusion. | focus.lsrk |
| web/src/destructive.rs | 8–104 | 97/120 (80.8%) | Live snapshot, route, writable-slot, inclusion and scoped value results. | destructive.lsrk |
| web/tests/draft.rs | 11–15, 50–64 | 20/64 (31.3%) | An engine and byte-budget test path that actually visits the event implementation. | tests.lsrk |
| web/tests/events.rs | 168–175, 934–976, 978–979 | 53/1248 (4.2%) | A test path through events for the loopback, engine scroll and imported synthetic reach checks. | tests.lsrk |

For events.rs under tests the last two lines name the imported reach
module. The body of its synthetic check belongs to support/reach.rs
and is excluded from the count. The unchanged tests do not call this
group on those paths. Each path must exercise an observable event result to earn replay.

The shared active walk and plan view are in use. NOTES.md lists the
remaining provider results. web_view_literal only recognizes Str followed
by Return. Other expressions can lower to a JSON string and still need
the props provider. Scoped evaluation and ordered publication depend on
the sibling owners.

## Assembly and repository checks

On 03cc742837, explicitly listing the base JSON sources in order
resolves the collision with active's markdown/json.lsrk. The events
and lead subset joins pull in active and fail five store cutpoint
checks. The same five fail with active alone on both targets. See
active-control.json and repro/active_control.py.

The 42 groups in GROUPS.tsv plus shared assemble into one
unit. Both ready and all used the same 690 sources and verified on
native64 and wasm32 with 43,672 approved sites and 19,068 residual
checks. The 41-group control excluding events failed on native64,
beginning with web_chunks_analyse. The old images import now resolves
locally in all three assemblies. The lead assembler's checks for
smaller subsets still fail, so oracle/join_check.py exits 1.
See join.json and import-control.json.

The repository check exceeded its 60-second budget. Its components
passed separately, covering seven budget categories, 22 caps tests,
issue formatting and 2,305 references in 337 LLP documents with zero
errors or unchecked references. See oracle/repository-checks.txt and
oracle/failures/repository-current-timeout.txt.

## Timing and adoption

K took 91.35% longer at the median for the five publication paths
combined. The fourth and twelfth of 15 paired differences were +50.00%
and +226.08%. The repeated Rust control shifted by −16.58%. Combined
process peak RSS was 34,095,104 bytes. The separate reachability,
focus and ink queries changed by +101.52%, −67.28% and +209.34%.
The event runtime alone took 610.26% longer. The isolated disposition
loop took 12.07% less time and excludes plan conversion and publication.
See research.md, page-baseline.json and baseline.json for the paired
measurements, control drift and memory limits. Keep Rust in production.
