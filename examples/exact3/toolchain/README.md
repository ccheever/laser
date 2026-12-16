# exact-toolchain in Laser K

Experimental port at Exact3 fa6a2bcc. [Payload](payload/coverage.csv),
[storage](storage/coverage.csv), [transport](transport/coverage.csv),
[signing](signing/coverage.csv), [archive](archive/coverage.csv),
[origin](origin/coverage.csv), [client](client/coverage.csv),
[catalog](catalog/coverage.csv), [rotation](rotation/coverage.csv) and
[publish](publish/coverage.csv) keep separate ledgers.
[Inventory](oracle/inventory.csv) fixes the 46 inputs. The harness checks
each group's ledger and rejects missing, misplaced or duplicate rows.
The nested [api](api/README.md) and [web-bake](web-bake/README.md)
ports have separate inventories.

## Current boundary

All ten groups have directories. Payload stays with the lead, rotation
is done and eight groups are open for handoff in [GROUPS.tsv](GROUPS.tsv).
Each open group starts with the existing implementation and tests. At rung 2 the 88-line
[origin stage](publish/coverage.csv) is complete, 27 production
files are partial and 14 test files have been replayed. Four test and
support files need a Windows host. No file is at rung 3. The Unix suite
passes through the joined overlay. Its per-test logs still leave some
K bindings uncalled, and the dependent CLI suite fails a diagnostic
fixture with either implementation. See the [joined report](combined.json)
and [current stock comparisons](evidence.json). The ordinary toolchain
suite reached 139 of 165 required bindings. Running all 96 cases
separately reached 140. The [deadline case](oracle/http-deadline.json)
also called xtc_http_error in isolation. The root audit keeps all 26
missing calls. The CLI failure set matches stock.

The [transport report](oracle/rechecks/transport/evidence.json)
preserves a linker failure in the initial run. Cargo reused the
storage-only build script. After isolating Cargo targets, the
[transport retry](oracle/rechecks/transport/integration-retry.json)
matched stock on both suites. It still returned 1 for the missing calls.
An additional run missed the first part's cache publication in the
[shared deadline test](oracle/deadline-failure.txt). Five isolated
pairs passed on the same binaries. See [the lead notes](LEAD-NOTES.md).

[SEAMS.tsv](SEAMS.tsv) ranks the Rust types and callbacks by the total
size of their waiting files. These counts overlap. An adopted interface
has a production caller. A published interface has passed its own tests
and still awaits adoption. Neither state makes an entire file complete.
[EXPORTS.md](EXPORTS.md) gives the stable K functions and loan rules.
[LEAD-NOTES.md](LEAD-NOTES.md) lists imports and call sites by group.
[NEEDS.md](NEEDS.md) identifies types that other crates own.

The table below fixes the design and includes planned functions.
The individual coverage rows give the implemented subset. K owns
validation, progress and cleanup in the jobs that have landed. Rust
provides physical buffers and native handles. It still owns parts of
the outer update, enrollment, publication and recovery transactions,
page and manifest decoding, source traversal, tar reading, gzip
compression, signing and network execution. The Rust reference stays
unchanged. See [PLAN.md](PLAN.md) for request words, release rules
and the build order.

## Public surface

Each unqualified function in the K column takes the prefix at the start
of its row, retaining the Rust spelling unless a mapping is given.
Constants use XTC_ and the original name. Struct fields have the Rust
names unless listed here. K owns validation, refusal and publication.
The caller retains the immutable input and releases complete outputs.
The host holds actual OS resources until K transfers or releases them.

| Rust module and public items | K counterpart | State owner |
|---|---|---|
| exact_toolchain_api::* including android_sdk, cohort, release_matrix and their reexports | tc_run and the [API item table](api/README.md#interface-and-ownership) | API document job owns checked schema rows, tagged results and serialized bytes |
| Target, ALL, tag, parse, TARGET, ArtifactTarget, tag, parse, Component, from_part_name, validate_pack_target, accepts_host_target | tc_tag, tc_tag_id, tc_Component_id, tc_pack, tc_accepts | API tag table and checked target selection |
| File, Manifest, Part, Use, Pack, Fetch, Packed, Installed, ReleaseHead, ReleaseReceipt, Result, Refusal, new, with_remedy, Display, Error | tc_ schemas and tc_refuse | API job owns typed rows and errors, archive job owns retained files |
| android_sdk::{TARGET_SDK, root, resolve_platform_jar} | tc_TARGET_SDK, tc_root, tc_jar | SDK job ranks host observations |
| cohort::{CohortReceipt, CohortBuildPlan, CohortRefusal, CatalogReleaseStatus, as_str, CatalogPartPin, CatalogReleasePin, CodemodEdit, ManualStep, UpdatePlan, resolve_cohort_release, plan_per_cohort_ota, plan_exact_update} | API schemas, tc_resolve, tc_ota, tc_update | API job owns pins, edits, ordering and selection |
| release_matrix::{DistributionProfile, ALL, parse, as_str, permits_native_code_ota, ReleasePlatform, HostEnvironment, HostBuildMode, plan_host_target, plan_ios_build_mode, generate_privacy_manifest, StabilityRow, StabilityStatus, STABILITY_INVENTORY, OsSupportPolicy, BETA_OS_SUPPORT_POLICY} | tc_DistributionProfile, tc_profile, tc_host, tc_privacy, tc_inventory, tc_policy | API job owns platform policy and output |
| digest | xtc_digest via base_sha256 | K hash state, caller receives lowercase hex |
| pack, pack_component, pack_component_verified, component_entry, manifest | xtc_ | Archive job owns canonical names, ordered files, tar and gzip bytes, validated manifest and stage |
| install, install_pinned, pin, verify, verify_part | xtc_ | Archive job requests cache lock and publishes admitted directory |
| AIRGAPPED_ORIGIN, parts_for, install_core_parts, install_parts, part_directories | XTC_AIRGAPPED_ORIGIN, xtc_parts_ operations | Part job owns selection, deadline and PATH order |
| payload::{verify_android_so, verify_ios_binary, verify_ios_unsigned_binary, verify_host_executable} | xtc_payload with the kinds in PLAN | K owns format checks and first failure, caller lends bytes and path |
| payload::verify_directory | xtc_payload_step | Walk owns stack, sorted names, mobile count and per-file checks |
| local::{Parent, CWD, directory, read_confined_optional, read_confined, located, require_origin, apart, separate} | XtcHandle, working directory sentinel, xtc_local_ | Storage job owns retained parents, link policy, bounds, exclusion and identity checks |
| local::Places::{path, confirm, holds} | XtcPlace table, xtc_local_ | Places job holds snapshots through confirmation, then releases descriptors |
| http::{validate_origin_url, get_bounded_optional, get_bounded} | xtc_http_ | Transport job owns URL rules, size, timeout and response classification |
| release::{HEAD_FILE, HEAD_LIMIT, RECORD_LIMIT, QUALIFICATION_LIMIT, ReleaseHead, ReleaseReceipt} | XTC_ constants and tc_ schemas | Immutable constants and checked API rows |
| release::{read, read_initial_root, read_at, observe, commit_path, read_record, blob_path, read_blob, staged_file, sync_after_replace} | xtc_release_ | Release job owns bounded reads, observation order, temporary inode and durability |
| release::{signature_hex, trusted_key, signed_message, unix_time, verify_head, is_valid_semver_label} | xtc_release_ | Release job checks key, clock, labels and canonical signed input |
| release::CommitRecord {commit}, parse, core_hash, core_bytes, target, tree, version, parts_map, verify_archives, VerifiedArchive {hash, bytes} | XtcCommit, xtc_release_ accessors and verifier, XtcArchive.data | Release job owns record, parts and verified file rows until transfer |
| Status::{Current, Available, Updated}, Update, Update::text, hold | XtcUpdate.status, XtcUpdate, xtc_update_text, xtc_hold | Client job owns previous pin, new pin, sequence, age and warning |
| update, update_in_cache, update_in_cache_with_airgap, update_core_in_cache, update_core_in_cache_with_airgap | xtc_ | Client job owns locked transaction, staged files, receipt, exchange and rollback |
| trust_bridge::{TRUST_STATE_REL, load_state, enroll_trust, bootstrap_trust, save_state, verify_and_persist_update, verify_head_against_targets} | XTC_TRUST_STATE_REL, xtc_trust_bridge_ | Client job owns trust prefix, enrollment and durable state, including on later refusal |
| catalog::{CATALOG_DOMAIN, CATALOG_PAGE_DOMAIN, CATALOG_FILE, CATALOG_DIR, PAGE_LIMIT, ROWS_PER_PAGE, MAX_PAGES} | XTC_ constants | Catalog policy |
| catalog::{CatalogPage, VerifiedCatalog, text, PreparedCatalog, install} | XtcCatalogPage, XtcVerifiedCatalog, xtc_catalog_title and xtc_catalog_line, XtcPreparedCatalog, xtc_catalog_install | Catalog job owns verified rows, optional links and ordered immutable writes |
| catalog::{derive_rows, build_signed_catalog, verify_catalog, verify_history_page, list_releases, list_releases_at, targets_digest} | xtc_catalog_ | Catalog job owns history, withdrawal state, pagination, verification and read-only anchor |
| trust_publish::{TRUST_SUBDIR, TARGETS_FILE, TIMESTAMP_FILE, CHECKPOINT_LIMIT, OriginCheckpoint} | XTC_ constants and XtcCheckpoint | Signing job owns authenticated digests and high-water marks |
| trust_publish::{ensure_directory_confined, open_existing_directory_confined, init_root, verify_prior_root_self_signed, verify_prior_root_for_rotation, rotate_root} | xtc_trust_publish_ | Signing job requests directory handles and validates predecessor and new root |
| trust_publish::{sign_targets_and_timestamp, sign_targets_and_timestamp_with_options, format_checkpoint_payload, parse_checkpoint_with_header, sign_origin_checkpoint, sign_origin_checkpoint_with_options, verify_targets_against_root} | xtc_trust_publish_ | Signing job owns canonical bytes, keys, ordered signatures and threshold checks |
| trust_publish::{OriginFloorState, origin_floor_state, origin_floor_state_with_signer, next_timestamp_floor, origin_has_trust_metadata, require_origin_trust_matches_head, require_origin_trust_matches_head_with_signer} | XtcOriginFloor, xtc_origin_ | Origin job owns chain, floor, clock, witnesses and comparison with signer |
| trust_publish::{root_dir_time_floor_at, write_or_sync_root_at, write_or_sync_root_at_with_options, write_origin_trust_metadata, write_origin_trust_metadata_at, write_origin_trust_metadata_with_signer} | xtc_origin_ | Origin job orders immutable exposure and sync, preserves forward recovery |
| trust_publish::PreparedOriginTrust::{prepare, prepare_with_signer, targets_bytes, checkpoint, install, Drop} | XtcPrepared, xtc_origin_ | Origin job owns trust lock and stages through installation or cancellation |

Private modules expose no further library names. The bootstrap and publish
binaries map to xtc_bootstrap and xtc_publish_main. Windows Parent::held
and WorkingDirectory map to the same parent handle convention. Internal
cache operations lock, write_tree, differs, unread, restamp, fast,
archive_bytes, stage, publish and sweep map to xtc_cache_.

## Running the checks

Supply the pinned compiler and checker in LASER and LASER_LEAN_CHECK,
writable LASER_CACHE_DIR and CARGO_TARGET_DIR, EXACT3_PIN, K_PIN or
LASER_PIN, and the unmodified Exact3 workspace in RUST_TREE. Use the
workspace's pinned Rust toolchain. The Unix driver needs Git and the
locked dependencies available offline. Node and wasm-ld enable Wasm.
On macOS pass a short scratch directory in TMPDIR or XTC_SESSION_TMP
for the CLI's Unix sockets. A 55-byte temporary path worked on this
host. The [evidence](evidence.json) records the exact commands and results.

| Command | Work |
|---|---|
| `./check.sh` | Verify and build, compare fresh Rust answers, replay, seed faults and run the toolchain and CLI suites in a scratch copy |
| `./check.sh build` | Build the same K source for native and wasm32 with Lean, without tests or a Rust build |
| `./check.sh replay` | Run three K arms against the committed answers and private tests |
| `./check.sh host` | Compare the native adapter with stock Rust, including live Unix errors |
| `./check.sh differential` | Rerun through rung 2 and write evidence for that run only |
| `./check.sh web` | Rebuild and run the supplementary packed web dependent with toolchain |
| `./oracle/sweep.sh walk` | Sample up to 40 faults on the named changed payload source with two workers |
| `python3 -B oracle/review_sweeps.py` | Check the saved samples, K source hashes and explanations for surviving changes |
| `python3 -B oracle/review.py` | Verify saved reports, print uncalled bindings by group and return the integration status |
| `./check.sh bench` | Print seven alternating process pairs and controls |

For the build alone, supply the compiler, Lean checker, compiler pin,
cache and target directories, Python and wasm-ld. Leave RUST_TREE unset.
The build writes libxtc.a, xtc.rs and libxtc.wasm under CARGO_TARGET_DIR/xtc.
It includes every group and the shared modules still awaiting a caller.
Run `python3 -B oracle/test_joined.py` separately to check command dispatch,
isolated storage and transport imports, transitive dependencies, missing
siblings with a warm target, missing groups and compiler failures. The
driver tests use a stub. The fleet command uses the real compiler.

Run `python3 -B oracle/test_baseline.py` to check nested libtest
failures and incomplete runs. The parent failure stays in the case
count even when its captured child prints another test summary.
Run `python3 -B oracle/preflight.py` to check that every mutation
selects exactly one site and that pinned comparison cases still exist.
The combined check also runs this before replaying the groups.
It checks the ranking against the pinned inventory and runs the
[standalone interfaces](shared/published.tsv) on native and Wasm.
The parent also runs the complete and parent probes for storage.
It requires a fresh report for each successful check, compares the
toolchain pins and records the hash of every group ledger. The
[payload check](payload/README.md) also compares the exact diagnostic
for every Unicode scalar with Target::parse.
It checks the compiler and Lean checker digests between groups and
after linking. A deployment during the run invalidates that result.
The runner checks saved Wasm refusals against the assembled source,
all reachable modules, vendor copies, test drivers, vectors, both pins
and tool hashes. It verifies the ordered build and refusal commands
and reports the reused count as `cached_mutations`. A cache miss runs
the affected replay again. The runner processes at most 40 edits per
batch using at most two workers, bounded by CARGO_BUILD_JOBS. Each
edits its own copy and compiles a fresh Wasm module. Rotation includes
freshly generated keys and runs its seven edits against the live cases.
Set `XTC_REFRESH_SEEDS=1` for the coordinator's freeze run.

For a changed payload source, `oracle/sweep.sh` uses the isolated
fixed-vector Wasm check first. Only accepted edits need the joined
replay. [The walker sample](oracle/sweep-inputs.json) pins the isolated
assembly, harness, vendor sources and vectors. The fast stage refused
all 40 edits. A sample that reaches the slow stage must also pin the
joined assembly. The root check verifies the digests before the groups.
[The per-file ledger](oracle/sweep-pins.tsv) counts one active sample
per file. The storage audit checks the original receipts and replaces
the old samples for cache, confined and local with 40 edits each.
The review counts 1,224 refusals and 16 explained survivors across
150 files. Run
`python3 -B oracle/cache_controls.py` to test stale input detection.
Run `python3 -B oracle/bench_walk.py` after the standalone payload
check to compare the live directory walk with Rust. Its optional
argument is the previous standalone build directory.
Use `./check.sh harvest` only to regenerate reviewed vector files. The
ordinary check compares them byte for byte before using them. Cargo outputs stay in CARGO_TARGET_DIR. The integration
workspaces, generated K, host driver and Cargo logs are under xtc/
there. The CLI uses the caller's temporary directory for session work.
Each Rust file has one row in its assigned group's ledger. The root
CSV holds only the header.

Run `./payload/check.sh`, `./storage/check.sh`, `./transport/check.sh`, `./signing/check.sh`,
`./archive/check.sh`, `./origin/check.sh`, `./client/check.sh`, `./catalog/check.sh`,
`./rotation/check.sh` or `./publish/check.sh`
for a single group. Use
`./check.sh joined` for the record probes, group checks and linked build.
The default `./check.sh` runs open groups in disposable copies. Where
their results differ from the reports in the source tree, the lead
saves the fresh report under `oracle/rechecks/<group>/evidence.json`.
Storage writes the final report to `$CARGO_TARGET_DIR/xtc/storage/evidence.json`.
The parent uses this file for freshness and ignores the intermediate
main.json. The [eight settle inputs](storage/oracle/settle.rs) exercise
archive-free admission separately. The audit computes missing calls
from the unmodified suites alone.
The linked report names the exact file used. A missing report or
mismatched hash fails review. If the transport check fails its own
joined audit, review still checks the differential, the separate
control report and every mutation witness. The group exit and the
combined failure stay visible. Joined case reports also live under
`oracle/rechecks/` so the lead never has to overwrite a group report.
The default `./check.sh` refreshes each case report from the linked
toolchain test executable. It also replays payload and runs Cargo through the payload, storage,
transport, signing, archive, origin, client, catalog and publish adapters. The call audit reports K entries missing from the unmodified
crate tests, even when a separate oracle invokes those entries.
The integration gate runs stock and overlay suites separately. Each
uses a scratch copy with a Git index for the packaging test. The joined
CLI and web overlays have dedicated Cargo targets under the build
directory. The storage-only overlay also generates toolchain/build.rs
at the same relative path. Cargo reused that script in a clean run
and [requested the wrong library](oracle/cargo-link-failure.txt). A private
stock target directory prevents Cargo from reusing binaries with the
wrong compile-time manifest path. After the last stock run, the
runner keeps its log and test results and removes its private target
before linking the dependent overlay. The stock executable must emit no K binding log. Both runs must have the
same test names, suite counts, results and failure names. A command
failure with no complete test output fails that comparison. Stock
failures stay visible in evidence.json. Missing K calls independently
fail integration.

The [payload answer check](oracle/impact.py) reads all public entries
from the actual adapter. A temporary binding changes a genuine K
refusal to success. First the live adapter must transmit the changed
answer. Then a separate build for each entry calls K and discards its
answer in favor of stock Rust. The guard must identify that entry.
Storage exercises 45 bindings with skip and replacement controls. It
also checks 36 Unix entries against builds that return Rust answers.
Transport checks 32 entries in four ways, including a build per entry
that discards the K answer. The other groups still need equivalent
checks for masked results.

The integration gate also compiles early-success copies of the generated
bindings in scratch and verifies that the audit detects each omission. See
[storage](storage/README.md) for descriptor loans and cache admission
and [signing](signing/README.md) for checkpoint loans, root checks and
role thresholds. See [archive](archive/README.md) for part installation, Windows path rules, tar writing, bounded multi-member gzip decoding, extraction, manifest encoding and validation and bootstrap arguments. Every completed call records a fingerprint of the
linked archive and overlay sources. Each passing Cargo case runs again in isolation, including the fetch,
payload, local and HTTP unit tests. The collector compares the test
files with the pin, including the complete test module where a file
also contains an adapted implementation. The separate case count
must equal the number of original tests that passed.
[Recorded call counts](oracle/rechecks/archive/case-replay.json) cover all
39 archive and target cases, including 15 K calls from the Python
retention suite.
The [origin audit](oracle/rechecks/origin/case-replay.json) covers both unit
tests and all eight recovery cases. See [origin](origin/README.md)
for staging, rename and recovery, directory cleanup, signer and timestamp bounds, sequence and time ownership. A stale executable from another
workspace fails the audit even when the set of symbols matches.
The [client audit](oracle/rechecks/client/case-replay.json) covers the six HTTP
and confined-read cases and two trust-path cases. See [client](client/README.md)
for pending exchanges, cache rollback, clocks and saved trust metadata.
The [catalog audit](oracle/rechecks/catalog/case-replay.json) includes all eleven
catalog and anchor cases. See [catalog](catalog/README.md) for the read-only
anchor, withdrawal intervals, pin checks and release listing. The [rotation check](rotation/README.md)
replays each of the seven rotation and crash cases through the whole-crate build.
The [publisher audit](oracle/rechecks/publish/case-replay.json) includes the ledger
test, the three publishing cases and both qualification cases. See
[publish](publish/README.md) for the command tags, signer floor, ledger receipts and backup acknowledgement.

The driver and byte layout are in [PLAN.md](PLAN.md). See the
[study](research.md) for unported modules, host limits and test gaps.

## Scaffolding

Physical source lines beneath each oracle directory are counted by
`python3 -B oracle/lines.py`. The harness includes replay tests,
generators and audit scripts. The adapter includes handwritten bridges
and workspace overlay code. Both counts exclude generated bindings,
reference extracts, manifests and vector files. Neither earns K source
credit.

| Directory | Harness | Adapter |
|---|---:|---:|
| oracle | 4,179 | 700 |
| storage/oracle | 4,698 | 1,570 |
| transport/oracle | 4,679 | 1,513 |
| signing/oracle | 980 | 155 |
| archive/oracle | 2,903 | 798 |
| origin/oracle | 1,675 | 542 |
| client/oracle | 1,474 | 388 |
| catalog/oracle | 1,141 | 321 |
| rotation/oracle | 299 | 0 |
| publish/oracle | 3,098 | 953 |
