# Geometry handoff

The original lane resumed at the steering request after the lead had
landed geometry. The merge retained the lead's implementation and
signatures. The additions reuse that code for the full crate adapters.
No frozen type changes or local substitutes are needed.

## For the lead

### Audit F3

At the audited revision 49a000de2, the group and the parent both
claim the following paths. The review confirmed both group rows.

| Rust source | Parent row to remove | Sole row to keep in [geometry/coverage.csv](coverage.csv) |
|---|---|---|
| `layout/grid/src/geometry.rs` | partial, rung 2 | complete, rung 3, 992 lines |
| `layout/grid/src/style.rs` | complete, rung 3 | complete, rung 3, 100 lines |

1. Apply WORKAROUNDS R6 in the parent. Delete both rows from
   `grid/coverage.csv` and retain the assignments in GROUPS.tsv.
   In `oracle/groups.py`, use local rows where a group has its own
   manifest. Read the root only for remaining paths. Reject duplicate
   claims and check the union against GROUPS.tsv. Validate all lines and
   paths against the union in inventory. The current equality assertion
   fails with `AssertionError: ('layout/grid/src/geometry.rs', 'status')`
   at line 44. The old parent path list also omits `geometry/live.lsrk`,
   `vendor/layout/api/core/ratio.lsrk`, and `calculation.lsrk` and
   `percentage.lsrk` under `vendor/layout/api/lengths/`. Use the group
   list in the aggregate. The geometry branch owns constructors,
   ratio transfer, clamps and traversal. Rust supplies tree getters and
   layout API replies for visited nodes. A read-only check at 49a000de2
   selected each group's own rows where available, then filled the
   remaining assignments from the root. This yielded 22 distinct paths,
   exactly the set of Rust files under layout/grid.
2. In `oracle/check.py` inside the geo.rs branch of integration, check
   that `gd_geometry_call` exists alongside `gd_item_bits`, append
   `layout/grid/src/geometry.rs` to `info["bypassed"]` and replace its
   partial method list with `info["partial"] = {}` when no partial
   modules remain. The existing overlay calls geometry/oracle/install.py,
   which installs the full module in a Cargo workspace and exposes the
   three gd_geo_* field readers in its API copy. The staged style adapter
   keeps decode for lanes.
3. In the geometry branch of `oracle/audit.py`, append
   `oracle/full/codec.lsrk` then `oracle/full/entry.lsrk` from this
   group to the code after boundary.lsrk, each preceded by a newline,
   before hashing it. Keep the existing vector and fault checks.
   The separate full replay is in `geometry/evidence.json` under
   `full`. Read the new run's evidence at
   `$CARGO_TARGET_DIR/geometry-results/evidence.json` after check.sh.
   Use the checked-in snapshot only for a static audit.
4. Replace the geometry rows in the parent fault sample with
   [the new sample](oracle/full/kmutate.tsv), prefixing file names
   with `geometry/`. Apply that prefix to the equivalent
   [survivors](mutation-survivors.tsv). Then refresh the joined evidence,
   handoffs and audit. This lane cannot write those artifacts.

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
