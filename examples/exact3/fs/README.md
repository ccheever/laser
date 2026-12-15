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
| admit | permit | borrowed exact-grants rows, K matches components and selects denied capability |
| RESULT_BYTES, READ_BYTES, RESULT_LIMIT, ResultLimits.bytes, Default | RESULT_BYTES, READ_BYTES, RESULT_LIMIT, limit | K checks per-call envelope, no mutable global |
| FsContext {grants,directories,roots,documents,locks,limits}, new | context arguments to step | caller retains one session, K owns operation state |
| FsOp {ReadFile, WriteFile, AppendFile, AtomicWriteFile, ReadDir, Mkdir, Remove, Stat, Rename, CopyFile, Realpath, Lstat, Readlink, Access, Chmod, Symlink, Digest, Flock, Unlock}, required, takes_second_path | opcode, required, second | immutable masks, read bit 1 and write bit 2 |
| Stat {size,is_file,is_directory,modified_ms,mode,is_symlink}, FsResult {Done, Bytes, Text, Names, Stat} | stat, result tag and payload | K charges and publishes one result, host moves into Rust API type |
| normalize, realize, fs::admit (admit_fs) | normalize, realize, admit | K component stack, host canonicalization completion, K double admission |
| perform, run, run_with_context, run_with_documents, run_with_limits | step, dispatch | K issues one request at a time and consumes its completion |
| open_read, read_bounded_file | open, read | K walks parents, checks type, capacity and cancellation, caller takes successful file or bytes |
| AppDirectories, new, snapshot, open_file, read_capped, read_bounded | roots, open, read | session retains three optional pinned descriptors and physical paths, K chooses slot and walk |
| AppDirectories::stage, Staged, write_all, publish, publish_if, Drop | stage, write, publish, discard | K owns temporary entry through successful rename, then only directory sync remains |
| AppDirectories::prepare_atomic, AtomicTarget, write, extended | prepare, atomic, extend | K retains parent slot and leaf, chooses temp name, cleanup and commit |
| AppDirectories::publish_file | transfer | K orders checks, rename and both syncs including retry after missing source |
| resolve_sqlite, app_fs::validate_sqlite_location (Windows) | sqlite, sidecars | K checks grant, parent identity and file kind, host reads identities |
| DOCUMENT_PREFIX, DocumentAccess {Read,Write}, Documents, DocumentGuard | DOCUMENT_PREFIX, access, lease request and guard slot | host invokes provider and retains guard until release |
| DocumentLease, root, directory, selected_file, selected_file_named | lease | K validates target and guest name, host owns retained descriptor |
| DocumentErrorKind {NotFound, PermissionDenied, InvalidPath, Unsupported, IsDirectory, NotDirectory, DirectoryNotEmpty, AlreadyExists, ResultLimit, Io}, DocumentError.kind, new, From, Display, Error | document_error, guest | K discards host path, publishes only guest diagnostics |
| run_document, copy_document | document, copy | K checks both grants before copy and retains lease through transfer |
| fs_more::digest | digest | K streaming SHA-256/384/512, block, count, final hex |
| LockTable, new, Default, len, is_empty, lock, take, unlock, Drop | locks, acquire, take, release | K owns session IDs, slots, timeout and release, host attempts flock and keeps files alive |
| FsRoots {home,bundle,known_folder}, Default, guard_known_folders, resolve_known_folder | namespace, protect, resolve | session retains paths and resolver, K owns read-only policy and protected entries |
| KnownFolderResolver, KnownFolder {path,directory}, From path or pair | resolve request and completion | host resolves on each use, K verifies root |
| KnownFolderGuard::protect, is_known_folder, copy_io_error | protect, known, copy_error | K accumulates refusals and chooses errno or text |
| Private Windows modules including NativePath, WindowsAgentFolders, Directory, Kind, Target | windows_path, windows_folder, windows_directory, windows_target | K lexical checks and policy, NT host required for handles |

A pending operation retains no borrowed pointer across calls. Host requests
carry indices into caller-owned storage. On ordinary failure only reported
progress survives. A trap discards unpublished state with unknown charge.
A completed rename can survive a later sync failure. Do not retry blindly.

Source lane-env.sh, then run `./check.sh` here for evidence or
`./check.sh bench` for paired timings. Scaffolding at interface freeze
is zero lines. It never counts as ported code.
