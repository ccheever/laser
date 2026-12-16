# Links group audit response

The independent review of aa4e82d684 confirmed both complete files,
the replayed tests and the partial links.rs row. It found two gaps
in verification. The port's production K did not need a correction.
[Coverage](coverage.csv) remains at rung 2 for all four files.

The counts below describe that audit. The later [shared region
dispatch comparison](research.md#shared-region-dispatch) covers
the additional imports, tests and adapter calls in the current
[evidence](evidence.json).

## Finding 1. Overflow in the Set string length

The checked decoder at columns.lsrk:216 compares the declared length
with the remaining bytes. M4 replaces that guard with a wrapping sum.
The previous 58 column tests allowed M4 to pass. The reviewer saw a
Pilot bounds trap and an incorrect native status.

Commit 0ed3e531e8 adds eight str_length rows to oracle/vectors.tsv.
The one-entry string starts at offset nine. The declared lengths
cover exact fits and one byte too many for both an empty body and
AB, the last non-wrapping offset, the first wrapping offset and
the two reviewed wires.

| Set wire in hex | Expected status |
|---|---:|
| 01 00 00 01 00 ff ff ff ff | 1 |
| 01 00 00 01 00 fa ff ff ff 41 42 | 1 |

The Rust harness computes the wire length contract in usize. A typed
Rust Set cannot produce a malformed wire. The replay gives each
wire its own test. On clean K all 66 column tests passed on optimized
native, ASan/UBSan and Pilot. A scratch copy with M4 failed
test_cp_links_str_length_5, _6 and _7. The default gate now seeds M4.
The generated native checker also tries the exact two wires and
cycles through all nine overflowing u32 lengths at this offset. It
requires status 1 and unchanged sentinel words on each refusal.

Only columns gained replay vectors. The new kmutate sweep ran with
two jobs and refused all 40 samples in the fast stage, with no
timeouts. The full fallback had no survivors to try. The unchanged
samples stay at their original pins. The input and result hashes in
[oracle/sweeps.json](oracle/sweeps.json) distinguish the historical
samples from a replay with the current scripts.

## Finding 2. A shared upstream failure masked the exit status

Commit 136a6d7a8e compares named outcomes including multiplicity,
Cargo exit codes and both census files. A missing or empty census,
build error, abort, missing test results or mismatched summary still
fails the check. The harness retains each suite's real exit code,
diagnostics and failing test names. The top-level matches_stock and
packages_passed values distinguish agreement from a green upstream
suite. The comparison does not whitelist a test by name.

I exercised the integration decision separately with copies of
captured Cargo logs. The matching failure passed. Changing the census
bytes, removing the file, renaming a failing or passing test, changing
the exit code, inserting a build error or abort, removing all results
or dropping one test line each failed. The package counts come from
Cargo on the executing host. The reviewer observed 25 passed and six
ignored for exact-core-cost on Linux. The classes, deciding, laws and
peak suites are gated to macOS.

## Additional audit questions

* Each guarded entry checks a return without K, a return of its own
  typed answer in a fresh scope with no K events and the omission of
  each required event. The return check passes ownership back without
  copying a handle or repeating writes. These controls test the guard.
  They cannot identify a redundant K call followed by an independently
  computed equal answer. The independent differential compares K
  directly with Rust. A separate scratch build substitutes the original
  Rust state body without its K call, the reviewer's unrun Q1 probe.
* All 16 vendor files match snapshot 007. Nothing under links was
  listed as stale. The check compares the actual bytes.
* The comparison cursor now caps doubling at the u32 ABI limit.
  The comparison remains part of the partial row. The numeric
  boundaries, Unicode scalar comparison and generated grammars
  remain in the full check.
* The new standalone repro/rc_owner.rs compares shared source 1
  with std Rc through 65,536 native histories. It exercises strong
  and weak holders, upgrades, shared and weak-only edits, release
  and id reuse. The external direct Arc caller in repro/direct_arc.rs
  compiled against stock. The adapted build refused it at line 8
  with E0308, expected PlanRef and found Arc<Plan>. The native model
  still depends on std. See [the lead request](NOTES.md).

## Results from the clean export of 136a6d7a8e

The full check exited 0. See [evidence.json](evidence.json).
The 1,268 vectors matched the harvest. All 203 replay and two
owner tests passed on the three native test arms and Wasm. The
permanent gate rejected all 55 mutations. Both sets of five holder
tests passed. The skipped and substituted count controls failed
with their distinct expected diagnostics.

All 51 guarded entries refused both an empty return and the typed
answer without its K events. Returning stock state in the adapted
build tripped both original column cases with
`adapter state skipped K`. Restoring the Rust binding alone
produced 142 failures with 142 matching skipped-call diagnostics.

Both exact-core-plan runs passed 457/458 and failed only
app_and_declared_fixture_plans. Both census files report 83 apps,
103 plans and 16 fixtures against the ledger's 81, 101 and 16.
The bytes match. Both macOS exact-core-cost runs passed 35 tests
with 17 ignored. The reported comparison passed and the package
pass flag remains false. The parent join and ledger failures
outside this group are detailed in [NOTES.md](NOTES.md).

## Earlier review on Update 5

The following response describes the audit on Update 5. The [current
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
