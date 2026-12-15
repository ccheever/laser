# Geometry handoff

The original lane resumed at the steering request after the lead had
landed geometry. The merge retained the lead's implementation and
signatures. The additions reuse that code for the full crate adapters.
No frozen type changes or local substitutes are needed.

## For the lead

### Audit F3 resolved

The integration at 0b618a2e6 removed the stale parent geometry row
and the duplicate style row. The parent now reads both assignments
from [the group manifest](coverage.csv). The merged inventory passed
against the pinned Rust tree for all 22 paths, with geometry.rs
(992 lines) and style.rs (100 lines) each complete at rung 3.
The root also reads the standalone results from the group target
and checks both vector sets, the codec, the ABI entry and the guards.

### Aggregate evidence refresh

Please refresh the parent grid evidence after integrating this lane.
At 0b618a2e6 the static `python3 oracle/check.py audit` checks the
snapshot 006 files successfully, then stops at `oracle/audit.py:145`
with `KeyError: 'base'`. The root evidence lacks the base metadata
and its geometry summary still uses 10,372 helper comparisons and
46,399 full calls. The merged group has 10,384 comparisons and 46,454
calls, including the F1 and F2 audit cases. Keep the missing-root
test in the merged count of 23 helper tests. The geometry group has
no private base copy. Only the lead owns the parent evidence.

In a disposable copy, refreshing only `base` from
`base_snapshot.verify()` and `group_evidence.geometry` from
`groups.summary()` allowed the static audit to pass. It reported 16
of 16 modules at rung 3, 4,163 replay tests per build and 533 fixed
mutations rejected. These are aggregate checks of the recorded data.
The multi-group integration was outside this lane's rerun.

### Historical join checks

The production join at 3cfe7a846 compiled all
landed sources on 9d7587d8. It verified 3,285 sites and retained 1,832
checks. Its source SHA-256 was
`111d0137731942246a275ab0c35b8410e1a6094fe1e1d8dbf451c2299bdf2237`.
That check covered static linking of K declarations. The two-module
native test results here come from a separate Cargo overlay.

I also tested the staged ABI with the lead's names library in a scratch
workspace. From the grid root I used the parent oracle/check.py build
function, set GRID_STAGE to its ABI directory, ran
`bash geometry/check.sh build`, then called the parent integration
function with that directory. The copied geometry.rs matched the full
adapter byte for byte and wire.rs called the geo module. This passed
65 grid and 181 block tests with four ignored on Linux. The full
multi-group Cargo run and aggregate audit remain with the lead.
