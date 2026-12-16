# Apple Canvas lane report

The group reached **rung 2 on all five files** at Rust fa6a2bcc and K
3214567e. The integration branch was merged through aa4e82d684.
No rows reached rung 3. This pass kept all row statuses. K now
owns the session pump, command and error arenas and the presentation,
image, turn and input verdict messages.

| Status | Files | Rust lines |
|---|---:|---:|
| Complete at rung 2 | commands.rs, min_content.rs | 249 |
| Replayed at rung 2 | min_content_tests.rs, session_inputs_tests.rs | 274 |
| Partial at rung 2 | session.rs | 751 |
| Total | 5 | 1,274 |

Rungs 1, 3 and 4 have zero rows as their highest attained rung. The
portable archive has 436 approved and 270 residual Lean sites. The
worker has 182 approved and 25 residual. Both build without a Rust tree
and force-load together. K now owns detached revision loans, row metadata
and ranges, recorder retirement and acknowledgement policy, callback
selection and completion matching. Shared declarations stay with Apple.

## Verification

* 551 cases per target, split into 340 scalar and 211 extended cases.
  O3, ASan/UBSan, Pilot and Wasm all agree.
* One million cases each for validation, segmentation, roster parsing
  and styled measurement, plus 1,000,255 sealed lists checked at three
  boundaries, 1,024 retirement schedules and 1,024 comparisons with
  the original Rust pump. The driver checks 88 verdict messages and
  counter behavior under both overflow settings. Roster refusal comparisons
  check acceptance. The full serde_json diagnostics remain open.
* All 32 portable entries and 22 native methods reject skipped calls
  and default answers. Substituting the correct Rust answer after a
  changed K result also fails for five command and measurement entries,
  plus pump and message. The remaining live session entry points lack this
  independent substitution test. Eight deliberate seeds and six scalar bypasses
  also fail as intended. The 108 sampled mutations yield 105 refusals,
  three documented equivalents and zero timeouts. Only worker.lsrk
  was resampled this pass, with all 16 mutations refused. The six inherited results predate the new
  input hashes. See research.md for their provenance.
* The default library passes 42 tests. With Canvas enabled the three
  assigned cases pass. The dependent Apple tool passes three active
  canvas_2d cases and ignores two simulator cases as upstream specifies.
  Omitting records, width, turn, post or field lookup breaks the
  corresponding unmodified tests.
* The initial seven-pair benchmark measured 1.884 ms median K and
  1.479 ms Rust per million bitmap admissions. Both median peak
  resident sizes were 2,080,768 bytes.

## Blockers and handoff

* Stock and adapted unfiltered Canvas library both exit 101 with
  17 passes and 24 failures. There are 23 instances of "create this
  product with its selected canvas constructor" and one snapshot
  assertion "a canvas is refused and nothing is applied".
* The inputs wake profile exits 101 on both sides. E0425 names
  exact_clock_shown_create_inputs_dialogs. E0308 expects CoreDrawing
  and receives CoreEngine. Forcing Canvas configuration on the Apple
  tool also exposes E0308. These tests and dependencies are outside
  the group.
* session.rs needs the actual loaded engine and plan, typed scene and
  identity loans, capability-preserving channel and scoped settlement,
  native payload delivery, boot errors and precise roster diagnostics.
  The shared records alone cannot provide them. The lead needs to
  update the shared waiting inventory for the four raised rows.
  NOTES.md identifies the missing interfaces and the adapter's duties.
* Native owners cannot directly import executable siblings or take
  typed row slices. The build joins the lead's definitions in scratch
  and passes row words. The portable API imports the shared modules.
  The lane BLOCKERS.md links the [minimal case](repro/payload.lsrk).
  One 751-line file still needs an engine capability that survives
  across calls, including private identity and destruction. The native
  owner accepts scalar transport. It cannot take the typed loan directly.
  Large single-slab publications remain unverified.

The group check measures differential agreement. Its successful exit
does not promote the red Cargo profiles. See evidence.json for the
individual commands, feature-evidence.json for both Cargo outcomes,
research.md for earlier failures and mutation-survivors.tsv for the
equivalence arguments.

An additional metadata-only experiment enabled exact_canvas_measure
for Apple with an unmeasured exact_scene dependency. Both versions
reported E0609 on Snapshot.copied_side_rows. This mixed configuration
does not verify the full measurement build. The direct pump driver
enables measurement and compares counters in both overflow modes.

## Repository checks

On this pass the first npm run check stopped at "Gate exceeded its
60-second budget" and "4 check(s) failed in 60.17s." Budgets passed
in that run. The remaining components passed individually. The unchanged
gate then passed in 45.07 seconds with 22 regression tests, issue
formatting and 2,372 references across 337 LLP documents. The earlier
gate timeout after merging was 60.18 seconds. The current staged diff
passes the whitespace check. The earlier vendored shared.lsrk retains
the provider's trailing blank line.

After starting the full check, I changed how the report derives the
pump and verdict counts from the driver and moved trailing newlines
from three templates into their assembly code. I verified that the
rendered Rust driver and installed worker were byte-identical and that
the counts still matched the run.
