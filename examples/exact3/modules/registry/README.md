# exact-module-registry in Laser K

Experimental port of the locked Beta registry at Exact3 fa6a2bcc. The
implementation and fixtures agree on thirteen packages. Some source
comments still say 62.

## Interface and ownership

| Rust item | K counterpart and owner |
| --- | --- |
| ROSTER_PACKAGE_COUNT | MR_COUNT, fixed by K |
| RosterTier (Tier1A, Tier1B, GpuCore, Tier2) | mr_tier, K ordinal and kebab-case spelling |
| RolloutWave (Wave1B, Wave2, Wave3) | mr_wave, K ordinal and kebab-case spelling |
| RosterPackage {tier, wave, schema} | mr_roster, ordered K rows with immutable package declarations |
| all_roster_packages | mr_roster includes tier and wave for each schema |
| all_first_party_schemas | mr_schemas publishes the ordered schema loan |
| build_full_host_support_table | mr_support sends the loan to the schema port for validation, sorting and projection |
| ToolchainPackageEntry {package_id, version, tier, wave, toolchain_uri} | mr_entry builds each URI and writes the entry |
| ToolchainPackageManifest {toolchain_version, toolchain_digest, packages} | mr_manifest owns the ordered map and header |
| build_toolchain_manifest | mr_manifest checks version and digest, returns an error or publishes the manifest |
| PublicReleaseRecord {app_id, release_compat_id, toolchain_digest, artifact_digests, diagnostics} | mr_sanitize preserves the first four fields and rewrites ordered diagnostics |
| sanitize_public_release_record | mr_sanitize owns the three successive literal replacements and scratch lifetime |
| write_declarations | mr_plan calls mr_prepare to build expected declarations. mr_step owns preflight, order, temporary files, cleanup and completion |
| export-declarations main | mr_main decides usage, invocation, stderr and exit status. mr_messages joins errors |

The caller lends disjoint storage. K chooses offsets and publishes counts.
A failed capacity check discards unpublished bytes and permits a larger
loan. The filesystem adapter owns open handles during a request sequence.
It executes the requested operations and returns observed bytes or OS
errors. K owns the next action. All indices and lengths use u32 and text
is UTF-8. A trap discards unpublished work.

## Boundary

The typed loan uses the schema port's length-prefixed rows. Each length
is a little-endian u32 covering the tag and payload. A collection
concatenates its children. The caller retains the backing allocation.
K allocates rows inside it and seals the lengths before publishing.
A nonnegative result on a row writer counts published bytes. A result
of -1 requests more room, -2 refuses the input and -3 minus the
diagnostic length returns the public error text. CLI and host requests
have their own status conventions in main.lsrk and filesystem.lsrk.

The host lends the six-word session state unchanged between calls.
Only mr_step advances the pending operation, tuple position, count,
error position, write failure flag or temporary name length. On -1
the host retries the same completion without repeating the I/O.
It keeps the directory iterator, current entry and temporary file live
for the operations that need them. K chooses when to close, rename,
remove or continue. Successful writes are individually atomic. Earlier
renames survive a later file error, as in the reference.

mr_decode and mr_encode convert compact JSON and typed rows in K.
Kinds 0 through 4 select RosterTier, RolloutWave, ToolchainPackageEntry,
ToolchainPackageManifest and PublicReleaseRecord in that order. The
codec includes map keys even when an entry's package_id differs. The
manifest builder can omit the redundant key in its own output because
it assigns both from the same schema. Invalid JSON returns -2.

The Rust bridge translates the loan into caller-owned Rust values.
It retains the public type definitions and their generic Serde derives
for Rust callers. This keeps lib.rs partial. No registry function in
the bridge uses Serde to reconstruct a schema or compute an answer.
The Rust reference, generated bindings, Vec capacity, file handles
and process I/O remain outside K. Each loan must fit a u32 slice.

## Reproduction

Use the pinned compiler environment with LASER, LASER_LEAN_CHECK,
K_PIN, LASER_CACHE_DIR, EXACT3_PIN, RUSTUP_TOOLCHAIN and CARGO_TARGET_DIR
set. Put kmutate on PATH. Use a dedicated build directory with space for
a disposable workspace under its parent. Set RUST_TREE to the pinned
Rust checkout for integration and timing. Cargo runs offline and locked.
The normal lane invocation after loading the environment is

```sh
export RUST_TREE="$LANE_ROOT/rust"
./check.sh
./check.sh bench
```

The default run regenerates oracle/mutations.json and evidence.json.
It builds the joined K, compares the committed vectors with both
implementations, runs the Rust tests on a copy, then checks a web
consumer of the exported files and tries substituting Rust answers.
The bench command writes seven raw paired samples to oracle/baseline.json.
Use `./check.sh k` for both library builds with Lean, or
`./check.sh replay` to add native, Pilot and Wasm replays. Neither subset
reads Rust or overwrites the full evidence. Keep the published sibling
ports in place for byte comparisons. The build reads K source and
committed data only.

## Accounting

The seven implementation files contain 653 K lines. The unchanged
vendor copies contain 6,360 K lines from base snapshot 007, schema and
the thirteen package ports. The following scaffolding is excluded.

| Scaffolding | Lines |
| --- | ---: |
| Rust adapter including OS operations and CLI | 346 |
| Shared Rust schema loan adapter | 314 |
| Rust oracle, CLI, generator and timing harness including .inc files | 551 |
| K tests outside generated replay | 51 |
| Python drivers | 798 |
| Wasm driver | 11 |
| Shell entry point | 13 |

Bindings, temporary Rust examples, copied public type declarations
and the joined K tests are build output. coverage.csv counts the 22
Rust files in the assignment. Six have registry behavior or inputs.
The other sixteen contain dependency tests and platform helpers.
