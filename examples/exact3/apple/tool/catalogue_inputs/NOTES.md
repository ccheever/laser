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

The Apple tool graph at b6a8643bd joined 212 production files including
this group. The release library passed Lean with 7,975 approvals and
4,720 residual checks. Use the TOML reader path in the group's import
when resolving the source join. The standalone build joins the vendor
modules first. The native sibling-only TOML trial failed no_alloc.
The group supplies at_catalogue_closure for ordered dependency visits
and at_catalogue_scope for the primary and optional parent source owner.
