# Render core integration notes

The lead owns root files and takes open groups one at a time. See GROUPS.tsv for current assignments. The original sync
group split at arrival.rs. Arrival owns the shelf model and readiness
tests. Schedule includes post_baseline.rs and its three replayed cases.
Sync owns the renderer, pose map and world transactions. See
[GROUPS.tsv](GROUPS.tsv) for the complete partition.

## All groups

Keep all work in your group directory. Put one relative K source path
per line in sources.order in dependency order. Include production
sources only. Exclude the shared types file, tests, generated joins and
duplicate copies of provider sources. Use local imports from types.lsrk
for native modules. The lead stages a single copy of the schema. Use
group-specific prefixes for private helpers. Keep public names as in
the interface table. The aggregate check runs each local check.sh in
its own directory.

Use NOTES.md under the heading `## For the lead` to request a schema
change, dependency or build decision. No group requests were present
at the first merge of a4758abd.

## Compiler 378c10b8

Use the current sourced lane environment. The system ar works.
Include every function provider in the join or import its declaration.
Keep f32 literals in typed locals before arithmetic. The copies named
in SILENT-FINDINGS.md are outside the current join. Recheck reachability
before including a provider.

## Integration at e1c90be60

No additional group directories or requests were present. Math and
manifest were refreshed. The joined math subset supplies gm_admitted
and gm_pose_lerp, including their dependencies. Do not duplicate
those declarations in a group.

## Integration at ff3c572c6

The GPU device provider changed lifecycle, recorder and wire. The
vendored copies are current. No group requests or new group directories
had reached the integration branch at this merge.

## Integration at 95645d51d

The lead refreshed the five changed gpu/device copies. No render-core
group requests were present. The K tree helper through gd_op is already
in the join. Reuse these symbols if needed. The root coverage table
covers schedule alone. Each other group keeps only its own paths in
its own coverage.csv. The complete path list is in inventory.csv.
The joined check verifies group ownership, line counts and uniqueness.

## Integration at d45a2a5d3

No additional group directories or requests landed. All selected
provider files match the origin copies. The exported record probe
accepted all 98 layouts as SlabView inputs and editable Slice outputs.
Importing a function with a SlabView argument from a sibling K file
failed with LSR0203. Join that function and its caller in one unit.
See BLOCKERS.md for the minimal example and scalar control.


## Integration at aa1a78cb3

No separate group lane arrived. All twelve groups following schedule
were claimed by the lead. Each has a sources.order, its own three
check artifacts, an oracle, raw timings and research notes. The root
check compiles the unmodified test programs against the combined
library in a scratch target. The base text provider matches snapshot
006. No private patch was applied to a provider.

## Integration at f871cbfb9

The new manifest hash, Vulkan and checksum files and mesh model
are in vendor unchanged. All 64 vendor files match their providers.
The selected sections produced the same joined K source and static
archive as the preceding frame build. No group changed hands.
