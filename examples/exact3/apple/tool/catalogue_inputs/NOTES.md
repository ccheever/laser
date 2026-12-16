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

Please refresh the archive_recipes.rs note in aggregate.csv from
coverage.csv. The older "Host lends valid UTF-8 process arguments"
omits the window loans, u64 continuation check and string materialization.
The cargo_config.lsrk filename is now correct.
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

At 9103dc16d5 the join includes 503 files across 14 groups with
16,710 Lean approvals. This supersedes the earlier numeric vendor
collision. Keep the 16-word snapshot 007 reader for cargo_config.lsrk.

### Runner and publication

Entry rows and directory components now come from shared/entry.lsrk.
The scheduler reads directories only when grouping is necessary. The
builder requests the argument index separately, after restoration
decides to build. K dispatches op 19 and consumes a successful or
failed payload once. Ordered receipts feed per-worker outcome arenas.
The verification decision precedes commit. Totals are private until
every entry appears once and the expected count matches.

queue.lsrk now imports AtRecipeQueue and all four operations from
shared/recipe_queue.lsrk. With the mutex held, K checks idle before
taking a ticket, computes the share and offers the ticket. The worker
can hold one outstanding request. A failed offer discards the private
batch. The host runs the callback outside the lock. K consumes its
completion and publishes the receipt under the same lock. Cancellation
prevents new work and still permits outstanding replies.

Two extensions would help. Please support a serial zero-share request
and completion with no op 19. Rust calls execute with zero jobs when
there is one entry or all entries share a directory. The provider
refuses a zero share, so K uses at_recipe_execute_begin with status 4,
checks the reply and closes the ticket locally. Empty and multigroup
zero-job cases run no callbacks. Also please accept a mutable borrowed
task slice and an issued count in idle, offer and finish. Rebuilding
the arena from the dispatch log at each transition costs quadratic
copying. The ABI refuses the bool in a queue slab (LSR1003). K uses
three scalar words for generation, worker count and cancellation.

The shared form cannot retain a scoped Rust closure or caller-defined
result T. A complete host boundary needs a callback handle with a
lifetime bounded by the worker join and a move-once payload handle
whose owner drops every unpublished result on failure. Rust still
owns those values, threads, synchronization and entry argument
storage. The carrier lends the entry table for scheduling and
generation substitution.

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

### Cargo.lock projection at 9103dc16d5

The published AtLockRecord and all three lock_projection.lsrk
functions now run in locked_packages. projection.lsrk sorts once,
detaches the package array, removes patch.unused and empty patch
tables, and renders the remaining root. It walks package children
in source order, removes dependencies and returns the canonical
records and decoded identity spans. An invalid child retains the
preceding records so the shared identity table can report an earlier
duplicate. Absent and empty sources match as identities but render
differently. No additional fields are needed for this provider.

The 1,487-line row remains partial. The resolve callback publishes
a slot but has no raw Cargo metadata decoder. The remaining boundary
needs the packages, workspace_members and resolve.nodes object arrays,
the nested target, feature, dependency and dependency-kind lists and
the optional kind, target and source fields. Preserve missing-field
diagnostics and the original order. Rust also still sequences field
and edge hashing, source discovery and filesystem calls, processes
target-specific linker settings and retains host buffers.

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
The lead now publishes shared/host_streams.lsrk for catalogue.rs.
The decoded-row overlay described here does not establish replay
of all the device input cases.

at_catalogue_launch uses catalogue/arguments.lsrk and the shared
archive command row. The world renderer supplies both --config values.
A non-UTF-8 wrapper fails after the build directory insertion. K
selects the launcher. The host still constructs Command, sets the
environment and executes it. A command owner needs argv and environment
storage, cwd and program path handles, and a launch completion carrying
both captured streams and the OS error or exit status. Keep the three
HostInputs handles alive until their final consumer releases the job.

### Root manifest reader

The standalone check now joins ../shared/root_manifest.lsrk without
copying its definition into the group sources. The adapter passes
the original bytes into at_catalogue_manifest. It keeps the result
as text or an error and lends successful text to the existing frame
call. The oracle extracts the original workspace edit test and checks
its inputs against Rust before hashing. The metadata test count comes
from the names in the two linked logs. Use the group coverage.csv
when refreshing the metadata row in aggregate.csv.
