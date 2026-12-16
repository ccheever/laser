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
