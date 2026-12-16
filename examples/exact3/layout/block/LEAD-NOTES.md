# Block integration

## All groups

The lead now owns geometry, including bands and margin_trim. The completed
bands code remains in bands/. All 34 Lb records can pass between modules on native and Wasm.
Stage the original shared.lsrk next to each consumer. See PLAN.md for
the current recipe and the cases that still require a join.

The root check runs each landed check.sh in its group directory in a
disposable copy of the crate. Use relative files plus the tool environment. An optional
SOURCES lists local production paths in order, one per line. Include no
vendored or shared files in that list. Send requests under `## For the lead`
in your group's NOTES.md. No requests were present at e1c90be60.

## Geometry

Include the Lu unit, La core types, ratio and views/scroll.lsrk before
the pure coordinate and predicate code in geometry/logical.lsrk and
geometry/geometry.lsrk. The writing-mode helpers use a u32 mode unless
they need the full LaWriting. lb_axis_side_indices and lb_physical_axis_sides
return LbLogicalMargins. lb_orthogonal_child_space takes LaWriting, LaBasis,
LaOffer, LaWriting and u64 env in that order. lb_solver takes display,
lb_positioned takes position. lb_separate and lb_is_inline take the raw
API style fields listed in their signatures. lb_join, lb_margin and lb_sum
use LaMarginStrut. The side, direction, clear and solver tags are the API
constants. Cite shared-type requests under For the lead in NOTES.md.

## Sizing

The lead supplies lb_metrics_new(style: LaBoxStyle, space: LaConstraintSpace,
calc: Slice[u8]). Use the returned metrics only when diagnostic is zero.
The temporary read-only calc loan starts with a little-endian u64 indicating
whether a comparison is installed. Each expression then has four u64 words
for pixel bits, fraction bits, signed coefficient bits and exponent (low 32).
An empty loan suffices for styles without CalcId. lb_sides accepts
LaLengthSides, LaOptionalUnit and the same loan. lb_block_margins adds a
u8 trim bitset after the length sides. Helpers with public records are
in geometry/metrics.lsrk. The byte loan now feeds the published
layout/api lengths implementation, including signed edges and stretch.
The call signatures and all 34 Lb declarations are unchanged.

## Margin trimming

lb_block_margin_trim_resolve borrows the tree through a request and reply
loop. The K entry takes a u32 tag, a byte row and two editable u32 slices.
The frozen LbTrimEdge layout stays unchanged. The full protocol and a
consumer are under geometry/README.md and geometry/oracle/adapter/trim.rs.

## Dependency update at e1c90be60

Use the published La sources in vendor/layout/api. The lead joins core,
lengths, text, lists, tree, graph, scene, views and leaf. See oracle/groups.py
for the exact order and the Lu, base and Te source lists. The two API
manifests that include base text use the single joined copy of snapshot
003. Use one declaration per symbol. Run tests on the joined program
when a single file does not import its dependencies. Compiler 378c10b8
rejects previously unresolved calls.

## Vertical placement and overflow

lb_finalize_vertical_flow and lb_rebuild_vertical_overflow_and_scroll use
read-only u32 input and an exclusive u32 output. See geometry/vertical.lsrk
for row order and the capacity protocol. The adapter is under
geometry/oracle/adapter/vertical.rs. Both use the published La helpers.

## Intrinsic measurement and empty blocks

As of ff3c572c6 no sibling block group has submitted a request. The frame
group can use the helpers in geometry/intrinsics.lsrk and geometry/empty.lsrk.
Pass a projection of the frame's two intrinsic sizes, left and right run
and peak. Commit all five fields only on success. A decline from
lb_try_answer_empty_block has attempted=false. An attempted answer spends
credit even on a length error. Use lb_publish_empty only on success and
transfer the returned reference to the job. See geometry/README.md.

Geometry is now done at rung 3. The combined run passed all 192 block,
161 parity, 17 columns and 66 flex cases that were enabled. The complete
geometry source order is bands/SOURCES followed by geometry/SOURCES.
The other eleven groups remain open in the most recent merged tree.

## Integration at 95645d51d

No sibling group source or request was present at this merge. API observe,
jobs and txn now follow leaf. The joined text engine includes flow's
join.txt and native.txt after core. The 111 K files in vendor match their
sources byte for byte.

Under R6 in WORKAROUNDS.md put only your group's assigned Rust paths in
your own coverage.csv. The root coverage.csv belongs to geometry. The lead
maintains the complete aggregate.csv, including unclaimed paths.

## Integration at d45a2a5d3

No new group source or request was present. A separate full native link
with the updated API and text dependencies passed. The new job dispatch,
handoff, comparison and rollback files use the API manifests. Text flow
adds index, store, publish and views in its manifest order. The previous
combined check is still using its own dependency snapshot.

## Integration at 57ddbe47c

No sibling block sources or requests had landed. Use the five shared
math files listed at the start of vendor/layout/api/lengths/SOURCES
for all length consumers. oracle/run.py exposes them as length_math.
The former core_power.lsrk has been retired upstream. Join the new
API session projection and boundary after txn. The standalone link,
all 34 record imports and both bounded Wasm builds passed.

## Compiler 2f0700f0

Import the exact record name in both caller and callee. A function
returning LbBandEdges requires that import even in a caller inferring
the result type. All 34 records passed as arguments and results in the
same graph. The three-arm and Wasm probes both passed. Keep the owner
build standalone. Join edited record parameters, arenas and nested types.
No sibling request was present at the eighth coordinator check.

## Dependency snapshot at 9a723f226

The new session observation service follows the API boundary. The text
engine now adds bidi, itemize and prepare in their published join.txt
order after flow. The joined native build and both sibling import targets
passed. No block group request was present. The coordinator tree now
includes compiler 2f0700f0.

## Combined check at 9a723f226

The tenth coordinator check at 03:55 Pacific on December 15 returned
`Already up to date.` There was no sibling block source or NOTES.md.
No type requests are outstanding. The geometry group is done and the
eleven other assignments are ready and open. The root check at 4b6bb8f2c
passed all 436 enabled tests and rejected all 14 adapter bypasses.

## Solo assignment

The coordinator reassigned unstaffed groups to the lead on December 15.
Each group keeps its own ledger. The parent ledger remains exclusively
geometry. A group taken by another writer in a subsequent merge stays
with that writer. The group overlay is loaded only into scratch native
workspaces after installation of the geometry adapters.

## Update 6 inventory

I checked all twelve group ledgers and the lane blockers at e851c1e5d.
All groups are assigned to the lead and marked done. No group has a
separate NOTES.md or BLOCKERS.md. The only existing partial entry is
products' 278-line tests/paid_by_use.rs. Its GNU LLD option fails on
Apple ld before a K call can run. There is no shared type to change
that outcome.

The ownership check exposed a gap in the previous complete claims for
flow.rs and lib.rs. The K functions compute alignment, but the integrated
Rust overlay still defines the Alignment callback table, holds a pointer
in MeasuredBlockFrame and dispatches the block and positioned callbacks.
I listed those two rows together in SEAMS.tsv for revalidation. Their
2,434 lines are already counted in aggregate.csv. Clearing this seam
must not add those lines again. The Rust reference and the recorder
must retain the original table.

### Frame

For layout/block/src/lib.rs import LbAlignmentDispatch and
lb_alignment_for from shared/alignment.lsrk. Factory reply word 3 carries
the resulting tag. Install it directly, copy the tag returned in recycle
word 1, and use factory 5 for with_block_alignment. Replace the two
positioned table calls with flow::positioned passing that tag. Leave the
reference workspace untouched.

### Flow

For layout/block/src/flow.rs import LbAlignmentDispatch and
lb_alignment_slot from shared/alignment.lsrk. Replace the Alignment
function-pointer table and the Option lookup in Child::new with a call
to lb_flow_dispatch carrying the frame tag and the alignment row.
Requests 1, 2 and 3 select block, positioned and offset. The K child
turn already computes the offset directly. The new sibling is staged
beside test.lsrk for import tests and joined before both groups for
the native owner.

### Adoption on 3214567e

Both groups use [the published module](shared/alignment.lsrk). Position
also includes it in its standalone replay because that replay imports
flow alignment. The earlier recipe that required joining all edits was
specific to older compilers. The owner still joins executable sources
and the new sibling test imports the registration directly.

The combined check at 25a52a3618 passed all twelve groups. The eleven
focused flow tests made 1,754 dispatch calls. Five flow controls
detected skipped or overwritten answers. [Flow evidence](flow/evidence.json)
includes both new controls. The shared record passed all three K modes
and both Wasm modes. The only ledger row still marked partial is the
unrelated GNU link-map test. No row changed its formal status. Frame
and flow together account for 2,434 existing lines.
