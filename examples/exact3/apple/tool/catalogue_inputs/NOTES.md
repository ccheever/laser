# Catalogue group interface

Use the K files in order. Put vendor/base siblings text.lsrk and digest.lsrk
beside the joined source. Each SDK has recipes numbered 0 through 49.
Call at_catalogue_recipe(simulator, index, edit dst) until zero. Successful
rows contain one NUL between arguments. Negative lengths require a larger
window and leave it unchanged. at_catalogue_target uses the same convention.
at_catalogue_snapshot compares the two observed file-state word vectors,
including symlink and optional digest. at_catalogue_key takes the bypass bit,
common, package and target digests, concatenated argv bytes and cumulative
u32 ends. It emits the 64 lowercase hex bytes.

## For the lead

No change to types.lsrk. The full resolver, watcher and configuration
pipeline is still under study. Use the individual calls above for now.

The Apple tool graph at b6a8643bd joined 213 production files including
this group. The release library passed Lean with 7,998 approvals and
4,734 residual checks. Use the TOML reader path in the group's import
when resolving the source join. The standalone build joins the vendor
modules first. The native sibling-only TOML trial failed no_alloc.
The group supplies at_catalogue_closure for ordered dependency visits
and at_catalogue_scope for the primary and optional parent source owner.

stream.lsrk follows keys.lsrk in the join and uses the digest functions
from the same source unit. at_catalogue_feed accepts raw or framed
bytes. Keep one u64 count, eight u32 words and 64 tail bytes per stream.
Zero the count to start. at_catalogue_finish takes read-only windows
and a 32-byte output. Both return false for invalid loan lengths.

The five Rust harvests match all 377 observations and the K replay
passes 458 checks per build. All 29 runtime bypasses were detected.
The group ran 22 enabled cases and all 12 opt-in metadata cases. The
dispatcher loader fixture needs current_exe under the workspace target
directory. Keep the other two test rows at zero until catalogue.rs
supplies root_manifest_input and host_artifacts over K.

### Host input reader

At 549c1a092f the provider order contains remote.lsrk only. Please
expose at_catalogue_host_artifacts over the three ordered Cargo
streams in PLAN.md. AtHostInputs already has all three required
fields. device_inputs_tests.rs cannot be credited until its direct
host_artifacts calls reach that implementation.

### Root manifest reader

Please expose at_catalogue_manifest from the catalogue group for
root_manifest_input. The caller needs the canonical workspace bytes
after member, exclude and default-member projection, or the first
error. Metadata tests call that provider directly. No shared record
change is needed.
