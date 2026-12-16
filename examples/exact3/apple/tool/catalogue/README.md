# Apple catalogue

The catalogue owns archive preparation, the machine store and publication.
Its eight Rust paths stay together. The sibling catalogue_inputs group
owns input discovery, the recipe list and snapshot verification. The
[lead handoff](../PLAN.md) defines the boundary. This table maps
the implemented interfaces. The [coverage rows](coverage.csv) record what runs in K.

| Rust entry | K counterpart | Owner and result |
| --- | --- | --- |
| root_manifest_input | at_catalogue_manifest | The job lends UTF-8 input and keeps the canonical workspace bytes or first error. |
| declared, read, prepare | at_catalogue_hourly_declared, at_catalogue_reads, at_catalogue_prepare, at_catalogue_verify | The job selects a reader, private build or publication. Only the verified directory escapes. |
| force_build_directory, archive_command, device_cargo | at_catalogue_option and at_archive_config, at_catalogue_launch, at_host_build_next | The caller supplies the original argument spans and receives an ordered replacement and process request. |
| compile_archive, cargo_configuration, cargo_messages | at_catalogue_compile and at_catalogue_fresh, at_catalogue_configuration, at_cargo_row and at_cargo_messages | The job owns argument order, stream position, selected Cargo records and refusals. |
| compile_resident, compile_resident_in, compile_resident_with | at_catalogue_resident, at_catalogue_resident_path, at_catalogue_resident_text | One attempt owns its candidate directory and compiler request. |
| CARGO_CONFIG_LOG | at_catalogue_resident_text(1, …) | The catalogue defines the log name once. |
| ResidentInputs, marker, verify | AtResidentInputs, at_resident_hold, at_resident_reopen, at_resident_release | A resident retains the lock until verification finishes and the caller releases it. |
| ReadFiles, with_cargo_home, watch, read, freeze_cargo_home, unchanged, configured | AtReadFiles, at_home_candidate, at_chain_step, at_catalogue_read_action, at_catalogue_read_step, at_catalogue_key_step, at_freeze_step, at_catalogue_unchanged, at_catalogue_key_path and at_catalogue_key_lookup | The read job owns paths, watched identity, metadata, configuration order and snapshot handle. It releases descriptors on exit. |
| host_commands, host_recipes, prepare_host, host_artifacts | at_host_build_word, at_host_metadata, at_host_build_next, at_catalogue_host_artifacts | The job retains three Cargo streams in recipe order. It publishes one complete AtHostInputs or the first error. |
| publish, publish_with_compiler | at_publish_next, at_publish_recipe, at_publish_note | The publisher sequences restoration, compilation, validation, commit and cleanup. |
| read, private_prebuilt, fixture_directory | at_catalogue_handoff, at_catalogue_display and at_catalogue_prepare | The job retains the first error or returns the private or keyed directory. |
| run_catalogue_tool, flag, configured | at_runtime_loader, at_runtime_flag, at_runtime_config | The caller lends byte spans and retains ownership of process handles. |
| DeviceWrapper, read, publish | AtDeviceWrapper, at_wrapper_bytes, at_wrapper_digest, at_catalogue_wrapper_step | The job owns input bytes, path and digest through rename or cleanup. |
| requires_mac, prepare, read, prepare_host, device_cargo on a non-Unix target | at_catalogue_remote | K returns the environment failure for all entries without altering arguments or requesting a process. |
| MAX_BYTES, Store, new, machine, publication, restore, disable | AT_STORE_MAX_BYTES, AtStore, at_store_new, at_store_machine, at_store_publish, at_store_restore, at_store_disable | The store owns its root, byte limit and first disable reason. One publication borrows it. |
| Publication, restore, commit | AtCataloguePublication, at_store_restore, at_store_commit, at_store_release | The publication owns the builder lock and candidate until verification, commit or refusal. |
| activate_catalogue, build_into | at_store_io, at_store_restore, at_store_message | Only the job moves the verified pending tree to its public name. |
| build_lock, lock, remove_if_present, transfer | at_store_build_lock, at_store_io | K names the lock, requests nontruncating open and lock, handles missing directories and chooses clone or copy. |
| check_compiler_inputs, check_build_environment, normalize | at_audit_plan, at_audit_environment, at_audit_normalize | The audit owns ordered records and paths, normalizes components and publishes the first uncovered input. |
| hourly::catalogue | at_catalogue_prepare through the products prebuild entry | The unchanged test helper remains Rust. Its caller owns the test product. |

The original records come from ../types.lsrk. Extended owners live in ../shared/. Job-local handles
index the owning job's stores. The caller borrows successful byte windows
until it releases the job. Per-call operations use byte slices and word
columns with exclusive ends. Names and arguments are text, filesystem
paths are bytes. Absent handles use 0xffffffff. Empty text is present.

The file and environment drivers publish one AtRequest at a time. The adapter may perform
that operation once, return its AtCompletion and provide the requested
bytes. The job checks identity and byte counts before it advances. It
decides which errors permit retry, whether to bypass the store and when
to release watched directories, pending paths and locks. Failures never
publish a partially verified archive. Temporary files and Cargo products
belong to the scratch workspace.

## Non-Unix entries

at_catalogue_remote takes entry 0 through 4 for requires_mac, prepare,
read, prepare_host and device_cargo. It returns an AtFailure in two
words, tag then payload. The payload names the caller's message slot
zero. The returned positive length counts UTF-8 bytes. A short byte
loan returns the negated required length. A short result loan or
unknown entry returns zero. Both loans are unchanged on either failure.
The original functions ignore the simulator, paths and argument values.

Run ./check.sh build for the committed vectors on native and Wasm.
Run ./check.sh for the Rust reference, linked comparison and mutations.
The original functions are compiled by path on macOS. This exercises
the non-Unix implementation without changing the target of the crate.

The catalogue harness has 1,859 Rust reference and probe lines, 2,662 Rust adapter lines and 6,786 Python, JavaScript and shell lines. Counts exclude vectors and generated bindings.

## Cargo arguments

at_catalogue_arguments takes raw argument bytes and a nondecreasing
offset array from zero to the input length. The caller owns both loans.
The result begins with the index of the first separator or argument
count, then the value indices for package, target and target directory.
A missing value has index 0xffffffff. Every subsequent word pair is a
half-open configuration range in the raw bytes.

at_catalogue_archive_path also takes a workspace byte loan and a flag
selecting directory only. Byte zero carries success (0) or an internal
failure (4). The remaining bytes hold the Unix path or error. No NUL
terminator is included. Both exports return zero for invalid spans, a
negative required size on short storage and a positive count on success.
Counts are in output words for arguments and bytes for paths. The caller
discards an incomplete prefix before retrying.

## Cache entries

at_store_check accepts the entry key, record and archive read statuses
and the record and digest bytes. Status 0 is pending, 1 success, 2 not
found and 3 other error. It returns 0 for a miss, 1 to read the record,
2 to hash the archive, 3 for a hit and 4 to return the original I/O error.

at_store_digest borrows 11 private words, a 64-byte tail and a destination
of 64 bytes. Initialize with operation 0 and no chunk. Operation 1 consumes
1 through 131072 bytes. Operation 2 takes no bytes and writes the final
lowercase hex digest. A return of 1 requests more data, 2 publishes the
digest and 0 refuses a malformed call. The caller discards the work area
on read failure. at_store_build_lock publishes the two-byte builder stripe
path. A negative result requests that many bytes with the sign reversed.

For each live directory entry call at_store_stat before requesting metadata.
Zero skips the name, 1 requests archive metadata, 2 requests the entry's
modification time, 3 admits the row, 4 admits it with zero bytes and 5
propagates the I/O error. Only 64-byte ASCII hexadecimal names accepted by
at_store_entry_key reach the ordering step. Use one row per directory name.
Pass Unix seconds as two's complement u64, subsecond nanoseconds and byte
sizes. at_store_prune receives these columns, concatenated names, incoming
bytes, the budget and four disjoint scratch slices of one element per row.
It returns -1 on shape error. Only the indicated prefix of slots is public.
Remove those indices in order under the original lock. Stop on any error.

## Store initialization

Use the single-row operations from [the shared module](../shared/store_rows.lsrk)
for a store handle. The machine lookup takes a 20-word job. Words 9 through
16 carry the request. The last three carry the root handle, byte budget and
disabled flag. Echo generation, sequence, operation and handle on completion,
then the presence bit, zero error, zero data and byte count. Keep the raw
Unix bytes alive across calls. A negative return requests more space and
does not consume the completion. Operation 24 reads an environment variable.
A terminal byte of 0 introduces an absolute path and 4 introduces the error.

The checker compares all 36 environment traces, including empty values
and non-UTF-8 paths. One copy of the Rust method uses the host platform.
The other inverts only the platform constant. It does not exercise a
second operating system. The check runs the full arena API separately
because the large streamed digest fixture needs a custom Wasm stack.

## Store lifecycle

The adapter replaces the entire store file in a private workspace.
`at_store_publish` requests directory creation and builder locking.
`at_store_release` returns the file to close. The three store words
and two publication words are K's private state. The Rust mutex
serializes access to the store row. K sets the disable bit and decides
whether to emit the diagnostic. A disabled store still permits a local
build. The caller supplies the actual one-shot callback behind token 0.

`at_store_restore` consumes the read, build and transfer completions.
`at_store_read` orders the locked existence check, verification, copy and
corruption warning. `at_store_commit` compares the borrowed digest bytes
and directs removal, size checks, staging, pruning, rename and cleanup.
Only `at_store_cleanup` releases a pending directory. The Rust drop
hooks invoke K during an early return as well as on the success path.
The synchronous operations echo their last step and status. The file
driver also matches the job, sequence, operation and handle.

`at_store_stream` requests the open and sets the 128 KiB buffer size.
It selects initialization, read, absorb and finish. `at_store_key`
validates OS bytes through the vendored scalar decoder before
`at_store_message` writes checksum records and diagnostic text.
Rust converts path display and OS error bytes, performs I/O, retains
opaque file handles, and lends storage for K outputs.

The check compares the unmodified store and the linked driver on fresh
directories. It compares output, diagnostics, file names and content
hashes and tests non-UTF-8 components without relying on the host
filesystem to admit them. A probe-only bridge skips each call and
independently substitutes a result after executing it. A marker must
show that the selected call ran. Markers are excluded from comparison.
No change is made to the generated bridge used by the original tests.

## Original provider tests

From the crate root run `./check.sh targets` in a sourced environment,
then `python3 -B catalogue/oracle/input_overlay.py "$AT_WORK/joined" manifest host audit rule normalize record read visit`.
Use a dedicated scratch AT_WORK. The script checks source identity,
installs the adapters in a disposable tree and runs four original cases
through eight entries. Each entry gets a separate invocation to isolate
skip and replacement controls. Two error writers get their own controls.
A probe version calls K and returns Rust's answer. It must remove the
observable effect of each control. Ordinary adapters contain no fallback.

Manifest projections and the three Cargo streams use u32 byte offsets.
Larger single JSON tapes and combined streams need chunking.

## Compiler input checks

K checks the build environment, reads the first make rule, normalizes Unix
paths and maps artifacts to dependency records. `at_audit_visit` requests
canonicalization, a coverage lookup, directory metadata or link metadata
only when needed. The record path must resolve inside the build tree.
An input with a parent component must resolve to its normalized path.
An uncovered symlink cannot trigger recursive enumeration. The Rust shim
executes each operation and supplies OS display bytes and errors. The linked planner handles both Cargo passes and the ordered collections. The K walker chooses each descent, next sibling and return.

The visit oracle uses the pinned functions in a private filesystem tree.
It records real paths and symlinks relative to a fixed fixture prefix.
The standalone vectors check visit outcomes, request order and all six
error forms. See oracle/visit-check.json for the current targeted run.
Earlier audit-check.json and evidence.json describe older snapshots.

## Build-script paths

Use `at_audit_directives` on a UTF-8 build-script record. The output
is a list of start and end offsets into the original bytes. A negative
word count requests a larger loan. On retry discard the partial prefix.
Use `at_audit_location` mode 0 for the join, mode 1 for the manifest
parent, mode 2 for run/stdout and mode 3 for output. A positive
size beyond the buffer asks for more space. The standalone harness
replays the pinned loop and Unix path operations. The planner calls these operations directly. See oracle/location-check.json for the earlier isolated replay.

## Generated audit checks

Run ./check.sh generated after ./check.sh build in the same scratch directory. The full checker also runs the generator. The driver compares the release ABI with the original Rust audit functions and Unix Path operations. The fixed seed and digests are in oracle/generated.json. It covers normalization, dependency record naming, location derivation, visit conditions, environment checks, rerun paths and dependency rules. It does not simulate a full Cargo build.

## Hourly reader

Lend the original Unix bytes of EXACT_HOURLY_PREBUILT to at_catalogue_hourly_declared. A missing variable lends an empty slice. K validates the whole value before matching tokens with the snapshot Unicode whitespace table. The 54 fixed cases include every Unicode whitespace scalar and malformed suffixes after a match.

The generated driver now also checks hourly declarations, Cargo argument spans, directory and archive bytes against pinned Rust. It uses separate seeds for the two input streams and changes only its own process environment. The current oracle/generated.json covers both streams. The single-variant Failure used by the recipe reference makes its catch-all arm unreachable in this standalone executable.

## Compiler input planner

Run ./check.sh targets and ./check.sh audit from the crate directory with one dedicated AT_WORK. The second command compares the current graph with the built source before using the archive. It first probes individual providers, then replaces check_compiler_inputs itself. Each invocation uses a fresh disposable Rust tree. The standalone catalogue build replays 57 traces from the pinned compiler audit and 28 private capacity and framing checks.

at_audit_plan accepts the original stream, workspace and an append-only list of successful observations. A read request receives record bytes. A file probe receives one byte for true or no bytes for false. The K job rebuilds its private maps on each resume and requests only the first missing observation. The host must preserve prior completions, grow private loans on status 4 and discard them on failure. No completed operation repeats. Status 0 publishes the path bytes, record count and ordered path ends. A malformed filename is inspected only after any earlier record has been processed.

The generated oracle compares a million streams against the original control flow with deterministic read, is_file and visit completions. Its independent live test builds a small local Cargo fixture. See oracle/plan-check.json. The current replay strategy repeats parsing work and needs a single u32-addressable observation pool. Large jobs need a persistent cursor or segmented storage.

## Directory traversal and the hourly tier

The host retains a stack of ReadDir handles while at_audit_walk owns its depth. Request 20 normalizes a selected input. Request 8 opens a directory, 21 requests the next item and 22 closes the top handle. Errors stop dispatch and drop the outstanding handles. The trace fixture compares the pinned check_path on nested directories, an empty directory, an uncovered symlink, an early coverage hit and an unkeyed file.

at_catalogue_prepare selects the read or publish route from the raw publisher observation, declaration and platform. at_catalogue_tier derives the run-relative handoff from two parent operations. at_catalogue_verify requests directory metadata followed by a stamp read and distinguishes missing private directories from invalid ones. The fixture substitutes named outcomes for expensive publishing and loading in the route oracle. The linked tests exercise real stamp files and private publication through the original crate. Full publication still has Rust bodies.

## Cargo configuration records

at_catalogue_configuration borrows stderr as UTF-8. Each pair of returned words selects a path in the original log. Preserve duplicates and order. A return of -1 requests more scratch. Any smaller result encodes the negative error length minus one. The occurrence of the exact why_load=Cli word is required even if the log mentions a valid discovered file. The generated driver compares configuration entries and Unix hourly products paths in addition to the earlier readers.

## Archive freshness

`at_catalogue_fresh` consumes the archive's Unix bytes and Cargo JSON lines. K chooses the first compiler artifact with a matching string in its filenames array. A missing or nonboolean fresh field on that row ends the search. Codes 0, 1 and 2 report no boolean, compiled and fresh. Code 3 requests larger scratch buffers. The tape has at least one word per input byte. The caller discards canonical JSON and decoded names after each call.

The standalone build replays 59 original answers and a capacity check. The joined audit compares another million generated receipts and a million planner streams. The complete_module pass replaces catalogue_audit.rs in full with forwarding adapters. The other passes retain original bodies only for negative controls. See oracle/fresh-check.json and ../joined-archive-fresh.json.

## Clean archive retry

The adapter asks K for the archive before inserting the JSON argument, then asks for the target directory and optional device wrapper. K stops scanning configurations at the first separator. It computes the cache path from the selected target's parent. For the local build override, at_catalogue_option names the insertion point and at_archive_config renders the TOML assignment.

The command loop follows at_catalogue_compile. Request 1 runs Cargo. A fresh report leads to 2 for target removal and then 3 for a second command. Result 4 publishes the output, 5 reads a K diagnostic and 6 propagates the command failure. A missing first report and an uncompiled second archive have different diagnostics. The host configures and runs the requested process. Rust still supplies the loader environment. Run the crate's targets and audit modes for the real Cargo timestamp and isolation tests. The isolated catalogue check includes 48 recorded compile_archive traces with controlled OS completions and two ABI tests.

The planner is complete at rung 2 within the u32 slice limits. The 505 seeded edits initially left 118 survivors. With 78 checks the repeat sweep rejected 486. Seven more tests drove short path and manifest arenas, path and scratch limits, a short output loan that fits a path but cannot hold an environment diagnostic and an undersized end table. Replaying all 19 remaining edits rejected five more. The 14 equivalent cases are listed in mutation-survivors.tsv. The manifest failure test stages a private copy of the planner with one byte for its manifest arena. The production planner is also tested verbatim. The Rust adapter retains successful observation bytes for replay and drops file and directory handles on early exit.

## Device wrapper publication

K chooses the lock, staging and snapshot paths. It checks the source header, quotes the checkout, computes SHA-256, requests chmod and hard-link publication, and verifies the cached file type, mode and contents. The host holds the open lock until a terminal result. Only a successful creation of the pending directory arms cleanup. A write, chmod or link failure retains its original error through that cleanup. The launcher uses the catalogue_inputs command selector and the shared TOML renderer.

The reference uses a private directory, the original publish_wrapper body and logging at the I/O calls. The only inline change wraps try_exists so the harness can record and fail that request. The device test runs real Cargo commands against the joined K launcher. See oracle/wrapper-check.json. This does not qualify a simulator or implement the remaining catalogue publication loop.

## Resident archive builds

The per-key lock survives the export. K calls for the blocking wait only when a nonblocking attempt sees contention. Under the archive lock it consumes the previous verification marker or discards intermediates that lack one. It then asks for the command, configuration paths, freshness receipt and private export in order. The job transfers the input lock and loaded paths to the caller on success. Verification requests a marker before the handle closes. Rust lends descriptors and invokes the requested OS operations and callbacks.

Run the wrapper and complete_module sections of the root audit to check the resident adapter. The original device tests exercise cold, warm and abandoned builds, edits undone before verification, publication refusal and waiting across two caches.

## Watched input checks

The reader classifies Cargo configuration files, distinguishes an external Cargo home from a watched workspace ancestor, and requests either chain tracking or retention of the exact bytes. The directory check runs before the file snapshot. The first error or change ends verification. To compare loaded files, K asks for canonicalization of the parent alone. It retains the original path on failure. The adapter lends present paths as a packed byte array and word offsets. K compares Unix components and stops on the first missing path. The diagnostic uses the original spelling.

The reads and complete_module sections of the root audit exercise the original directory swap, temporary configuration and refused resident build cases. The packed table must fit u32 byte offsets.

## Resolving a watched configuration

at_chain_step owns the component cursor and symlink budget. It requests metadata for every significant prefix even if a later parent component removes it. at_chain_path reuses the audit normalizer only up to that prefix. A symlink restarts traversal at the root after K joins its target to the unvisited suffix. Directory and file watches remain distinct. Following a forty-first link returns InvalidInput before requesting its target. The OS adapter carries Unix bytes and propagates any failed operation.

The chain section of the root audit runs the original directory swap test. The separate reference replaces the current-directory query and filesystem observations. It exercises relative, rooted and non-UTF-8 targets, repeated separators, parents, cycles and multiple successive links.

## Preserving Cargo home

at_home_candidate walks the workspace's ancestors in order. The adapter canonicalizes each requested directory and lends the resulting paths for K component comparison. A matching ancestor is used directly. Otherwise K requests the private root, parent links, private home and nonconfiguration links. Even when the three shared locks do not exist, links preserve the original coordination points. K writes the captured configurations in discovery order, requests read-only mode and watches each result. Failure to list a directory or create a link is tolerated. Failure to create a directory, write, protect or watch a configuration ends the operation.

The home section of the root audit removes and replaces the ancestor and freezing decisions independently. The full overlay uses the original devices test with the new reader and watcher traversal.

## Queue and metadata watchers

AtDirWatch holds the platform, queue descriptor and close cursor. AtWatchedDir and AtWatchedSymlink contain the observed identity and the indices of borrowed OS path buffers. The adapter lends filesystem and event results. K chooses whether to open a queue, register or skip a repeated path, close a failed descriptor, retry an interrupted poll and mark a matching token. Directory changes stay recorded even after restoration of the original inode. K checks directories before symlinks. A symlink requires both its own identity and the exact Unix components of its target.

The watch reference compiles the three conditional branches of the pinned implementation with deterministic filesystem and syscall responses. Linux and fallback results are simulations. The separate watch overlay runs the original swap test against live Darwin calls, including cleanup of descriptors.

## Loading a catalogue

at_catalogue_load_step first asks at_catalogue_batch for the ordered arguments and the two sorted, deduplicated input sets. The input provider resolves the selected SDK, packages and targets once. The loader then requests each archive path and at_catalogue_key in recipe order. at_catalogue_entries_digest frames the version and all resulting keys, including duplicates. at_catalogue_label supplies the platform, SDK, resource and output paths.

The root audit exercises the unchanged four- and 32-recipe SDK read-count test. Its linked binary is built with the Rust workspace pin. Set AT_CATALOGUE_DEVICE_TOOLCHAIN to an installed Rust toolchain with the iOS device libraries if the workspace pin lacks that target. In the probe run the harness records the pinned K and Rust results first, then compares both with the alternate runtime. The saved select-check.json reports the two versions explicitly. This machine used stable 1.99.1 for device library lookup only. A failure under the original toolchain remains a failure.

## Publication paths and stamps

at_publish_path accepts borrowed Unix path bytes, including non-UTF-8 components. It selects the lock, staging directory, scratch generation, workspace root, relative archive path, private destination and stamp file. at_publish_stamp chooses the key or the private marker. at_publish_remove excludes the current generation by exact filename. The prefix scan consumes at most one component per input byte.

## Publication under lock

at_publish_next selects the lock, keyed hit, open-store fallback, pending generation, recipe queue, snapshot verification, stamp, activation and best-effort cleanup. at_publish_recipe controls each restore, local compilation, audit, verification and commit. A rejected audit keeps the result private. at_publish_note formats the diagnostics. The adapter holds OS and compiler handles while K owns the decision sequence and recipe outcomes. The joined publisher uses the catalogue_inputs worker implementation and catalogue store.

The additional interruption test takes about 42 seconds here. In an isolated linked checkout, run the ignored interrupted_catalogue_rebuilds_only_missing_archives library test on its own with one test thread. It terminates its own fixture process after the requested number of commits.

## Host build requests

at_host_build_word supplies each metadata or build argument separately. at_host_build_next requests metadata, snapshot creation, wrapper lookup, command construction, execution and host artifact collection. A missing metadata target has its own error. at_host_build_path uses the original target spelling for the wrapper directory. The reference preserves the original functions with deterministic command results. The linked test asks Cargo for the real workspace target and inspects all three commands.

## Cargo metadata

at_host_metadata canonicalizes one value and selects target_directory from its outermost object. A missing or non-string target goes through the host request error. The parser publishes a separate status for a short loan. A syntax failure replays the same base_pull stream for the error text and byte column. The three files in vendor/web-bake match the published toolchain/web-bake implementation. The joined graph selects only the decimal writer from errors.lsrk.

## Direct catalogue helpers

at_runtime_read checks the bypass, stamp and input snapshot in that order. at_runtime_flag returns the first value for an arbitrary flag. at_runtime_config maps the K option spans to the Rust caller's borrowed argument strings. at_runtime_loader distinguishes clearing the loader variable from setting one empty segment, joins raw Unix paths, and rejects a separator within a segment. The environment key is supplied by catalogue_inputs.

## Cargo row iterator

at_cargo_row validates each input line and publishes the byte range of the next accepted value. The original lexical form is lent to base_pull so the Rust caller receives the parsed numeric bits without a second decimal conversion. The adapter materializes the caller's serde_json::Value from K events. Invalid lines are skipped. A CR before LF is removed, while a terminal CR without LF remains part of the accepted line.

## Private directory handoff

The final read uses at_catalogue_handoff. A missing private stamp falls
back to the keyed reader only when the directory is absent. A malformed
entry returns the original failure immediately. at_catalogue_display
formats fixture destinations, process suffixes and the restore count.
The isolated caller supplies filesystem observations, buffers and the
process ID. The ordinary combined adapter has no stock override.
The result recorder distinguishes ReadFiles::read from the hourly read
and rejects duplicate keys before writing its report.

## Replaying original catalogue files

Run `./check.sh catalogue-tests` from the parent directory on macOS.
The default parent check reuses its just-built graph for this step.
The standalone mode rebuilds both targets first. It runs the stock and
linked suites serially in private workspaces. Reserve space for the
resident build and both archive stores. Cache roots are under AT_WORK.
The checker never selects the machine store or boots a simulator.
On other hosts it records the missing Darwin build step by name.

Each libtest child must run exactly one original test. The enumerator
checks every test attribute in the 31 catalogue tests, four publication
tests and four hourly tests. This includes ignored cases. The original
hourly helper is also called for both platforms with and without a
declared prerequisite. File hashes must match the pin. The comparator
checks names, exit codes, toolchains, failure causes and panic locations.
An unexpected failure fails the comparison, even when stock also fails.
When AT_CATALOGUE_DEVICE_TOOLCHAIN is set, the child processes repeat
six cases with that runtime. The original pinned runs stay in the report.
Find the comparison in AT_WORK/catalogue-files/catalogue-cases.json.

The linked copy uses the sibling directory ordering, file observations,
digest, argument, configuration and environment providers. Its Rust
resolver and native storage still belong to catalogue_inputs. No sibling
coverage follows from this replay. The structural guard compares the
catalogue module with the original function inventory, flags stock
fallbacks and verifies the seven forwarding or initialization functions.
Entry::recipe_directory now calls through the K recipe runner. The guard
supplements the return-value controls and cannot establish ownership alone.

The stock publication phase populates a private store. The seed step
copies only committed archive directories into the linked store. It
checks the directory key, the archive digest on both sides and distinct
file identities. The linked run must still find each key, restore its
archive and pass the original publication assertions. For each successful
seven-archive snapshot the comparator checks filenames and SHA-256 values.
The snapshots phase permits stopping after these two calls and resuming
with publications in the same workspace. Each recorded case is run once
per initial pass. Use a fresh AT_WORK for a cold measurement.

The watch adapter uses at_watch_next for duplicate detection and event
delivery as well as verification. The cursor borrows one list for each
lookup. K chooses the row, decides equality or token membership, marks
the first matching event and ends the scan. The shim lends native paths,
keeps descriptors alive and forwards the requested kernel call.

The standalone check and the joined audit each compile this adapter
against the same scripted OS as the original Rust watcher. They compare
all requests and responses for 20 polling, 33 kqueue and 31 inotify
cases. The mock supplies platform errno values because its synthetic
Rust errors contain only ErrorKind. No live Linux kernel was exercised.

### Validating a previous mutation run

The current sweep ledger records the focused program after projection,
its actual test count, provider and source digests, driver scripts,
toolchain identity and the applicable rows of mutation-survivors.tsv.
The checker rebuilds these inputs before reusing a result. A mismatch
requires a fresh sample, limited to 40 trials with one worker. Invalid
totals fail even if every input digest matches. Only the historical
survey includes passes above that cap.

The archived-sweeps.json companion records SHA-256 values of the original
tab-separated logs and the eight follow-up runs. The archived scripts
listed there are those still present in the scratch copies. The replay
hashes in sweeps.json describe the current checker. A new sweep changes
the current evidence and leaves that historical record intact.

### Sequencing watched reads

The borrowed path and home observations first determine a fixed action.
at_catalogue_read_step requests a watch, a file read, any required chain
lookup and retention of an external home configuration. The first error
returns to the caller before another operation can run. The host retains
the original io::Error and bytes until K publishes one of them.

at_catalogue_key_step drains present paths before it requests a loaded
path by index. A missing entry stops the cursor on the first rejected
name. The next parent is never canonicalized. The joined audit checks
the production shim with a scripted filesystem, including errors during
watch, read and chain traversal. A separate executable skips the first
K request or discards its answer for each cursor. Both faults must
change the request log or final result while stock stays unchanged.
