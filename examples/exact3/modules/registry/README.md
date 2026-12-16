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
| write_declarations | mr_prepare builds expected declarations. mr_step owns preflight, order, temporary files, cleanup and completion |
| export-declarations main | mr_main decides usage, invocation, stderr and exit status |

The caller lends disjoint storage. K chooses offsets and publishes counts.
A failed capacity check discards unpublished bytes and permits a larger
loan. The filesystem adapter owns open handles during a request sequence.
It executes the requested operations and returns observed bytes or OS
errors. K owns the next action. All indices and lengths use u32 and text
is UTF-8. A trap discards unpublished work.

## Evidence

See coverage.csv for implemented scope. The pin has no Cargo reverse
dependency. The executable and integration tests are real consumers
within the package. The platform suites also contain many tests that
call other crates directly. Track these separately from registry calls.
