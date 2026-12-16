# Motion integration

## Group status

[GROUPS.tsv](GROUPS.tsv) is the fixed allocation. All twelve rows were already implemented by the lead and verified at rung 3 when the list was published. There are no open assignments or separate lane implementations to duplicate. The lead maintains the aggregated checks, evidence, declarations and documentation. Each group now has its own sources, check, ledger and evidence. The crate root builds the library in the order in [join](join).

## Shared types

Keep the names and layouts from [types.lsrk](types.lsrk). Compiler 3214567e supports all 188 records, including floating, Boolean and nested members. The [build recipe](PLAN.md#shared-record-build) generates schema.lsrk and imports the 34 referenced names. Keep all 58 sums in the entry module. Publish additional storage interfaces as [stable K siblings](EXPORTS.md).

## Requests and decisions

The first merge of origin/port/exact3 brought no motion group directories and no requests under a group's “For the lead” heading. No changes to shared layouts were requested or made. Any future request belongs in the owning group's NOTES.md. Decisions and integration failures will be recorded here under the matching group name.

The follow-up merge of f871cbfb9 contains the published manifest and all motion work through b01b25d7d. The motion tree is identical on both commits. There were no separate group directories, failed group checks or requests for types. All twelve groups remain ready and done. The 14 files vendored from base 005 compare byte for byte with the same paths in snapshot 006.

## Group directories

The lead organized the twelve completed groups in dependency order. No published row changed. Each Rust path appears once, in its owning group’s table. Use the [group index](README.md#group-ledgers) to find the check and evidence. A standalone group invocation exercises the same combined library as the root invocation. The original lead files now refer to base snapshot 006.

## Update 6 audit

At b6a8643bd all twelve groups were done. The ledgers had no partial rows,
no group-specific blockers or notes and no other assigned writers.
[SEAMS.tsv](SEAMS.tsv) records two additional findings from reviewing
private storage under the new rule. The old integration tests established
that K chose the insertions and lookups. They still left the timeline
payloads and the named clock origins in private Rust collections. Each
entry counts the entire affected Rust source once. The lead will revisit
each row in order, retaining its prior test rung during the work.

The engine's slot and table projections serve Rust references. The
gesture stores already use K-managed buffers. The caller supplies captured
closures at the Rust API boundary. The stored link choices have K tags.
None of the groups reports a waiting callback or an external type.

## playback

The lead owns playback. Import [timeline_rows.lsrk](shared/timeline_rows.lsrk).
Use `timeline_row` for input, `timeline_count`, `timeline_find` and
`timeline_at` for reads and `timeline_update` for all changes. These
replace `List<V>`, its keys and typed payloads, Rust insertions, shifts
and removals in [the timeline adapter](oracle/adapter/engine_timeline.rs).
The three stores keep the same declaration order. The adapter converts
a binding and extends an opaque buffer on K's growth request. This covers
`motion/src/engine/timeline.rs` (283 lines).

Timeline verification on 335a4d45 passed the joined check. All 53 tests
passed on each native arm and wasm32. All 638 faults, 408 binding
omissions and five substituted timeline answers were detected.

Import [clock_rows.lsrk](shared/clock_rows.lsrk) for
`motion/src/engine/clock.rs` (280 lines). Use `clock_origin_new` and
`clock_update` for new or replaced origins, `clock_find` for name
resolution, `clock_waiting` for pending state and `clock_advance` for
first-frame release. These replace the vector of owned names and optional
times, the per-lookup name concatenation and the host release loop in
[the clock adapter](oracle/adapter/engine_clock.rs). Playback still
exposes the node's borrowed name through `animation_clock`.

Clock verification on 335a4d45 passed the joined check. All 55 tests
and three precondition failures were verified on each native mode and
wasm32. All 656 mutations, 410 individual omissions and ten
answer substitutions were detected. Both [seams](SEAMS.tsv) are adopted.

## contract/lower

The [style parser](EXPORTS.md#style-values-for-contractlower) supplies
the transition count, property IDs, timing tags and error spans for the
761-line dataset.rs request. Keep the literal-character check in lower.
The public K imports cover the motion part of part_value. No consumer
coverage change is claimed by the motion lead.

## contract/syntax

The [slot and role API](EXPORTS.md#animation-roles-for-contractsyntax)
supplies the packed state and all seven ordinals for the 156-line
scope/motion.rs request. Use motion_slots_take on literal edges and
motion_slots_fill for computed parts. motion_animation_parse_is_easing
checks the prefix even when the function arguments contain holes.
Forward and reverse reachability remain with syntax. Both consumer
requests are published. Each consumer owns adoption and row credit.

## Joined build at aa4e82d684f

All twelve groups were complete on the integration branch. No group
file changed since 81fb1a242d and there were no new requests for the
lead. Keep every ownership row and the shared declarations unchanged.

The lead's argument check rejected `./check.sh build`. Commit 45883f8aca
adds that mode. It compiles the 78 inputs in [join](join) with the same
record and storage imports as the combined check. Use it for the
native64 and wasm32 library builds without a Rust checkout. Run
`./check.sh` for the group checks and the full replay.
