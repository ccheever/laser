# Apple world build

The six assigned Rust paths total 2,780 lines. The three production
modules are bypassed in the Cargo overlay. The test modules stay Rust.
The default check records every integration status and fails on a new
failure name, an incomplete run or a changed simulator refusal.
See [coverage.csv](coverage.csv) for row claims and [research.md](research.md)
for their limits.

## Interface

The K column omits the `at_world_` prefix except on full names beginning
with `at_`. PLAN.md defines the shared job layouts.

| Rust item | K | State and lifetime |
| --- | --- | --- |
| header, session_bridge_header, contact_header | header | immutable UTF-8 bytes in K |
| swift_source, audio_swift_source, attach | attach | build owns the bridge and source list, appended in order |
| contact_surfaces | contacts | manifest loan and ordered world map, temporary set until validation |
| emit_view_hooks, emit_swift_hooks | hooks | exclusive output window, caller adopts the complete Swift prefix |
| ENTRY | source, refusal | immutable apple_world spelling inside both writers |
| link_if_selected | link | job owns selected target and arguments through archive completion |
| table_crate, table_crate_with_dirs, table_source, table_source_with_shaders | stage, paths, lookup, resolve, table, source, assembled, capture, borrow | table job owns dependency paths, patches, lock choice and source |
| darwin_platform, ld_r_args | platform, ld | build owns tuple and argument bytes |
| build_archive, build_archive_with_options | archive, cargo, artifact, bake, inspect, versions, declared, refusal | build owns staging directory, bake results, tool requests and isolated product |
| build_target_world_archive, build_target_world_archive_with_options | at_build_target_world_archive | job reads app.json, retains ordered string entries, delegates to archive if nonempty |
| WorldRendererPolicy::{Baked,None}, resolve_renderer_policy | metadata, renderer | AtWorldRendererPolicy tag 0 for Baked and 1 for None after manifest validation |
| world_requires_assets | metadata, renderer | same TOML loan, independently validated flag |
| bake_target_name | bake_target, target | borrowed triple and constant selection |
| shader_bundle_filename, asset_bundle_filename | filename | caller adopts formatted index, independent of surface |
| verify_asset_bundle_magic, require_verifier_success | bundle, magic, verifier | build holds unpublished bundles until accepted |
| merged_encoded_rustflags | flags | borrow environment and extra arguments, output owned by command |
| expected_world_exports, verify_isolated_exports | exports, verify | local sorted sets, publish only complete set or ordered refusal |
| audit_archive_symbols | symbols | local count, ordered first eight violations |
| derive_world_dev_markers | walk, markers | job owns directory walk, unique sorted topics |
| find_embedded_ranges, audit_object_bytes | ranges, at_world_audit | immutable object and verified blobs, local offset pairs, first unexcluded hit |

## Ownership across calls

K uses 17 u64 cells for AtJob followed by AtRequest, and eight for
AtCompletion. Start with zeroed storage and a nonzero generation in cell
0. Return the four request identity fields unchanged. Keep the original
inputs, pending bytes, paths and per-world status storage alive until the
job ends. A mismatched completion cannot advance the cursor. A short
destination leaves the current completion available for retry. A trap
discards unpublished work. The caller releases all loans when the job
publishes or fails.

K chooses the ordered dependencies, patch locations, lockfile source,
bake phases, compiler options, fallback tools, export set, rejection
messages and archive publication point. The verification byte per world
is 0 for a skipped renderer, 1 for verified shaders and 3 with verified
assets. The K source writer uses that table to generate include paths.
The scanner excludes only matched ranges of verified bytes. A failed
tool or audit leaves the product unpublished.

The host performs file and process operations. The test adapter converts
OS paths, preserves inherited Cargo output, lends file buffers, encodes
the caller's already parsed JSON value, and materializes Rust collections
for the original interfaces. The stage and archive jobs share K-managed frames for world rows,
ordered paths, dependency pairs, verified bundles and file captures.
K supplies indexed reads and renders both the initial source and the
verified source from the same rows. The target's Rust result map is
created after publication. Export verification consumes the K frames
directly. Only tests requesting a Rust export set materialize one. The host grows
the backing window to the size K requests. Only the K capture operation
writes a record or commits the used length. The test-only Rust wrapper
turns K's ordered directory frames back into the map its caller expects.
No K body calls Rust. Native
and Wasm builds need only the K files in order. No generated ABI files
are checked in.

For byte writers, a nonnegative result gives the output length in its low
32 bits. Bit 32 marks an error string. A negative result requests an
initialized window of that size in bytes, except that -4294967296 means
invalid input or workspace. Framed values carry a u32 little-endian
length followed by their bytes. The adapter starts with at most 4,096 event words and
one text byte per input byte. A short event loan grows on retry up to
the lesser of 16 words per input byte plus two rows and the ABI's
u32 word limit. No effect or job transition occurs on short scratch. The metadata and workspace jobs retain cursors across host
effects. Stage, archive and lookup completion tags are documented beside
their K entry points.

## Reproduction

In a standalone checkout supply
LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN,
EXACT3_PIN, RUSTUP_TOOLCHAIN and RUST_TREE. Use the pinned Rust checkout
and offline Cargo cache. The full run needs macOS, Xcode, the simulator SDK,
Node, Python 3, and the game toolchain. Run commands from this directory.
Build products stay under CARGO_TARGET_DIR. WORLD_WORK selects a private
subdirectory, defaulting to world. The full check reserves a separate
linked-world Cargo target. The launcher looks for the game's exact Bun version in the
versioned home directory and the Apple Silicon package cache before
falling back to PATH. It installs nothing. Use a short temporary path
for the macOS Unix socket test. The stock controls use a different target
because Exact3 embeds the path to its tree in the carrier crate.

| Command | Result |
| --- | --- |
| `./check.sh` | Build the native library, harvest Rust again, compare committed vectors, check generated cases, run all four replay arms and seeded faults, overlay the crate, run focused and full integration, and write evidence.json. Compare failed tests with same-pin stock controls. |
| `./check.sh build` | Build the native archive and generated ABI without reading any Rust source. |
| `./check.sh replay` | Replay the committed vectors under laser test, including the private job cases. |
| `./check.sh large` | Compare 268,435,454-byte app, Cargo and archive documents with Rust. Exercise event growth and output retries on the actual adapter. |
| `./check.sh differential` | Run the full differential portion and save its result in scratch. |
| `./check.sh sweep` | Run kmutate for audit and manifest at seed 17 with 40 faults each, two jobs and a focused replay first. Supply file stems to select other modified files. |
| `./check.sh pipeline` | Compare the original and linked driver using identical recording tools in scratch. Omit each of 40 K calls in turn and require rejection. Included in the full differential check. |
| `./check.sh controls` | Run the seven failing Apple tests in a stock scratch copy and check the Bun pin. On a Bun refusal also run the unchanged stock simulator test. This returns the failing control status. |
| `./check.sh simulator` | After the linked run, run the stock ignored fixture and compare both simulator builds. Pass stock root, linked root, stock log and linked log to compare two existing runs. |
| `./check.sh bench` | Record nine alternating optimized pairs and separate peak RSS readings for asset admission. |

For a split run, use the same work directory for the differential run,
`TMPDIR="$CARGO_TARGET_DIR/world" python3 -B oracle/integration.py full`
and `./check.sh collect`. Export RUST_TREE first and adjust the directory
if WORLD_WORK is set. Collection checks source, harness, adapter, compiler
and reference identities. Raw test statuses stay in the record. The
gate requires each failing name to be in the stock results and refuses
missing tests or abnormal exits. A blocked simulator must also match the
stock Bun diagnostic and the exact build assertion. No stock failure
counts as a pass toward rung 3.

The original 363-vector corpus stays in oracle/vectors.jsonl. New
module-specific cases live in oracle/audit.jsonl and oracle/manifest.jsonl.
The harness sorts their union, including duplicates, and checks it against
a fresh Rust harvest. The standalone recorder harness selects the Apple
branch of both Rust drivers on Linux for fake xcrun. Real simulator,
AppKit and full Apple SDK suites are named skips there. The K source is
identical across hosts.

The unchanged samples retain their original pins. The refreshed samples
also hash the replay scripts, order, every joined file and all test inputs.
See [the audit response](AUDIT-RESPONSE.md) for the two subsequent guard
tests and the equivalent offset comparison.

The group has 1,823 K implementation lines excluding vendors. Scaffolding
has 1,098 Rust adapter lines, 1,379 Rust observation, fixture, generator and
benchmark lines, 280 private K test lines and 957 Python, JavaScript and
shell lines under oracle. These counts exclude generated code and vectors.
