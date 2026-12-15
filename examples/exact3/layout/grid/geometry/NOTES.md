# Geometry handoff

The original lane resumed at the steering request after the lead had
landed geometry. The merge retained the lead's implementation and
signatures. The additions reuse that code for the full crate adapters.
No frozen type changes or local substitutes are needed.

## For the lead

The grid inventory compares status, rung, counts and notes for equality.
After the local rung 3 update, calling `groups.coverage_rows()` in the
parent reports `AssertionError: ('layout/grid/src/geometry.rs', 'status')`.
Only the group files changed here. The following parent edits belong to
the lead.

1. Copy the geometry.rs row from [coverage.csv](coverage.csv) to the
   parent coverage file. The style row is unchanged. Keep both paths in
   GROUPS.tsv. The sources list now ends in live.lsrk.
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
   `full`. Include that key in groups.summary if desired.
4. Replace the geometry rows in the parent fault sample with
   [the new sample](oracle/full/kmutate.tsv), prefixing file names
   with `geometry/`. Apply the same prefix to the single equivalent
   [survivor](mutation-survivors.tsv). Then refresh the joined evidence,
   handoffs and audit. This lane cannot write those artifacts.

Before the inventory change, the lead's production join compiled all
landed sources on 2f0700f0. It verified 3,089 sites and retained 1,719
checks. Its source SHA-256 was
`66167fdd5fff39ee12c6793ebc25d9969717305e55f0033a2d64091b2a2c867b`.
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
