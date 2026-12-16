# Catalogue group interface

Use the K files in order. The standalone join uses the complete
fields, number, text, digest and TOML reader sources from base 007. Each SDK has recipes numbered 0 through 49.
Call at_catalogue_recipe(simulator, index, edit dst) until zero. Successful
rows contain one NUL between arguments. Negative lengths require a larger
window and leave it unchanged. at_catalogue_target uses the same convention.
at_catalogue_snapshot compares the two observed file-state word vectors,
including symlink and optional digest. at_catalogue_key takes the bypass bit,
common, package and target digests, concatenated argv bytes and cumulative
u32 ends. It emits the 64 lowercase hex bytes.

## For the lead

No change to types.lsrk. AtCiWatchRow, AtCiGraphRow and AtCiReceipt
are private to this group's adapter interface. Each is declared once in
its owning K module. Use at_catalogue_walk for the borrowed Cargo graph
and at_catalogue_scope for the primary and optional parent source owner.

The 355-source build on 3dfd1fda9d passes with all 12 groups. Both
consumers now use the 16-word snapshot 007 reader. This group imports
007/toml/reader.lsrk in cargo_config.lsrk so the join does not apply
the old 13-word prefix. Please retire that exception when the old
reader is gone everywhere.

### Discovery jobs

All six published handoffs reach catalogue_inputs.rs through the
private overlay. Keep the declarations in types.lsrk and shared/.
The producer can call at_catalogue_batch once before resolution.
The first three spans per command locate -p, --target and --target-dir.
After them come the unique packages then targets in byte order.
Drop the whole batch on a nonzero result. The last two sizes give
the lengths of the sorted loans. Keep rows, words and bytes alive
through key generation. Tests calling load_from directly supply
their own sets and can omit the recipe flags.

AtInputs stores indices. Each discovery owns one collection per
handle at slot zero and two digest slots, settings then resolved.
at_catalogue_seal publishes one row using at_inputs_publish and
at_inputs_get. The settings bypass wins, then the first later refusal.
A late bypass still selects the resolved digest and host directory.
The K read continuation records the observation before issuing op 8.
Only a tracked source may return absence on NotFound.

To replace the remaining Rust payloads we need insert, lookup, ordered
iteration and release for package digests and watches, covered paths,
target digests and directories, common files, source roots and owners,
shared watches, exempt paths and loader paths. We also need byte stores
for wrapper, digest and host handles and the resolver's directory and
manifest maps and listing. AtSnapshot.files now uses AtWatchedInput
with a stable slot independent of sorted path position. The absence
sentinel differs from an unknown path. The provider takes an Arena,
which cannot survive an ABI return. Indexed Slice[AtWatchedInput]
variants of find, present and first_change would remove the temporary
one-row arena on each observation. No shared layout changes requested.

Metadata, Package, Target, Resolve, Node, Dependency, Kind, ArchiveInputs,
FileState, Settings and Dispatcher still need complete payloads. Cargo
resolution and file observations need host requests with failure and
cleanup. The lockfile needs canonical Rust-compatible TOML output after
projecting the package, dependency and unused-patch tables. The generic
reader alone cannot supply the bytes fed to the digest.

stream.lsrk follows keys.lsrk in the join and uses the digest functions
from the same source unit. at_catalogue_feed accepts raw or framed
bytes. Keep one u64 count, eight u32 words and 64 tail bytes per stream.
Zero the count to start. at_catalogue_finish takes read-only windows
and a 32-byte output. Both return false for invalid loan lengths.

The dispatcher loader fixture needs current_exe under the workspace
target directory. Keep the other two test rows at zero until catalogue.rs
supplies root_manifest_input and host_artifacts over K.

### Host input reader

Please expose at_catalogue_host_artifacts over the three ordered Cargo
streams in PLAN.md. AtHostInputs already has all three required
fields. device_inputs_tests.rs cannot be credited until its direct
host_artifacts calls reach that implementation.

### Root manifest reader

Please expose at_catalogue_manifest from the catalogue group for
root_manifest_input. The caller needs the canonical workspace bytes
after member, exclude and default-member projection, or the first
error. Metadata tests call that provider directly. No shared record
change is needed. The name at_catalogue_declared is already used here
for declared_build_environment. Please choose a distinct symbol when
implementing the catalogue declared entry reserved in your README.
