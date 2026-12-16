# Apple catalogue inputs

This experimental group owns seven Rust paths. The SDK recipe list is
ported. The resolver, command interface and worker runner are partial.
Shipping Rust stays in place.

## Ownership and interfaces

All K entry names below have the prefix at_catalogue_. Handles in the
lead's types.lsrk index payloads within one discovery job. The adapter does
not retain K references across calls. Borrowed paths are OS bytes,
text comes from Rust strings, lengths and indices are u32, and worker
budgets are u64. One job owns each mutable storage window.

| Rust item | K entry or record | Owner and remaining work |
| --- | --- | --- |
| RELEASE_CONFIG, REMAP_WRAPPER, LOADER | literal | K encodes these bytes. The Rust API retains the original constants. |
| target, declared_build_environment | target, declared | K chooses the name and checks membership. Rust interns the result. |
| HostInputs.check, session, development | AtHostInputs | Shared descriptor only. The Rust consumer owns the three PathBuf values. |
| run_recipe_command, run_recipe_output | output, completion, command | The host executes at the chosen cwd and provides process observations. K selects the error class, converts lossy UTF-8, trims success text and composes both diagnostics. |
| cargo, job_limit, jobs_for | cargo, limit, jobs, job_value, core_error | K parses the environment value and encodes a share. The host counts cores, reads the environment and sets the Command. |
| run | schedule, next, share, complete, publish, AtCiReceipt | K groups and sorts by directory, maintains worker queues, cancels, recovers join order and selects the first worker error. Rust lends synchronized storage, runs callbacks and moves opaque results by ticket. |
| archive_recipes, rust_archive_args, rust_archive_in | recipe, archive | K selects and emits each row including package, target and directory. The build adopts completed rows. |
| catalogue_flags, push_rustflags | flags, cfg, rustflags | K orders cfg pairs and writes Cargo arguments. Rust interns cfg tokens. |
| Snapshot.watch, verify, first_changed, present, watched | snapshot_new, listing, lookup, watch, watch_next, changed, AtSnapshot, AtWatchedInput | K orders paths, gives each observation a stable slot, retains the first state including absence and selects the first change. Rust performs I/O, lends storage and still handles directory lists and verification loops. |
| Settings.hash, bypass, settings | config, build_environment, feed, finish, AtSettings | K classifies common TOML overrides and hashes the stream. Rust chooses fields and interprets target-specific flags. K keeps the first bypass across discovery. |
| load_recipes arguments, packages, targets | batch, AtRecipeRange, AtRecipeMember, AtSpan | K indexes each argument, resolves the first flag pair and lends the sorted sets. The producer converts spans to arguments and paths. |
| Inputs.load_from read | read_begin, read_complete, AtRecipeRead | K orders watch and read, validates completion identity and decides when NotFound is allowed. Rust executes the providers and retains the bytes. |
| Inputs.bypass, snapshot, loader, wrapper, load, fixture | open, refuse, seal, bypassed, AtInputs, sources, scope, walk, AtCiGraphRow | K publishes the early or resolved job and selects handles. It indexes Cargo nodes, visits non-dev dependencies and chooses source roots. Rust parses metadata and lock records, emits TOML, retains package tables, resolves tools and owns the fixture. |
| key, frame, archive_key | key, feed, finish, archive_key | K composes SHA-256 keys and streams framed and raw data. Rust callers outside this group still have their sha2 frame API. |
| covers, verify_archive | covers | Boolean helper only. Rust performs path and set queries and verifies the listing. |
| recipe_bypass, environment_bypass | recipe_bypass, environment | K selects the refusal. The host supplies toolchain containment and displays static reasons. |
| compiler_loader | loader | K selects an ordered subset of path observations. Rust splits, joins and retains the paths. |
| target_libraries | feed, finish | Rust lists, watches and selects the fields. The K stream hashes the supplied observations. |

Archive rows contain NUL-delimited process arguments. This interface
accepts OS arguments without embedded NUL. The key path uses length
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
bench for nine paired timings and peak RSS on each of four workloads.
The native library, mutation probes and native and Wasm replays all
import the shared types and operations. The build stages unchanged
provider files beside the entry module. No shared declaration is
maintained here. The lead join and this group use the same snapshot
007 TOML reader. stream.lsrk uses the joined digest compressor directly.

Scaffolding comprises 2,204 lines of oracle code and 615 lines of adapter
Rust. Counts exclude data, generated bindings, docs and check.sh.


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
They exclude filesystem I/O and Cargo execution.

oracle/mutation-pins.json ties the four-site sample per file to its
source, replay and original compiler. A changed replay or missing sample
causes a fresh sweep. oracle/forwards lists required adapter calls.
A changed set or a bypass that reproduces every observation fails the
check. The linked tests keep their original assertions. See REPORT.md
for failed gates and the scope of each comparison.
