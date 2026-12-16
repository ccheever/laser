# Apple catalogue inputs

This experimental group owns seven Rust paths. The SDK recipe list is
ported. The resolver, command interface and worker runner are partial.
Shipping Rust stays in place.

## Ownership and interfaces

All K entry names below have the prefix at_catalogue_. Handles in the
lead's types.lsrk index payloads within one discovery job. The adapter does
not retain K references across calls. Borrowed paths are OS bytes,
text comes from Rust strings, and slice lengths and indices are u32.
Archive stream positions and worker budgets are u64. One job owns each mutable storage window.

| Rust item | K entry or record | Owner and remaining work |
| --- | --- | --- |
| RELEASE_CONFIG, REMAP_WRAPPER, LOADER | literal | K encodes these bytes. The Rust API retains the original constants. |
| target, declared_build_environment | target, declared | K chooses the name and checks membership. Rust interns the result. |
| HostInputs.check, session, development | host_begin, host_row, host_finish, host_error, AtHostInputs | K selects the three artifact handles and the first error. Rust decodes Cargo lines and keeps the PathBuf values. |
| archive_command | launch, directory_config, assignment, AtArchiveCommand | K selects the launcher, insertion point and both TOML values. Rust holds arguments, constructs Command and sets its environment. |
| run_recipe_command, run_recipe_output | output, completion, command | The host executes at the chosen cwd and provides process observations. K selects the error class, converts lossy UTF-8, trims success text and composes both diagnostics. |
| cargo, job_limit, jobs_for | cargo, limit, jobs, job_value, core_error | K parses the environment value and encodes a share. The host counts cores, reads the environment and sets the Command. |
| run | entries, schedule, queue_new, dispatch, settle, publish, AtRecipeQueue, AtCiReceipt | K selects entry directories, manages worker queues and request identities, cancels and selects the first worker error. Rust lends synchronized storage, runs callbacks and moves opaque results by ticket. See NOTES.md for the serial zero-job exception. |
| publish_with_compiler outcomes | audit, totals | K selects verification and checks worker and entry order. The producer lends hit and bypass observations. |
| archive_recipes, rust_archive_args, rust_archive_in | recipe, archive, part | K selects the arguments, emits length-prefixed bytes and identifies each borrowed continuation. Rust constructs the returned strings. |
| catalogue_flags, push_rustflags | flags, cfg, token, rustflags | K owns the seven token texts, their order and the configuration syntax. Rust interns the returned bytes. |
| Snapshot.watch, verify, first_changed, present, watched | snapshot_new, listing, lookup, watch, watch_next, stat, changed, AtSnapshot, AtWatchedInput | K orders paths, captures the first state including absence and selects the first change. Rust performs I/O and retains the backing arrays and verification loops. |
| Snapshot.listing and manifests | manifests, save_listing, verify_listing, AtSourceListing | K orders and deduplicates full manifest names, checks the argument range and compares manifests before raw bytes. Rust executes git and retains the original buffers. |
| Inputs.common_files, shared_watch, loader, exempt | common_files, common_hit, shared_watch, loader_list, exempt | K freezes present non-manifest paths, merges the watch set including absences, preserves loader order and requires lexical and canonical paths under one exemption. Rust supplies paths and canonicalization. |
| Inputs.source_roots and source_owners | source_map, nearest, AtSourceScope | K merges component keys and classifies paths, including owners outside the selected closures. Rust supplies the selected inputs and ancestor sequence. |
| locked_packages | project_lock, identities, digests, AtLockRecord, AtLockIdentity | K parses and projects the root and package TOML, renders canonical bytes, rejects duplicate identities and resolves package and node digest IDs. Rust still orders edges and frames fields. |
| Inputs.load_from and Snapshot.watch callbacks | resolve, resolved, watch_request, observed, AtMetadataCall, AtWatchCall | K issues a single resolver request and retains the first observation on each path. Rust invokes the supplied callbacks and lends result slots. |
| Settings and Inputs bytes | bytes_add, bytes_get, bytes_release, AtDiscoveryBytes | K owns span offsets, live generation, release and checked lookup. Rust lends separate growable buffers for wrapper, host and digests. |
| Settings.hash, bypass, settings | config, build_environment, feed, finish, settings, discover, options, AtSettings | K classifies common TOML overrides, hashes the stream, selects dispatcher options and keeps the first refusal. Rust chooses fields and interprets target-specific flags. |
| load_recipes arguments, packages, targets | batch, AtRecipeRange, AtRecipeMember, AtSpan | K indexes each argument, resolves the first flag pair and lends the sorted sets. The producer converts spans to arguments and paths. |
| Inputs.load_from read | read_begin, read_complete, AtRecipeRead | K orders watch and read, validates completion identity and decides when NotFound is allowed. Rust executes the providers and retains the bytes. |
| Inputs.bypass, snapshot, loader, wrapper, load, fixture | open, refuse, seal, bypassed, AtInputs, sources, scope, walk, AtCiGraphRow | K publishes the early or resolved job, chooses source roots and visits non-dev dependencies. Rust runs the resolver and retains the fixture storage. |
| root_manifest_input, metadata tests | shared/root_manifest.lsrk, at_catalogue_manifest | K validates and parses original bytes, projects the workspace and renders text or a diagnostic. Rust supplies scratch, retries on demand and owns the returned string. |
| Metadata, Package, Target, Resolve, Node, Dependency, Kind | normalize, metadata, AtCargoMetadata | K builds typed ranges, selects roots, resolves package identity slots and orders features and traversal edges. Rust retains the serde output, strings and filesystem observations. |
| key, frame, archive_key | key, feed, finish, archive_key | K composes SHA-256 keys and streams framed and raw data. Rust callers outside this group still have their sha2 frame API. |
| covers, verify_archive | covers, edges, archive_slot, target_slot | K selects package and target rows and applies coverage to a path bucket. Rust interns paths and retains the listing and backing tables. |
| recipe_bypass, environment_bypass | recipe_bypass, environment | K selects the refusal. The host supplies toolchain containment and displays static reasons. |
| compiler_loader | loader | K selects an ordered subset of path observations. Rust splits, joins and retains the paths. |
| target_libraries | directory, feed, finish | K orders library names, compares observations and hashes the stream. Rust lists directories and indexes directory loans by path. |

Every archive argument carries a source byte, a four-byte little-endian
length and that many bytes. Zero-length arguments and embedded NULs
are distinct. K validates 64 KiB windows using u64 stream positions.
The host decodes UTF-8 only after reassembling an entire argument.
The key path uses length
framing, including empty arguments. Writers report a negative required
length for a short destination. A failed queue setup discards the
private queue. A digest rejects malformed loans and overflowing lengths
before changing state. The caller releases all storage on return.
See oracle/adapter/README.md for the complete boundary.

## Reproduction

Source the lane environment and run ./check.sh. Elsewhere set LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN, EXACT3_PIN,
RUSTUP_TOOLCHAIN and RUST_TREE. The full run needs the pinned Rust
checkout, offline Cargo dependencies, kmutate on PATH, Python, Node,
and the Apple SDK fixtures on macOS. The script uses a private copy of
the workspace, reuses its compiled dependencies and reports failed tests in
evidence.json. The original assertions stay unchanged. The independent
bypass probe builds a separate instrumented test binary.

Run ./check.sh build without a Rust tree for the joined K static library
and ABI. Use ./check.sh replay for three native builds or ./check.sh
bench for nine paired timings and peak RSS on each of five workloads.
Use ./check.sh large for the physical 4 GiB package and name comparison.
It needs about 13 GB of resident memory. The default run checks the same
offset boundary with a reusable 64 KiB window.
The native library, mutation probes and native and Wasm replays all
import the shared types and operations. The build stages unchanged
provider files beside the entry module. No shared declaration is
maintained here. The lead join and this group use the same snapshot
007 TOML reader. stream.lsrk uses the joined digest compressor directly.



## What was measured

The native differential checks one million path queries against the
Unix PathBuf map and a million each of job limits and UTF-8 conversions.
It also runs the original runner and process helper modules directly.
The linked probe compares 2,048 generated batches with the Rust helpers.
The batch benchmark alternates the device and simulator vectors. Each
arm reads both ordered sets, the commands and the three selected fields.
It includes packing and reconstruction in the linked arm. The Rust
arm uses the original collectors and borrowed command strings.
No public operation in this group takes a float. Raw measurements in
oracle/pairs.json separate the sentinel-only parser from the linked
Result API and the single-directory runner. The Result and runner workloads include
Rust argument conversion, callback slots and error allocation as used.
Both runner arms borrow the same argument vectors. The Rust comparison
uses the original flag and final-component lookup. Timings exclude
filesystem I/O and Cargo execution.

The archive comparison exercises 100 SDK rows, the audit inputs and
eight extra UTF-8 window cases. A seeded generator runs 5.4 million
comparisons. It covers both archive builders, catalogue flags and
rustflags on selected tokens and independent lists.

The full check verifies the recorded mutation inputs before reuse.
A changed signature, driver, compiler or row digest triggers a sweep
of the affected module. The first stage runs only that module's
vectors in Wasm with the shared layout bulk-memory wrapper. The
second uses native and Pilot replay with the existing loan controls.
Earlier records retain their compiler pins under historical.
The bypass probe
checks the entire forwarding list. The same instrumented build
also calls each edited export and replaces the answer in turn. The return-value control also
builds one Rust substitution for each of the five archive APIs.
The stock and linked library suites must have identical counts and
failed test names. Compilation errors, incomplete summaries, new
failures and failures in group or dependent tests fail the check.
See AUDIT-RESPONSE.md and REPORT.md for the results.

After a successful build, run python3 -B oracle/storage_bench.py
with W set to the check's at_catalogue_inputs output directory.
It compares the K ID list and the linked path conversion with an
optimized Rust stable sort and deduplication. The raw timings and
process peaks are in oracle/storage-pairs.json.

For the lock projection comparison run python3 -B oracle/projection_bench.py
with the same W and RUST_TREE after a full check. The command builds
the locked TOML crate offline, compares all projected bytes and measures
nine rotated pairs. See oracle/projection-pairs.json.


After the full check, python3 -B oracle/queue_bench.py times the
linked queue and original Rust runner using the same 50 entries.
The nine alternating pairs include callback and result ownership.
See oracle/queue-pairs.json for wall time and peak process RSS.


## Workspace manifest

The group join includes the published reader from
../shared/root_manifest.lsrk. The adapter supplies the original bytes
and keeps all scratch buffers alive across each call. The stock
root_manifest_input is extracted only for the oracle. The comparator
replays the original workspace edit test, eight fixed cases and one
million seeded cases. It checks text and diagnostics before hashing.
The full check on macOS compares the names of tests that actually passed
with all original metadata test declarations, including ignored cases
run explicitly. The SDK set cannot be credited from a Linux run alone.

For the separate timing and RSS comparison run
python3 -B oracle/manifest_bench.py with W and RUST_TREE from the check.
It compares the root projection and a framed SHA-256 digest on the
pinned workspace manifest. Cargo reports the optimized TOML and SHA
library paths in its JSON artifact stream.

Run python3 -B oracle/manifest_fault.py with the same W and LASER.
The command joins a private copy of the shared reader and checks
that retaining default-members or inverting the invalid UTF-8 width
test fails the corresponding K replay. The standard replay includes
the unmodified tests in all four modes.

## Scaffolding

Counting physical source lines, oracle/adapter has 1,340 lines of Rust.
The other oracle Rust, Python, JavaScript and shell files including
check.sh have 3,244 lines. The K fixtures under oracle add
1,248 lines. These counts exclude data, generated bindings and
documentation. None counts toward ported Rust.
