# Links group audit response

This response describes the audit on Update 5. The [current
measurements](research.md#shared-plan-ownership) and [evidence](evidence.json)
supersede its counts. The fault controls remain in the default check.

Both reviews confirmed the four file classifications. The findings below
use the numbers from AUDIT-2.md and cross-reference AUDIT.md. The
[coverage ledger](coverage.csv) retains two complete sources, one partial
source and one replayed test file at rung 2. No rung 3 credit is claimed.

## 1. Non-carried names (both reports, finding 1)

I reproduced M14 by changing `imageSource` to `imageSourcx`. All 12 old
catalogue tests passed. I expanded the Rust public probe from 13 line
samples to 335, covering all 332 names and ordinals 332, 333 and 65535.
The new row for ordinal 1 expects `invalid imageSource value; unset`.
The same mutation now fails `test_cp_links_line_0` on native release,
the forced-check sanitizer build and Pilot. The clean catalogue replay
passes 52/52. M14 is a permanent mutation in oracle/gates.py.

The native generator also compares both kind and the entire unset
message with the Rust callbacks for every one of the 65,536 u16 values.
This covers the names that the admission filter deliberately skips.
The line replay compares bytes independently of the K catalogue lookup.

## 2. Duplicate claims (resolved in the parent)

The lead removed group claims from the parent table and reads sizes
from inventory.tsv. I verified all 115 assigned rows with the parent's
`python3 -B oracle/ledger.py --all` and scanned every Exact3 coverage.csv.
Each of our four paths occurs exactly once in links/coverage.csv.
The lead note is in NOTES.md and the lane BLOCKERS.md. This agrees with
the later review at 513a16a27. I did not edit the parent.

## 3. Partial adapter bypass (AUDIT.md finding 2)

The trace now requires all calls for an operation. A separate guard wraps
each binding passed to Template::declared. Even if K supplied component
scopes, that binding must invoke cp_links_images and cp_links_shape.
A field command additionally requires cp_links_field. The wrapper sits
outside the callback body so replacing the body cannot remove the check.

Publication requires both begin_write and after_write. An affirmative
cp_column decision requires column_result. Admission requires column_link
and admission, plus remove when the original missing map has keys.
Nested calls start with an empty event set. Each first-use control tries
an early return and omits individual required events in turn.

The default check repeats Fault B after the unchanged package tests.
It keeps K's scope call, installs the pinned Rust binding body in the
private overlay and reruns the library tests. It requires failing tests
and the specific panic `adapter binding skipped K`. A compile error
cannot pass this control. It restores the clean adapter in a finally
block. A focused run rejected the substitution in 142 tests. This is
a negative control, separate from the ordinary test totals.

## 4. Dynamic byte comparisons

The four production sites now call base_compare from the published text
snapshot. The fifth site, the expected diagnostic in oracle/catalogue.lsrk,
uses its own length check and byte loop. Only literal needles remain in
group eq_at calls. Replay includes equal-length text and property near
misses, unequal lengths and the ordinal 1 diagnostic mutation.

## 5. Full-width collection lengths

Before changing K I ran a cursor regression requesting the first child
of a list of length 2^32 and a record of length 2^32 + 1. It failed on
all three arms (44/45). The cursor now uses u64 words for lengths and
indices. Only the checked cursor depth narrows to a K slice index.
The Rust adapter converts the requested child index to usize.

The new test resumes logical frames at the last two children on each
side of 2^32. It checks the actual child index, the final comparison,
a malformed index and a forged wide depth. Unequal arities return
unequal. No test allocates a multi-billion-element list. The clean
links replay passes 45/45. A permanent mutation truncates the arity.

## Snapshot and reproducibility

I refreshed vendor/base with the published 006 dependencies and license.
The default harness calls base/refresh.py before every mode and records
the matching snapshots in evidence.json. All 16 files match 006.
A scratch edit to text.lsrk failed the check. The shared decimal and
Unicode providers are selected once. The standalone group builds and
replays without a Rust tree, using the frozen schema and shared snapshot
directory from the checkout or the documented environment variables.

The new four-file kmutate sample rejected 159/160 changes without a
timeout. The only surviving change treats the empty suffix of `prop.`
differently, and no carried property has that name. The separate audit
mutation M15 returns zero for equal range endpoints in both versions.
Both explanations are in [mutation-survivors.tsv](mutation-survivors.tsv).
The raw sample is in [oracle/kmutate.tsv](oracle/kmutate.tsv).

## Remaining ownership boundary

K selects all six IntoPlan conversions and controls explicitly leased
slots. Rust's public Arc and Rc still manage shared PlanRef storage and
the last drop at links.rs lines 8–52. An independent Arc clone can
survive a copy-on-write split without any call to K. See the Rust
[ownership probe](repro/plan_ref.rs) and the K [retention
reproducer](repro/retain.lsrk). Replacing the alias requires a shared
contract with the other holders. The row stays partial.

I linked the probe against the stock and adapted Cargo artifacts with
rustc --test. It passed on both. The adapted run recorded acquire and
all six IntoPlan entries. The weak reference could still be upgraded
after the session handle was dropped, until the independent Arc was
dropped. This mirrors the public Arc in engine/core-engine/src/app.rs
at lines 60, 71 and 107 and the copy-on-write operation at
engine/core-plan/src/state/timers.rs line 355. The probe is separate
from the unmodified package suites.

## Independent reruns

I seeded the ten changes A1–A10 from AUDIT.md individually against
the updated group replays. All ten failed. For A1–A6 and A9 the columns
replay passed 52, 52, 52, 51, 52, 52 and 49 of 53 tests respectively.
Regions passed 32/38 for A7 and 37/38 for A8. Links passed 44/45 for
A10. The ten are separate from the permanent mutation gate.

The unchanged parent joined check passed all ten steps in scratch,
including both owner builds and the native link. The library had 5,838
Lean approvals and 5,694 residual checks. The shipping types file and
the other groups' files are unchanged.

## Full check on Update 5

The audit run at 4051cf44e used Laser 91ed8193, Exact3 fa6a2bcc and
rustc 1.100.1. The independent Rust harvest matched all 1,199 rows.
Native release, ASan/UBSan, Pilot and Wasm32 each passed 188/188.
The generator compared 1,048,576 cases for each of four operations.
All 52 permanent mutations were refused. The deliberate Rust binding
substitution produced 142 failures with 142 skipped-call panics.

Both normal exact-core-plan runs passed 457/458. The unmodified
app_and_declared_fixture_plans failed on both. The census outputs
were identical at 83 apps, 103 plans and 16 fixtures. The reference
ledger expects 81, 101 and 16. Both exact-core-cost runs passed 35
with 17 ignored. All per-test outcomes matched. The adapter exercised
29 guarded entries in core-plan and 26 in core-cost. The full check
exits 1 for the census. Coverage stays at rung 2.
