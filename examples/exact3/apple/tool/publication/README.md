# Apple bundle publication and resident snapshots

Experimental interface for the publication group of [PLAN](../PLAN.md).
The table names the target interfaces. See coverage.csv for implemented subsets.
A job holds path and record slots until the last consumer returns. File handles
are opaque and have a single closer. A failed replacement leaves the old
publication live. Path bytes remain native. String inputs are UTF-8.

| Rust item in build/publication.rs | K counterpart | Ownership |
|---|---|---|
| add_launch_sources | at_publication_sources | Build appends source loans after each successful write |
| build_app_with_launch_audit | at_publication_audit | Products borrows source and audit until link completion |
| Publication, new, Deref::Target, deref, Serialize | AtPublication, at_publication_commit, at_publication_product | One publication consumes the output lock and publishes only its product to readers |
| Output, path, claim | AtOutput, at_publication_claim | Claim creates and opens the directory, holds its lock or drops the open file |
| Publication::build, manifest | at_publication_build, at_publication_manifest | Immutable publication loans |
| Publication::replace, replace_in | at_publication_replace_in | Separate prebuilt job borrows optional compiler and previous data app, claims a new output on demand |
| supports_multiple_scenes | at_publication_scenes | Borrow plan strings, window and binding rows |
| app_url_scheme | at_publication_scheme | Caller provides exclusive output window |
| plist, plist_for_world, plist_with_network, plist_options | at_publication_plist | Build owns options, fonts, schemes and rendered bytes until the write |
| worlds, launch_link | at_publication_worlds, at_publication_launch_link | Private ordered world entries and first error, borrowed manifest |
| outcome | at_outcome | Result owns ordered artifact handles after successful inspection |
| record_product, directory_bytes | at_publication_record, at_publication_walk | Build owns metadata, ledger and recursive traversal before publishing product.json |
| MarkerExpectations and all fields | AtMarkerExpectations | Borrow flavor, platform, sites symbol and eight flags |
| verify_executable_markers, check_executable_markers | at_publication_markers, at_publication_mismatch | First difference in declaration order owns finding |
| prepare_bundle, finalize_bundle | at_publication_prepare, at_publication_finalize | Build issues cleanup, strip, plist, sign and record requests |

| Rust item in build/resident.rs | K counterpart | Ownership |
|---|---|---|
| Publication re-export, Resident | AtPublication, AtResident | Session retains publication slot |
| Resident::app_sources | at_selection_wire_sources | Selection returns ordered names on a plan loan |
| Resident::check | at_resident_check | Validate session, require contract, own Swift rejection walk |
| Resident::preflight | at_resident_preflight | Own ordered inspection and worker choice, discard on failure |
| Resident::launch, launch_with | at_resident_launch | Claim output before changing source, lend stage observer through stamp |
| copy, copy_dir | at_resident_copy_dir | Copy job borrows two path slots, owns resolution and traversal stack |
| admit | at_resident_admit | Inspection owns failures until returning one original or multiple located diagnostics |

Run ./check.sh in the lane environment. Set RUST_TREE to a pinned checkout
elsewhere. The build argument needs only K. The bench argument measures
scheme derivation on mixed identifiers with alternating optimized paired
samples. Record nanoseconds per call, paired median change, uncertainty,
noise control and memory. Require a win with the entire interval below
zero and integrated evidence before considering any replacement.

A second paired workload includes the native host loop. Scan a warm bundle
with eight subdirectories under assets, twelve files per subdirectory,
6,672 bytes total. Both implementations see the same paths, inodes and
metadata. Each sample averages 100 scans after checking both answers. Use
the same paired statistic, RSS measure, offsets and Rust control as for
schemes. Measure setup outside the timed section. This covers metadata reads
and the request boundary. It does not measure an iOS install or cold I/O.

## What crosses the boundary

K handles manifest traversal, scheme normalization, scheme ordering and
deduplication, plist preference fields, world sorting and refusals, marker
comparisons, product byte attribution and product.json encoding. It decides
which SDK or filesystem operation comes next. A traversal owns a 12-word
job until the last reply. The adapter retains a stack of open streams,
native paths and the first OS error. See [the handoff](NOTES.md).
The directory oracle checks tree contents as well as return values.

The resident job validates IDs, chooses when to acquire and release the
lock, orders provider calls and collects tagged refusals. Rust still owns
the typed Publication, its returned references, the lock file itself,
source maps, error formatting, the serde conversion of typed manifest
inputs and the Outcome value. Rust calls the compiler, haptics, canvas,
prebuilt, Swift, signing and bundle-ledger providers. The selection group
supplies app_sources in the joined run. The separate symbols and images
probes use K for map decoding and image queue state. The live app build
and OS lifecycle still require Rust. None of these paths is adopted.

## Reproduction

Use the pinned environment described in [PORTING](../../../PORTING.md).
Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN,
EXACT3_PIN, RUSTUP_TOOLCHAIN and RUST_TREE. Use a dedicated target directory.
All Cargo calls from the driver include --offline --locked. The full run
requires the Apple toolchain on macOS.

* `./check.sh build` builds the release library and ABI without Rust sources.
* `./check.sh local` checks the Rust scheme and walk probes, the complete
  committed vector set under all three laser test arms and the Wasm replay.
  It writes a scratch local.json. It does not refresh the Cargo fixtures.
* `./check.sh harvest` also builds a private Rust example and refreshes the
  recorded answers. The example compiles the original private functions
  with enclosing visibility lifted. It is removed before integration.
* `./check.sh sweep scheme resident publication jobs` and
  `./check.sh extra manifest record stamp_projection` refresh the two
  sets of deterministic mutation samples. Refresh only affected units.
  The first command runs fixed-vector native, sanitizer and Pilot tests.
  The second builds and runs the fixed-vector Wasm tests. Both require an
  unchanged pass before seeding. Each unit samples at most 40 faults.
* `./check.sh` verifies the committed sweep input hashes, re-harvests
  the reference for comparison, runs the local checks, stock and linked
  suites, focused peer probes and offline SDK cases, and writes
  evidence.json. It compares failing test names with stock. Equal
  failures remain failures in the evidence. A difference, missing case,
  stale proof or unclassified mutation fails the comparison.
* `./check.sh bench` prints all raw pairs and writes benchmark.json and
  walk-benchmark.json. The first scheme run is in initial-scheme.json.

The linked test tree is a disposable clone in the target directory.
Test modules, including the embedded resident test, are preserved.
The unmodified library run excludes the unrelated PID 1 signal test.
The carrier run excludes the socket test. The command runs no simulator
session. Ignored cases count only where explicitly run.

## Scaffolding size

Physical lines excluding generated ABI bindings and files assembled in
scratch. The four files in oracle/adapter contain 925 Rust lines. The
top-level oracle drivers, generators and benchmarks contain 1,305 lines
of Rust, Python and JavaScript, plus 1,170 K fixture and test lines.
The unchanged images adapter adds 2,110 driver lines in its own directory.
The joined tool includes provider bindings generated by the compiler
and the original selection source bridge. None counts as ported source.

The images test bridge targets the host. The SDK runs restore the original
images crate and regenerate its includes before invoking nested iOS Cargo
builds. The tool remains linked to the joined K archive, including
publication, plan source selection and the symbol-map reader.
