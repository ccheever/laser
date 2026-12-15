## For the lead

No shared declaration change requested. Join SOURCES after unit types, unit lib,
shared grid declarations and tracks math and stages. Exclude owner.lsrk from ordinary joins.
The native session adapter is oracle/adapter/sizing.rs. It expects
generated bindings from the GdSizing owner under gd_sizing::host.

GdSzState wraps the exchange record in its axis field. Supply fresh
tracks, slots, items, baselines, flexes, candidates, plans and dirty arenas
per axis. During Initialize supply the track and cyclic flag from the
track producer and the coverage delta at s.first + s.index. A failed
resolution supplies a LaRefusal slot and refused=true. Progress payload
0xffffffff on refusal denotes allocation failure. Discard the draft.
The frame sets options before step zero, charges per step, adds
s.limit_steps to debug work and answers Collect with contributions.
The frame must retain the owner across yields and discard it on reset.
Contribution spans must satisfy start < end; K refuses an empty or
reversed span. Track range queries require initialized endpoints. A missing positioned
edge or simple allocation failure returns GD_SZ_MISSING outside i32.

The track group's weight, stage and commit functions are now joined.
Sizing keeps its indexed plan for axes beyond the track draft limit of 4096.
The placement provider supplies resolved indices and geometry supplies
the ContentAlign tag. SILENT-FINDINGS lists geometry outside this group.

## Audit follow-up

The owner request_line method now writes one line into Slice[i64] and
returns presence separately. This preserves i64::MIN. Query indices and
item counts pass through u64, with bounds checked in K before conversion.
The public grid exchange records are unchanged. Intrinsic returns 0 or 1,
or GD_SZ_NIL on invalid access. The read method accepts three words for
simple results, or six for the trace driver's additional private fields.
The standalone check joins core_power before percentage and isolates
overlay Cargo artifacts. The owner edge call takes a final checked flag.
The adapter passes cfg!(debug_assertions) for the two standard builds.
The public K kernel uses wrapping subtraction for the unchecked case.

The third-audit round (merged with origin/port/exact3, compiler
335a4d45) added `oracle/sweep.rs`, `oracle/cases.rs` and `oracle/cases.tsv`.
It also adds 29 rows to `oracle/mutations.tsv` (105 in total) and reasons for every
exhaustive kmutate survivor in `mutation-survivors.tsv`.
Please refresh the sizing rows in the lead's
`oracle/provider-mutation-sample.tsv` and `mutation-survivors.tsv`.
Four axis entries and four flex entries in the provider sample now
point to different source lines, including the positioned edge guard.
Regenerate the grid evidence after integration. The disposable sizing
rewrite in arena_stage.py can be retired since both Wasm builds now
run in the group's own check.
The sizing sample in `oracle/kmutate.tsv` includes the column of each
changed token. The seeded regression list in `oracle/mutations.tsv`
also covers the auditor's own probes. No sibling edit is needed for
the shared declarations.
