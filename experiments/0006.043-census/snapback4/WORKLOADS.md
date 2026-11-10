# Snapback 4: measured census workloads

[observed] Product commit: `ecba83f39e2f8539ffa08d73949e8e953760f3e7` (local clone of
`~/projects/snapback`, no fetch). Product workspace: **`snapback4/` inside that
clone**, not the repository-root Snapback 1 workspace. No tracked product source
was changed; only three throwaway examples were added. See
[product-diff.txt](profiles/product-diff.txt).

[observed] Studio A: Apple M5 Ultra, 36 logical CPUs, 256 GiB RAM, macOS 27.0.1;
Rust 1.97.0 / LLVM 22.1.6, samply 0.13.1. Exact toolchain and host output is in
[machine.json](profiles/machine.json). All profiled computation was serial;
builds used eight Cargo jobs. The first build completed in 71 seconds. There
was no product build failure or benchmark failure in the reported recordings.

## Build and pin

[observed] Commands executed (paths are deliberate isolation boundaries):

```sh
git clone --local ~/projects/snapback ~/projects/laser-lanes/_src/snapback4
cd ~/projects/laser-lanes/_src/snapback4/snapback4
export CARGO_TARGET_DIR="$HOME/projects/laser-lanes/_src/snapback4-target"
export CARGO_BUILD_JOBS=8
export CARGO_PROFILE_RELEASE_DEBUG=2
export CARGO_PROFILE_RELEASE_STRIP=false
export LIBSQLITE3_FLAGS=-USQLITE_ENABLE_MEMORY_MANAGEMENT
cargo test --offline --release -p snapback4-core --test born_perf \
  -p snapback4-device --test diet_timing --test heavy_acquisition \
  --test expiring_counts --no-run
```

[observed] The build used release optimization, debug symbols, assertions off,
the lockfile and cached dependencies. It used the ordinary release profile,
with incremental compilation and no LTO/PGO, rather than the stripped production
profile. This is a census of these builds, not publication qualification.
`heavy_acquisition` was compiled during discovery but not executed: its counting
allocator and old-representation oracle would confound ordinary runtime shares.

[observed] The two phase-isolating drivers and the input-size inspector are
preserved in [profiles/drivers](profiles/drivers). They call existing APIs with
the existing fixtures; they contain no alternative algorithm. To build them:

```sh
mkdir -p crates/snapback4-device/examples
cp "$HOME/projects/laser-lanes/d2-snap/experiments/0006.043-census/snapback4/profiles/drivers/"*.rs \
  crates/snapback4-device/examples/
cargo build --offline --release -p snapback4-device \
  --example census_apply --example census_query
cargo build --offline --release -p snapback4-device --example census_sizes
"$CARGO_TARGET_DIR/release/examples/census_sizes"
```

[observed] The test build enables the selected packages' default features;
the examples use the device's default `native` feature. These are native
MemoryStore measurements, not browser/Wasm timings. Build logs are retained.

## Workloads and real-use scope

[observed] All input data is deterministic and generated in memory; no external
customer data or existing store is read. Input source file byte sizes and SHA-256
hashes are in [inputs.json](profiles/inputs.json). Their paths are relative to
the pinned product repository. The tests remain unmodified.

| ID | Executed command after the profiling prefix below | Repeats and input size | Why this workload |
| --- | --- | --- | --- |
| born-rows | `$CARGO_TARGET_DIR/release/deps/born_perf-049681393e312501 born_rows_in_one_commit_grow_linearly --exact --nocapture --test-threads=1` | 40 processes; each imports 5,000 then 20,000 `{id,n}` rows into fresh in-memory SQLite engines | Existing `core/tests/born_perf.rs` performance regression: authoritative import, validation, key/index maintenance, born-row tracking and durable partition log in one commit. |
| born-grants | `$CARGO_TARGET_DIR/release/deps/born_perf-049681393e312501 born_grants_in_one_commit_grow_linearly --exact --nocapture --test-threads=1` | 40 processes; each imports 1,250 then 5,000 memberships across distinct groups for `dev:alice` | Same existing benchmark's grant path: membership transitions and dependent content scopes, distinct from public-row imports. |
| diet | `$CARGO_TARGET_DIR/release/deps/diet_timing-edf2a5ce15552074 diet_hot_paths --exact --ignored --nocapture --test-threads=1` | 3 processes × 7 rounds; 4,000-row apply plus 100,000-row cold restore in each round | Existing `device/tests/diet_timing.rs` benchmark: persisted web-device change log, row decoding and rebuilding two message indexes. Full process profile includes fixture setup and disposal. |
| expiry-memory | `$CARGO_TARGET_DIR/release/deps/expiring_counts-a9af4c64ceb7d7ee scale_memory --exact --nocapture --test-threads=1` | 8 processes; each runs 100- and 10,000-receipt cases, up to 300 expiries; 500-row snapshot pages | Existing `device/tests/expiring_counts.rs` scale benchmark: server aggregate maintenance, snapshot generation, device apply, local recount, expiry sweep and restored-device verification. The 10,000-row local recount deliberately caps at 8,193 examined rows; this is an asserted outcome, not a successful complete answer. |
| apply | `$CARGO_TARGET_DIR/release/examples/census_apply` | One 15 s window; 974 fresh-device iterations × 4,000 messages; exact request **613,885 bytes** | Isolates the existing diet benchmark's cold wire apply; includes fresh device opening, backend clone, publication and disposal. Excludes request construction. |
| query | `$CARGO_TARGET_DIR/release/examples/census_query` | One 15 s window; 2,037 reads of a held 7,200-receipt group; 300 expire at time 1,000; setup snapshot **1,196,519 bytes** | Uses the existing expiring-counts Quarry fixture at a size below the unchanged 8,192-row meter. Alternates `now=500/1000`; asserts complete exact counts 7,200/6,900. Excludes server seeding and device acquisition. |

[observed] Diet's 100,000 rows occupy **14,477,780 bytes** of tagged row JSON;
the exact kept-change JSON is **22,707,972 bytes**, including five metadata
changes. See [input-sizes.json](profiles/input-sizes.json). Message bodies are
`message N`, IDs `msgNNNNNN`, and the row supplies five fields; the compiled
message schema has seven columns and two indexes. Born inputs and expiry inputs
are specified completely by the test/driver generators linked above.

[inferred] These product-owned scale fixtures represent sync/import/restore and
aggregate workloads at substantial product sizes. They are synthetic and narrow;
they do not establish a deployment traffic distribution. Born-grants measures
one prolific recipient with many groups, not many recipients in one group.

## Exact recording procedure

[observed] Every reported recording used the following prefix, default 1,000 Hz,
and a different `ID`/command from the table. `N` was 40, 40, 3, 8, 1, 1,
respectively. Each before/after uptime brackets the whole repeated invocation.
Binary hashes in filenames are build-specific; recompile and use Cargo's printed
executable paths when regenerating.

```sh
RAW="$HOME/projects/laser-lanes/_src/snapback4/census-raw"
mkdir -p "$RAW"
uptime > "$RAW/$ID.load.txt"
samply record --save-only --unstable-presymbolicate --iteration-count "$N" \
  -o "$RAW/$ID.json.gz" COMMAND ARGUMENTS > "$RAW/$ID.run.log" 2>&1
uptime >> "$RAW/$ID.load.txt"
```

[observed] The phase drivers emit `CENSUS_WINDOW` Unix-millisecond boundaries.
Summaries retain only samples inside them. Existing tests use their entire
process lifetimes, including startup, setup and cleanup. A preliminary six-repeat
born-row profiler smoke recording was replaced by the final 40-repeat recording;
its initial load log was overwritten and it contributes no reported samples.

[observed] Native samply writes import-stub PCs and saves per-symbol inline
sidecars that merge distinct address locations. Analysis instead resolves **each
address** with a local samply DWARF server loaded without that sidecar, and names
Mach-O import stubs using `otool -Iv`. These steps and offline summary regeneration
are described in [profiles/README.md](profiles/README.md).

## Load and limits

[observed] Exact before/after `uptime` output is retained per ID under
[profiles/raw](profiles/raw). Reported load averages (1, 5, 15 minutes):

| ID | Before | After |
| --- | --- | --- |
| born-rows | 19.43, 14.08, 7.89 | 18.21, 13.99, 7.93 |
| born-grants | 7.27, 11.79, 7.68 | 7.01, 11.66, 7.66 |
| diet | 8.16, 11.39, 7.69 | 7.45, 11.13, 7.64 |
| expiry-memory | 4.31, 9.63, 7.30 | 4.03, 9.39, 7.24 |
| apply | 3.54, 7.04, 6.61 | 3.28, 6.81, 6.54 |
| query | 3.28, 6.81, 6.54 | 3.12, 6.61, 6.47 |

[observed] No Postgres campaign, calibration store, network server, browser,
Expo/IndexedDB witness, native Wasm job, or million-row adoption was run. The
provided checkout requires an explicitly supplied private evaluation cluster for
Postgres; no such connection was used. The larger adoption fixture seeds about
1.4 million rows and was left outside this bounded census. No prepared store in
another checkout was opened. Compression/chunking and hashing did not emerge as
selected hot paths in these runs. No derivation, speedup attempt, or proof was made.
