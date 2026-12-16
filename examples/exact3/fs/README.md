# exact-fs in Laser K

Experimental port at Exact3 fa6a2bcc with Laser 3214567e and Rust 1.100.1.
See [the audit response](AUDIT-RESPONSE.md) for regressions and limits. The table
is the interface plan for the public modules app_fs, documents, fs, fs_more,
fs_roots and their lib reexports. Coverage records delivered portions.
All K names in the table have prefix `efs_`. Variants follow Rust order
starting at zero unless noted. Inputs are borrowed synchronously. Text
uses validated UTF-8 bytes. One ABI loan has a u32 length. Unix normalization
uses u64 offsets across loans. Byte budgets, file sizes and identities
also use u64.

| Rust public interface | K counterpart | State and publication |
|---|---|---|
| FsError (Denied, NotFound, IsDirectory, PermissionDenied, Locked, OutsideRoot, Unavailable, InvalidArgument, Io), failed, from_io, message, Display, Error | ErrorBody, failure_view, io_error, message | K chooses variant and diagnostic, host supplies OS detail |
| admit | admit_operation, grant_spelling and permit | borrowed exact-grants rows, K matches components and selects denied capability |
| RESULT_BYTES, READ_BYTES, RESULT_LIMIT, ResultLimits.bytes, Default | RESULT_BYTES, READ_BYTES, RESULT_LIMIT, limit, budget, finish | K manages indexed limits on a thread-local loan, restored on return or unwind |
| FsContext {grants,directories,roots,documents,locks,limits}, new | context arguments to dispatch and step | caller retains one session, K owns operation state |
| FsOp {ReadFile, WriteFile, AppendFile, AtomicWriteFile, ReadDir, Mkdir, Remove, Stat, Rename, CopyFile, Realpath, Lstat, Readlink, Access, Chmod, Symlink, Digest, Flock, Unlock}, required, takes_second_path | opcode, required, second | immutable masks, read bit 1 and write bit 2 |
| Stat {size,is_file,is_directory,modified_ms,mode,is_symlink}, FsResult {Done, Bytes, Text, Names, Stat} | stat_size, stat_bytes, modified, mode_bits and request tags | K charges and publishes one result, host moves into Rust API type |
| normalize, realize, fs::admit (admit_fs) | normalize, normalize_window, realize, realized, host_parts, admit | K component stack or reverse scan, host canonicalization completion, K double admission |
| perform, run, run_with_context, run_with_documents, run_with_limits | perform, step, route, dispatch, dispatch_error | K issues one request at a time and consumes its completion |
| open_read, read_bounded_file | open_policy, reach_action, link_step, walk, read | K walks parents, checks type, capacity and cancellation, caller takes successful file or bytes |
| AppDirectories, new, snapshot, open_file, read_capped, read_bounded | app_root, snapshot, single, open_policy, reach_action, link_step, walk, read | session retains three optional pinned descriptors and physical paths, K chooses slot and walk |
| AppDirectories::stage, Staged, write_all, publish, publish_if, Drop | atomic with staged flag and temp | K owns temporary entry through successful rename, then only directory sync remains |
| AppDirectories::prepare_atomic, AtomicTarget, write, extended | single, atomic, extend | K retains parent slot and leaf, chooses temp name, cleanup and commit |
| AppDirectories::publish_file | publish_source, transfer | K orders checks, rename and both syncs including retry after missing source |
| resolve_sqlite, app_fs::validate_sqlite_location (Windows) | sqlite and single, Windows pending | K checks grant, parent identity and file kind, host reads identities |
| DOCUMENT_PREFIX, DocumentAccess {Read,Write}, Documents, DocumentGuard | DOCUMENT_PREFIX, required, lease request and guard slot | host invokes provider and retains guard until release |
| DocumentLease, root, directory, selected_file, selected_file_named | lease, lease_request | K validates target and guest name, host owns retained descriptor |
| DocumentErrorKind {NotFound, PermissionDenied, InvalidPath, Unsupported, IsDirectory, NotDirectory, DirectoryNotEmpty, AlreadyExists, ResultLimit, Io}, DocumentError.kind, new, From, Display, Error | document_error, document_display, guest, located, win_extent, win_decode, win_name, win_located | K discards host path, publishes only guest diagnostics |
| run_document, copy_document | dispatch with direct set, provider, lease_request, doc_platform | K checks both grants before copy and retains lease through transfer |
| fs_more::digest | argument, decode_part, trim_span, digest_part, stream, digest | K streaming SHA-256/384/512, block, count, final hex |
| LockTable, new, Default, len, is_empty, lock, take, unlock, Drop | locks commands 0..2, acquire, capacity, grow, decimal_part, timeout, handle | K owns session IDs, slots, timeout and release, host attempts flock and keeps files alive |
| FsRoots {home,bundle,known_folder}, Default, guard_known_folders, resolve_known_folder | namespace, protect, resolve | session retains paths and resolver, K owns read-only policy and protected entries |
| KnownFolderResolver, KnownFolder {path,directory}, From path or pair | resolve request and completion | host resolves on each use, K verifies root |
| KnownFolderGuard::protect, is_known_folder, copy_io_error | guard_insert, guard_check, guard_lookup, native_prefix, known, copy_error | K accumulates refusals and chooses errno or text |
| Private Windows modules including NativePath, WindowsAgentFolders, Directory, Kind, Target | windows_path, validate_name, open_known, windows_prefix, grant_components | K lexical checks, recall request and selected Windows operations below. NT calls stay with the host |

### Windows requests at rung 1

The four implementation files in `windows/` import one `EfsWinStep` from `fields.lsrk`.
Each operation starts with a fresh error and index of zero. The caller
executes the pending request and returns its completion. K edits the
record in place and returns whether another effect is pending. The
request numbers and input conventions are documented beside each entry.
No live NT adapter is linked on Linux.

| Pinned Rust method | K entry | Boundary |
|---|---|---|
| Directory::file, write, write_checked | win_access, win_write | K selects desired access and disposition, checks the token, orders rechecks, publication and cleanup. Rust still constructs names and operates on NT handles. |
| AppDirectories::stage and Staged::write_all, publish, publish_if, drop | win_stage | K schedules parsing, admission, creation, caller-selected writes, sync, callback, rename and drop. The driver models a caller that abandons on a failed write. Rust still resolves paths, grants and document operations. |
| validate_sqlite_location | win_sqlite, win_sidecar | K spells the database and its three sidecar leaves and orders the parent open and four lookups. Only an absent leaf is accepted; a non-regular entry or other status stops the walk. Rust still splits parent and leaf and opens the NT handles. |
| remove, perform(Realpath) | win_retry, win_final | K chooses delay, retries and final path buffer size. The host executes a pass or sleep and fills a UTF-16 buffer. Traversal, decoding and other operations remain Rust. |
| Target::pin | win_pin | K clones the root, requests one child per ancestor, keeps the parent at slot i and leaves the final part unopened. Rust stores the handles. |
| mkdir, atomic in fs_known_windows | win_mkdir, win_exclusive | K retains opaque handles in a caller-lent slot per component and records reverse cleanup failures. Atomic cleanup requests deletion through the held handle. Rust still resolves agent folders and assembles diagnostics. |
| create in fs_known_windows | win_create | K validates every name before the known folder opens, then routes mkdir, ancestors, realpath entry, atomic, source kind, exclusive create and copy or write. Rust still validates each name, joins the realpath text and runs the copy loop. |
| Directory::selected, document_file | win_document | K orders validation, metadata, clone, child open for FILE_READ_DATA and metadata, and keeps the three local refusals apart from host IO status. |

`oracle/windows.py` extracts the original method bodies at run time.
The `rust_spans` arrays in evidence.json give their line ranges. The Rust harness records requests, completions and
outcomes using deterministic stand-ins for unavailable calls. It does
not supply a Windows implementation. The generated K callers import the
real modules and check each transition. The twelve exported functions
are also replaced individually by early returns that must fail replay.
These probes cover part of each row. Neither the live Windows crate
nor its recall test ran. Count the rows only at rung 1.

A pending operation retains no borrowed pointer across calls. Host requests
carry indices into caller-owned storage. On ordinary failure only reported
progress survives. A trap discards unpublished state with unknown charge.
A completed rename can survive a later sync failure. Do not retry blindly.

## Reproduction

Run `./check.sh` here with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR set. RUST_TREE points to the pinned Exact3 tree
and defaults to `../../../../rust`. The lane environment supplies the
tools and caches. The full command uses Cargo offline and locked, Lean,
rustc 1.100.1, its installed wasm32 compiler builtins, Node and kmutate.
The environment also supplies EXACT3_PIN and LASER_PIN (or K_PIN).
LASER points to the built executable inside its Git checkout. The runner
checks HEAD against the compiler pin and records the output of
`rustc --version` in RUST_TREE. On Linux and macOS the same
integration and bypass checks run with Cargo release LTO disabled for
the archive link. The benchmark uses getrusage and reports KiB.
The runner tries wasm-ld on PATH and then
Rust's bundled linker. If neither exists it records a skipped Wasm
link and Node execution. Both Lean targets remain required. Each
vendored base file must match the newest published snapshot byte for byte.
The runner reads version 2 test reports. It requires the requested path,
a complete entry and no entry errors even for negative tests.
Build output stays under the configured target and cache directories.
The full run regenerates vectors and evidence.json and checks the recorded
mutations as described below.

* `./check.sh k` audits the join and builds the native library with Lean.
  It also builds each Windows decision module. This mode works with the
  Rust tree absent.
* `./check.sh windows` runs the separate Windows decision checks with
  the pinned Rust source and scripted host completions.
* `./check.sh adapter` compares the bridge with existing vectors and
  runs the native bypass checks.
* `./check.sh generated` runs the seeded native differential and the
  archive-free bypass check. The full command includes both.
* `./check.sh quick` also harvests and replays all three K test arms.
  Only the full invocation adds mutation testing and Wasm verification
  and replaces the evidence file.
* `./check.sh bench` prints nine paired operation-mask samples and shared
  process peak RSS.

## Generated inputs and bypass check

Each iteration of oracle/generated.rs composes a path, a Windows
drive spelling, a filename, document lease inputs, a byte argument
and a digest choice. The native K library and pinned Rust process
one million iterations. The seed and completed count come from the
executable. The first failing comparison prints its index and inputs.
No generated path reaches the host filesystem. A temporary file carries
digest bytes. The oracle links exact-fs and includes the original
private Windows module, Unix path parser and argument helper. It uses
serde_json only on the Rust side to check the encoded length charge.

The native generator checks drive parsing and grant components,
Windows leaf validation and recall decisions, Unix normalization,
known-folder detection and resolution, app directory selection and
components, the four document lease constructors, JSON string cost,
mode, access, timeout, lock number parsing and SHA digests. Its
grammar includes repeated separators, long and empty components,
nested paths, device spellings, control characters, UTF-16 limits,
whitespace, integer limits and every possible byte in numeric input.
oracle/grammar.rs also compares publication parents and leaf spans,
both forms of protected prefix, replaceable links, lossy arguments
and strict UTF-16 decoding against Rust. The same loop checks raw Unix
parent and leaf spans, streamed lossy decoding, decimal compaction
and ASCII case conversion in long digest diagnostics. The growth run checks lock
IDs, bucket links, reuse, removal, drain and AVL heights at four sizes.
Malformed UTF-8 is exercised on byte APIs. Rust string inputs are
valid UTF-8. These comparisons do not run the OS effect sequences.

Two further programs compare the actual adapter with the original
Rust library. oracle/admission.rs generates a million typed grants
and operations, including comma and NUL in native operation names,
arbitrary case in origins and long host labels. oracle/wide.rs
compares a million normalization calls with 1 to 19 byte windows.
It also passes the public API slash strings of lengths 2³²−1, 2³²
and 2³²+1. Repeated read-only mappings of one temporary block keep
the file and physical working set small on the two 64-bit hosts.

The first negative control omits the native K archive and makes all
bindings return defaults. Session isolation and all three Windows
path tests must fail. The next control traces the normal calls in
five Rust test programs. For each binding called by the adapter it
returns an FFI error on that binding's first call in a fresh process.
The harness checks the specific error, the process failure and the
set of bindings against the call sites in oracle/adapter. A second
control supplies the first successful scalar observed in the matching
control run. A marker after the actual FFI call must be set before the
wrapper can publish any result. Each skipped call must fail with its own
name, including when a scalar happens to be correct. These probes are
generated in scratch. The full run
also replaces each public K body separately with a zero or false
return. The Pilot replay must fail a test for every substitution,
including helpers called only from K. evidence.json names the failing
suite or case for each entry. Separate runs inject successful but
incorrect results for copy identity, guard checking, grant admission
and publication spans, JSON quoting, timeout, stat charge and final
quota checks. The copy, guard and four charge or timeout substitutions
must change their specific host observations without a crash.
oracle/audit_calls.rs exercises real file and lease failures and compares
the exact variant, public message and callback count. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the individual regressions.

## Mutation checks

The full command first replays the joined library and all cases with
laser test. It checks the hand-selected mutations with the same three
arms. The additional sweep uses the unmodified syntax, IR and Pilot
libraries from the running compiler's commit. The runner extracts that
commit under CARGO_TARGET_DIR and builds those libraries offline. The
small Rust driver evaluates the zero-argument K tests with the same
five-million-step allowance per case as laser test. It stops on the
first false value or trap. It evaluates no Rust filesystem code.

`oracle/sweep-pins.json` binds each file's results to its original
compiler pin and a SHA-256 digest of the implementation, replay cases,
Pilot driver, seed, sample size, compiler pin, every vendored file and
archived rows. The Windows inputs
include the shared record and each module's own generated caller.
A changed digest causes a fresh sweep of that file. Unchanged rows
keep their original pin. The check recomputes counts from the TSV and
checks the survivor explanations on every run. The separate focused
and bypass faults always run.

Run `python3 -B oracle/sweep.py all` for just the sweep. To investigate
one file with the same toolchain, run `python3 -B oracle/sweep.py prepare`,
then `kmutate fs.lsrk --root . --run 'python3 -B oracle/sweep.py'`.
In a lane, setting FS_ENV to the lane environment file lets the sweep
source it inside each command. Each main-suite copy joins its own source,
oracle/trace.lsrk, oracle/edges.lsrk, any matching file under
oracle/regressions/ and the four checked-in vector files. The ordinary
replay and individual K body substitutions include every regression file.
A Windows copy uses its own module, shared record and generated cases.
The seed is 1 with 40 faults per implementation. The full command checks
the observed survivor list against mutation-survivors.tsv, including
multiplicity. It counts rejected syntax separately from failed tests.

## Path normalization across the ABI

The public Unix adapter selects a bounded window at one MiB.
Smaller paths use the forward K component stack. For larger paths
wide.lsrk works backwards. It tracks the unread prefix, the end of
the current component, pending parent components and the output
cursor. K directs the host to move retained ranges including their
leading slash. A dot or UTF-8 scalar can straddle a window. Errors
keep the full original spelling. The typed input is already a Rust
str. Large operation arguments use separate windows. K consumes up
to three extra bytes at the boundary of a UTF-8 scalar, tracks trailing
whitespace with u64 cursors and preserves the sign of a compacted
decimal. It also decodes directory names. A Unix component span marks
the last component by reversing its offsets, leaving all 32 bits for
each offset. Guard and lock table growth saturates at u32::MAX.

Remaining single-slice inputs include dispatch paths outside normalize,
lease storage, packed grant tables and diagnostic payloads. A 4 GiB
loan on those interfaces can still fail length conversion in the
generated wrapper. The bridge unwraps those results. The differential
does not establish general parity beyond that range.

`./check.sh oversize` measures this. It calls twelve public entries
with 2³²-byte strings on both libraries, in three shapes. At 9d88fb3ada
it fails with 6 agreeing and 30 differing. `normalize` and `digest`
agree. `is_known_folder`, `open_read`, `run`, `resolve_sqlite`,
`resolve_known_folder` and `LockTable::take` and `unlock` panic in the
u32 conversion, where Rust answers. The fs.rs, fs_roots.rs, fs_more.rs
and app_fs_unix.rs rows are therefore partial. A run takes about
19 minutes and 30 GB, so the default check does not include it.

## Delivered boundary

The order file joins the checked-in K sources in scratch. The Rust
test library exposes the public layouts in oracle/adapter/types.rs.
The harness checks them against the pin and links the bridge without
the stock exact-fs library. Session inputs include exact-grants values,
roots and callbacks. The Unix bridge translates those values and
native status codes, calls the OS or provider, lends initialized storage
and keeps the owning Rust handles, guard objects and mutexes live.
The interface uses scalar tags, offsets and bounded slices. Linux uses procfs
for descriptor paths. Darwin uses F_GETPATH and renameatx_np with
RENAME_EXCL. Only Linux was available for this run. Terminal
operating-system failures can unwind
the host loop directly. K handles stateful recovery and cleanup.

| State | K owner | Host responsibility |
|---|---|---|
| Grant, error and routing | admit_operation, grant_spelling, failure_view, route, dispatch, unix_detail | Translate enum payloads and native errno, supply OS display strings |
| Native path | select, reach_action, reach_next, link_step, follow, protected_tail | Open one component, return metadata and link bytes, keep directory handles and OS paths |
| Results | budget, read, decode_part, append_name, sort_names, finish | Lend a thread-local stack, byte and offset storage, poll cancellation and marshal published values |
| Unix effects | step, directory_step, leaf_check, remove_drive | Perform requested file actions, lend file and readdir slots per depth |
| Publication | atomic, transfer, create_io | Retain source and target parents, run requested copy, sync, cleanup and rename, report Drop |
| Session | lease_request, locate_next, guard_insert, guard_check, acquire, locks, stream | Invoke providers, resolve roots, supply entropy, clock readings, lock attempts, digest blocks and synchronized file slots |

The app_fs.rs selector includes inactive fallback errors, callback
suppression and target identity. Public known-folder grant syntax at
this pin prevents end-to-end admission of create-only calls. Separate
probes cover the resolver, guard and private create_below path.

Live Windows handle operations and validate_sqlite_location remain
at the pin. The portable Windows path tests run on Unix. The source
contract reads ten inputs across seven files. A separate replay uses a
temporary mirror checked byte for byte after K-directed reads. Its text
assertions still inspect the pinned Rust. No dependent of exact-fs exists
at the pin. The seven unchanged crate tests alone cannot establish rung 3.

## Accounting

The local port has 2,313 K lines in the main join, 292 in the Windows
modules and 2,744 vendored lines. The two base files match snapshot 007. Only the integer API from number.lsrk
enters the join. The eleven grants files match the port at 03cc742837.
Typed origins require only gr_family_scheme from origin.lsrk. The
operation reader takes gr_after_separator from process.lsrk.
Scaffolding is excluded.
The oracle has 3,270 Rust lines in oracle/, 938 in oracle/windows/
and 2,964 in oracle/adapter/, including 97 checked-in declaration lines.
It also has 825 K trace and boundary test lines plus 344 K regression lines,
966 Python lines, 11 JavaScript lines, 24 shell lines,
122 focused mutation rows and
600 sweep rows. Generated cases occupy 3,010 lines in the main suite
and 4,508 lines in the Windows suite. The 19 lines of host probes
in repro/ are separate.
Generated bindings stay in scratch.
Coverage totals count the original Rust rows using the brief's line
numbers. They measure file coverage, with no production parity claim.
