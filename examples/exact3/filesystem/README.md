# exact-filesystem in Laser K

Experimental port of the tooling crate at fa6a2bcc. The Linux host
executes individual OS requests. K decides which call to make, how to
interpret its result and when to release an owned handle. Windows system
calls require a separate host. See the lane BLOCKERS.md for the compiler
probes. Shipping Rust remains in place.

## Interface and ownership plan

The table maps the backend reexports on both platforms. Names denote
joined K functions or records, including internal ones. The binary has
no public Rust API. Coverage records what has actually landed.

| Rust | K counterpart | State and publication |
|---|---|---|
| Kind { directory, regular, len, identity } | FsKind | K value with two u64 identity words and u64 size |
| Directory(pub File) | FsIo and descriptor slots | K owns release order, host owns kernel references |
| refuse | fs_error | K selects message and errno |
| identity | fs_stat, fs_index | K compares device or volume and file number |
| lock_exclusive | fs_acquire | K requests nonblocking exclusion, OS holds until close |
| Directory::root, child | fs_root, fs_child | K validates and walks one component per retained parent |
| parent | fs_parent, fs_relative | K validates the entire relative path before lookup |
| file | fs_file | K requires regular file after open |
| read, read_bounded | fs_read, fs_limit | K owns buffer cursor, limit and excess refusal |
| names, names_bounded | fs_names | K owns enumeration, limit, truncation and sorted slots |
| kind | fs_stat | K rejects links before returning metadata |
| unlink, remove_dir | fs_unlink | K chooses flags and owned parent |
| link, rename | fs_publish | K supplies both parent handles and names |
| write, write_checked, write_cached | fs_write | K owns temp name, sync policy, commit check and cleanup |
| visit_files | fs_visit | K owns traversal stack, paths, filter and visitor result |
| Windows metadata_with_identity, kind_with_times | fs_win_metadata, FsTimes | K selects flags and retains both timestamps, host queries same handle |
| Windows open_confined | fs_confined | K validates root and full spelling, NT host needed for open |
| Windows lock_stream | fs_stream | K checks stream identity, NT host owns lock |
| Windows private_child, private_file | fs_private | K selects access, creation and ACL policy, NT host creates security descriptor |
| main, read_request, operate, response, emit | fs_step | K owns request, reply, session and publication, host supplies line transport |
| Lock | FsLock | K owns root, parent, file, token, previous count and session lifetime |
| retain, release | fs_retain, fs_release | K owns candidates, admission, envelope ordering and referenced digests |

A caller lends disjoint initialized byte storage and a history of completed
effects for one request. A pending effect suspends publication. Resume
only with its result appended. Replay uses recorded results without
executing the completed effects again. Discard unpublished work on trap,
terminate the process and treat charges as unknown. Do not retry a
partially committed operation blindly. The OS may already have published it.

The differential harness in oracle/ is test scaffolding excluded from
coverage. It runs the unmodified reference in a separate process.
