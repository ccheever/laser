# exact-fs in Laser K

Experimental port at Exact3 fa6a2bcc. No production replacement. The table
is the interface plan for the public modules app_fs, documents, fs, fs_more,
fs_roots and their lib reexports. Coverage records delivered portions.
All K names in the table have prefix `efs_`. Variants follow Rust order
starting at zero unless noted. Inputs are borrowed synchronously. Text
uses validated UTF-8 bytes. Indices and lengths use u32, byte budgets,
file sizes and identities use u64.

| Rust public interface | K counterpart | State and publication |
|---|---|---|
| FsError (Denied, NotFound, IsDirectory, PermissionDenied, Locked, OutsideRoot, Unavailable, InvalidArgument, Io), failed, from_io, message, Display, Error | error code 1..9, io_error, message | K chooses variant and diagnostic, host supplies OS detail |
| admit | admit_operation and permit | borrowed exact-grants rows, K matches components and selects denied capability |
| RESULT_BYTES, READ_BYTES, RESULT_LIMIT, ResultLimits.bytes, Default | RESULT_BYTES, READ_BYTES, RESULT_LIMIT, limit | K checks per-call envelope, no mutable global |
| FsContext {grants,directories,roots,documents,locks,limits}, new | context arguments to dispatch and step | caller retains one session, K owns operation state |
| FsOp {ReadFile, WriteFile, AppendFile, AtomicWriteFile, ReadDir, Mkdir, Remove, Stat, Rename, CopyFile, Realpath, Lstat, Readlink, Access, Chmod, Symlink, Digest, Flock, Unlock}, required, takes_second_path | opcode, required, second | immutable masks, read bit 1 and write bit 2 |
| Stat {size,is_file,is_directory,modified_ms,mode,is_symlink}, FsResult {Done, Bytes, Text, Names, Stat} | stat_size, stat_bytes, modified, mode_bits and request tags | K charges and publishes one result, host moves into Rust API type |
| normalize, realize, fs::admit (admit_fs) | normalize, realize, admit | K component stack, host canonicalization completion, K double admission |
| perform, run, run_with_context, run_with_documents, run_with_limits | perform, step, dispatch | K issues one request at a time and consumes its completion |
| open_read, read_bounded_file | open_policy, walk, read | K walks parents, checks type, capacity and cancellation, caller takes successful file or bytes |
| AppDirectories, new, snapshot, open_file, read_capped, read_bounded | app_root, snapshot, single, open_policy, walk, read | session retains three optional pinned descriptors and physical paths, K chooses slot and walk |
| AppDirectories::stage, Staged, write_all, publish, publish_if, Drop | atomic with staged flag and temp | K owns temporary entry through successful rename, then only directory sync remains |
| AppDirectories::prepare_atomic, AtomicTarget, write, extended | single, atomic, extend | K retains parent slot and leaf, chooses temp name, cleanup and commit |
| AppDirectories::publish_file | transfer | K orders checks, rename and both syncs including retry after missing source |
| resolve_sqlite, app_fs::validate_sqlite_location (Windows) | sqlite and single, Windows pending | K checks grant, parent identity and file kind, host reads identities |
| DOCUMENT_PREFIX, DocumentAccess {Read,Write}, Documents, DocumentGuard | DOCUMENT_PREFIX, required, lease request and guard slot | host invokes provider and retains guard until release |
| DocumentLease, root, directory, selected_file, selected_file_named | lease | K validates target and guest name, host owns retained descriptor |
| DocumentErrorKind {NotFound, PermissionDenied, InvalidPath, Unsupported, IsDirectory, NotDirectory, DirectoryNotEmpty, AlreadyExists, ResultLimit, Io}, DocumentError.kind, new, From, Display, Error | document_error, document_display, guest, located | K discards host path, publishes only guest diagnostics |
| run_document, copy_document | document, copy | K checks both grants before copy and retains lease through transfer |
| fs_more::digest | digest | K streaming SHA-256/384/512, block, count, final hex |
| LockTable, new, Default, len, is_empty, lock, take, unlock, Drop | locks commands 0..2, wait, timeout, handle | K owns session IDs, slots, timeout and release, host attempts flock and keeps files alive |
| FsRoots {home,bundle,known_folder}, Default, guard_known_folders, resolve_known_folder | namespace, protect, resolve | session retains paths and resolver, K owns read-only policy and protected entries |
| KnownFolderResolver, KnownFolder {path,directory}, From path or pair | resolve request and completion | host resolves on each use, K verifies root |
| KnownFolderGuard::protect, is_known_folder, copy_io_error | protect, known, copy_error | K accumulates refusals and chooses errno or text |
| Private Windows modules including NativePath, WindowsAgentFolders, Directory, Kind, Target | windows_path, validate_name, open_known, windows_prefix, grant_components | K lexical checks and recall request, four NT modules untouched |

A pending operation retains no borrowed pointer across calls. Host requests
carry indices into caller-owned storage. On ordinary failure only reported
progress survives. A trap discards unpublished state with unknown charge.
A completed rename can survive a later sync failure. Do not retry blindly.

Source lane-env.sh, then run `./check.sh` here for evidence or
`./check.sh bench` for paired timings. The benchmark prints nine raw pairs and shared process peak RSS.

## Delivered boundary

The table gives the public mapping. The ownership ledger below qualifies
the plan for this build. See coverage.csv for each Rust file. This is
a research port. The adapter still does work beyond forwarding.

* The order file joins the checked-in K files in scratch. The build uses
  no original Rust filesystem function in the adapter. K has the grant
  predicates, path and name validation, operation decisions, quotas,
  SHA-2, lock slots, read and publication transitions, directory sorting,
  batch removal decisions and guest error classification. Direct perform
  takes already selected paths. The confined API uses dispatch and step.
* A session lends mutable state and retains all native handles, strings,
  provider guards, resolver closures, mutexes and growable storage.
  K advances slots and byte counts. The adapter marshals Rust values,
  drives the I/O loops, provides the allocation, invokes OS entropy and
  callbacks, and closes handles. It also retains some path traversal,
  error mapping, copy and recursive frame management. A process using
  the test bridge still needs Linux libc and procfs.
* The app_fs.rs selector has platform and fallback. Slots 0–15 in
  oracle/private.rs cover the ordinary unavailable results. Slots 16–17
  return unsupported document I/O and slot 18 keeps the unit target.
  The Linux implementation uses snapshot, walk, step, remove_step and
  create_step. Atomic state stores request, first error, temp ownership
  and rename commitment. Transfer state stores request, prior existence,
  commitment and failure. The bridge keeps parent descriptors and the
  actual temporary name. Its Drop path drives abandonment before rename.
* The Windows file APIs and validate_sqlite_location remain in the
  pinned reference. Only portable lexical and recall decisions were
  exercised. The source test reads ten inputs across seven files.
  Its second run uses a temporary mirror checked byte for byte after
  K-directed reads. Its text assertions still inspect the pinned Rust.
* Run from the lane with the supplied environment. The full command
  requires the pinned Rust checkout, Cargo's offline cache, generated
  native ABI support, Lean, the installed wasm32 compiler builtins and
  Node. It regenerates vectors and evidence. The adapter shortcut
  `./check.sh adapter` compares with existing vectors only.

## Accounting

The local port has 1,307 K lines plus 1,597 unchanged vendor lines.
Scaffolding is excluded. The oracle has 1,507 Rust lines outside
adapter/, 2,341 Rust lines in adapter/, 155 K trace lines, 271 Python
lines, 11 JavaScript lines and 6 shell lines. There are 59 mutation
rows and 2,108 generated text lines. Generated bindings and the 96
extracted declaration lines live in scratch. These figures are physical
line counts. Rungs track Rust rows at the pin, including partial rows,
and do not imply that every line on those rows is ported.
