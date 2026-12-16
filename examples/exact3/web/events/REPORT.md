# Web events on compiler 335a4d45

Keep shipping Rust. Of 13 assigned files (3,675 Rust lines), four
source files have complete K implementations. None has passed the
package and dependent gate. The independent audit was supplied by
the coordinator. This lane convened no additional reviewers.

| Highest rung | Status | Files | Rust lines |
|---|---|---:|---:|
| 2 | Complete source | 4 | 212 |
| 2 | Partial source | 4 | 1,884 |
| 0 | Replayed tests | 3 | 267 |
| 0 | Partially replayed tests | 2 | 1,312 |

There are no rows at 1, 3 or 4. File sizes include the portions still
in Rust. See coverage.csv for individual ownership and status. The four
complete sources are press_haptic, press_rows, shortcuts and tooltip.
The policies now use tagged manifest values and retain indexes into
their own tables. K checks the schema and returns bytes or a refusal.
The page and facts owners apply the results.

## Differential evidence

The rustc 1.100.1 reference at fa6a2bcc regenerated 2,028 observations
byte for byte. All 2,077 checks passed on optimized native, ASan/UBSan,
Pilot and wasm32. Two census consumer tests passed on the same paths.
Eight provider and trace examples passed separately. They demonstrate
the remaining dependencies and are excluded from the differential count.

On both targets Lean approved 1,059 of 1,306 sites. The remaining 247
keep runtime checks. Three dynamic production needles and one replay
needle have same-length negative examples. The audit found no duplicate
declarations or coverage paths, f32 literals or signed 64-bit slices.
The largest fixed numeric arrays were 92 bytes in production and
20,593 in the replay. All six base files matched both 006 and the
new snapshot 007. After the integration merge, the independent gate
passed again with 007 and the updated census reader. The merged
checkpoint report uses that run for census and replay.

A million trials each compared hook edits, target decoding, shared
route segments, focus escaping and ambiguity messages. Two more sets
of one million compared the shortcut and tooltip policies, including
799,597 and 786,464 refusals respectively. Another million compared
numeric answers and refusal text on 250,000 unsigned integers, 250,000
negative integers and 500,000 finite binary64 inputs. A separate million
varied route plans including aliases and multiple fallbacks. The first five
checks include reconstructed Rust operations as detailed in research.md.
The policy references use the original Rust derives only in the oracle.

The tests rejected 39 binding bypasses, deliberate skips of the five
generated operations and the policy reader, and eight early returns in
the four complete adapters. The adapter test also refused the original
Rust install function with an exact byte match and no K call. Each
of the ten reviewer mutations failed a named assertion. These
probes overlap. They establish which sampled results depended on K. They cannot establish full publication
equivalence.

All 18 implementation files underwent kmutate with a private copy
and the affected tests from the committed replay. Of 696 seeded
changes, 687 were refused and nine were equivalent. No timeout or
unexplained survivor remains. Each equivalence is documented in
mutation-survivors.tsv. This is a sample of possible changes.

## Integrated checks

| Suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Full exact-static-web | 1,041 | 43 | 250 |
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

The unmodified stock control reran the failing cases. All 43 web,
five dependent and four assigned failures recurred by name and panic
location. The 89 assigned publication-change lines and the draft size
matched after sorting. This comparison covers the reported diagnostics.
It cannot rule out other changes in the output.

Both `./check.sh check` and `./check.sh report` exited 3 for web,
dependent, hourly and assigned. The independent `./check.sh rung2`
and checkpoint check both exited 0. Removing the install trace in a
private copy made the checkpoint check exit 1. See AUDIT-RESPONSE.md,
evidence.json and oracle/failures for commands, traces and output.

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
| web/src/commands.rs | 73–128, 133–223, 239–301, 396–421, 449–461, 543–588, 647–674 | 323/819 (39.4%) | A build-scoped action evaluation that uses the active walk and commits capture, aliases, ordered refusals and publication effects to one session. | commands.lsrk |
| web/src/events.rs | 158–177, 208–265, 275–341, 389–408, 522–537, 715–745 | 212/745 (28.5%) | A plan-backed publication interface that resolves payload spellings and supplies reach geometry and the outer row template. | events.lsrk |
| web/src/focus.rs | 7–59, 76–131 | 109/200 (54.5%) | A keyed site lookup returning the alias and constant expression for the current branch in the active plan. | focus.lsrk |
| web/src/destructive.rs | 8–104 | 97/120 (80.8%) | A live snapshot query supplying node ancestry and scoped value evaluation to the selection owner. | destructive.lsrk |
| web/tests/draft.rs | 11–15, 50–64 | 20/64 (31.3%) | An engine and byte-budget test path that actually visits the event implementation. | tests.lsrk |
| web/tests/events.rs | 168–175, 934–976, 978–979 | 53/1248 (4.2%) | A test path through events for the loopback, engine scroll and imported synthetic reach checks. | tests.lsrk |

For events.rs under tests the last two lines name the imported reach
module. The body of its synthetic check belongs to support/reach.rs
and is excluded from the count. The unchanged tests do not call this
group on those paths. Each path must exercise an observable event result to earn replay.

The required replies are described in NOTES.md. The new expression
records preserve the existing layouts. The active walk and ordered
effect publication across an entire build are still missing. These
are dependencies on sibling owners. The K compiler accepts the
consumer examples.

## Assembly and repository checks

On 549c1a092f events verifies alone and with embed, sanitize and facts
on both targets. The subset has 3,038 approved sites and 1,328 runtime
checks. The assembler resolved the earlier NumWidth duplication.
The 42-group build and the selection of 38 unheld groups fail on
native64 in the staged images.lsrk. The latter also pulls history back
in by import. The 41-group control excluding events fails verification
too. Its output begins with cutpoint details, so the recorded diagnostics
alone do not establish an identical failure.

Both assembled headers import web_assets_url_for from images.lsrk.
The assembler stages images/vendor/contract/lower/assets/images.lsrk,
which lacks that symbol and calls cl_text and cl_same without definitions.
The requested function is already in the joined body from images/paths.lsrk.
The minimal control reproduces LSR0102 at line 6 without any event code.
See join.json and import-control.json.

The repository check exceeded its 60-second budget. Its components
passed separately, covering seven budget categories, 22 caps tests,
issue formatting and 2,233 references in 328 LLP documents with zero
errors or unchecked references. See oracle/repository-checks.txt and
oracle/failures/repository-current-timeout.txt.

## Timing and adoption

K took 69.0% longer for the four complete modules combined. Across
15 pairs the fourth and twelfth ordered differences were +68.3% and
+70.6%. The repeated Rust control shifted by −0.24%. The process
including both paths and setup peaked at 26,984,448 bytes. The
haptic batch was the largest regression. The tooltip path alone took
77.2% less time. The web package used opt-level 3 with test dependencies.
The separate disposition loop took 11.6% less time on the repeat.
It allocates no heap storage and excludes publication. The earlier
shared-machine run had a 14.15% Rust control shift. See research.md,
baseline-shared.json, baseline.json and page-baseline.json for samples,
profiles, uncertainty and memory limits. Shipping parity remains open.
Profile marker input copies and output retries separately.
