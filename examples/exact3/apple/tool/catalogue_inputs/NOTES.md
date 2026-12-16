# Catalogue group interface

Use the K files in order. The standalone join uses the complete
fields, number, text, digest and TOML reader sources from base 007. Each SDK has recipes numbered 0 through 49.
Call at_catalogue_recipe(simulator, index, edit dst) until zero. Successful
rows contain a source byte and a little-endian u32 length before
each argument. Read the specified byte count even when a byte is zero.
The SDK rows are entirely inline (source zero). For caller archive
rows, source 1, 2 or 3 selects the target, directory or package
continuation after the first 64 KiB. at_catalogue_part validates
windows against the total u64 length. Negative lengths require a larger
window and leave it unchanged. at_catalogue_target uses the same convention.
at_catalogue_snapshot compares the two observed file-state word vectors,
including symlink and optional digest. at_catalogue_key takes the bypass bit,
common, package and target digests, concatenated argv bytes and cumulative
u32 ends. It emits the 64 lowercase hex bytes.

## For the lead

Please refresh aggregate.csv from this coverage.csv. The resolver
uses cargo_config.lsrk. The current aggregate names config.lsrk.
The archive interfaces now preserve embedded NUL. at_catalogue_recipe
keeps its call signature. Consumers must decode length-prefixed frames.
at_catalogue_flags accepts two additional fields (offset and prior,
both zero on the first window). at_catalogue_token returns the bytes
for each ID. at_catalogue_rustflags accepts first, separate and last
markers. Pass true, false and true for a full list. Its invalid-cut
result is -9223372036854775807. The empty list returns zero.

No change to types.lsrk. AtCiWatchRow, AtCiGraphRow and AtCiReceipt
are private to this group's adapter interface. Each is declared once in
its owning K module. Use at_catalogue_walk for the borrowed Cargo graph
and at_catalogue_scope for the primary and optional parent source owner.

At aa4e82d684 the 424-source join fails with LSR0102 for NumDecimal,
NumWidth and num_exact. The failure persists without catalogue_inputs.
Please reconcile vendor/engine/core_plan/native/vendor/native0.lsrk
and its num/records.lsrk with canvas/vendor/num/{records,decimal}.lsrk
in the root join. The 409-source join excluding canvas passes. Both
consumers now use the 16-word snapshot 007 reader. This group imports
007/toml/reader.lsrk in cargo_config.lsrk so the join does not apply
the old 13-word prefix. Please retire that exception when the old
reader is gone everywhere.

### Runner and publication

Entry rows and directory components now come from shared/entry.lsrk.
The scheduler reads directories only when grouping is necessary. The
builder requests the argument index separately, after restoration
decides to build. K dispatches op 19 and consumes a successful or
failed payload once. Ordered receipts feed per-worker outcome arenas.
The verification decision precedes commit. Totals are private until
every entry appears once and the expected count matches.

The execute provider needs a way to represent the Rust single-group
zero-job case. In run(&[entry], 0, execute), Rust invokes execute once
with zero. The same holds for multiple entries sharing a directory.
at_recipe_execute_begin returns status 4 without op 19. We respect
that refusal and keep a serial host compatibility branch for those
original cases. Empty and multigroup zero-job cases run no callbacks.
The generated differential covers these cases. Scoped callback and
opaque result lifetimes remain Rust responsibilities. Entry byte
storage still needs a persistent loan across the producer and runner.
At present the carrier retains the Rust arguments, path and key and
lends the K entry table for scheduling and generation substitution.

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

### Cargo payloads and maps

The sixteen providers published through 03cc742837 are connected in
payload.lsrk. AtCargoMetadata and the resolve range back the graph
projection. Full node order is retained for lock hashing. The last row
for a repeated node ID selects traversal edges. Aliases remain distinct.
Exact package IDs, including external dependencies, use the first
matching package slot. Repeated IDs write their hashes to the same
slot in Cargo order. A missing slot is an error only if used.
The adapter converts the serde DTO and retains borrowed strings and
paths. Archive and target lookups use the shared name table. Coverage
keeps absent paths in the watch set and gates matching on presence.
K sorts library filenames and compares their stable path IDs. The
first settings refusal wins and dispatcher options are now K decisions.

For the next step, provide a persistent job owner or slice variants of
the arena-only find, publish and capture functions. A native ABI call
cannot retain an arena on return. Name tables are currently rebuilt
from borrowed keys. The host indexes directory loans by PathBuf and
interns path components. K reborrows one path bucket for coverage and
one candidate for capture. Snapshot capture publishes the state in a
temporary arena and stores its serialized words in the stable watch
loan. A direct indexed state tape would avoid the temporary arena.

### Discovery storage and callbacks

All thirteen published interfaces for catalogue_inputs.rs at aa4e82d684
are used. watch.lsrk borrows the stable snapshot slice. storage.lsrk
uses the lead's manifest, listing, common-file, root, owner, lock,
watch-list, exemption, loader, callback and byte-loan modules. The
K source map feeds the existing scope function. The sorted watch
union includes absent paths. Fixtures retain caller order. Recipe,
loader and generation are checked at completion. The two digest maps
are independent. Wrapped bytes, host text and the digest sequence
have separate generations and release paths.

Please supply the still-open locked_packages(projected_record) provider.
at_lock_identity_new accepts an existing record ID. Neither it nor
at_locked_digest removes dependencies or generates the bytes for that
ID. We need canonical toml::to_string bytes for each package with
dependencies removed and for the remaining table after removing
package and patch.unused, dropping patch only if empty. Preserve
other fields, table ordering, escaping, missing versus invalid fields
and first-error order. A missing source matches the empty identity
but must remain missing in the serialized record. The serialized
bytes are hashed, so equivalent parsed values alone are insufficient.

The metadata callback returns a slot, with no raw Cargo JSON decoder
for the nested objects or serializer for lock fields. Rust still
chooses field and edge framing order, drives discovery and retains
I/O, path conversion and backing storage. These responsibilities keep
the 1,487-line row partial. The host and manifest test rows still need
the providers described below. No shared declaration was changed.

stream.lsrk follows keys.lsrk in the join and uses the digest functions
from the same source unit. at_catalogue_feed accepts raw or framed
bytes. Keep one u64 count, eight u32 words and 64 tail bytes per stream.
Zero the count to start. at_catalogue_finish takes read-only windows
and a 32-byte output. Both return false for invalid loan lengths.

The dispatcher loader fixture needs current_exe under the workspace
target directory. Keep the two direct test rows at zero under the
lead's current instructions.

### Host inputs and archive commands

The private catalogue overlay calls at_catalogue_host_begin, row,
finish and error. Each decoded object supplies its stream, reason,
target name and all string paths in order. K chooses the first matching
executable and the first archive in the last matching record per library.
Rust materializes only the public PathBuf results from the stored paths.
The lead still needs a raw line decoder that skips malformed JSON,
distinguishes nonstrings, decodes escaped paths and retains all three
streams through publication. No checkout target is consulted.

at_catalogue_launch uses catalogue/arguments.lsrk and the shared
archive command row. The world renderer supplies both --config values.
A non-UTF-8 wrapper fails after the build directory insertion. K
selects the launcher. The host still constructs Command, sets the
environment and executes it. A command owner needs argv and environment
storage, cwd and program path handles, and a launch completion carrying
both captured streams and the OS error or exit status. Keep the three
HostInputs handles alive until their final consumer releases the job.

### Root manifest reader

Please expose at_catalogue_manifest from the catalogue group for
root_manifest_input. The caller needs the canonical workspace bytes
after member, exclude and default-member projection, or the first
error. Metadata tests call that provider directly. No shared record
change is needed. The name at_catalogue_declared is already used here
for declared_build_environment. Please choose a distinct symbol when
implementing the catalogue declared entry reserved in your README.
