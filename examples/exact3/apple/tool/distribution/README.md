# Apple build distribution

The build owns the job, byte storage, root paths, optional values and
published argument and source lists. Pass option bits separately from byte
loans so an empty file differs from an absent one. K borrows inputs until
the pending operation completes. Each writer owns its exclusive destination
until it returns a length. A negative required length publishes nothing.
The host performs the selected file or child operation once and returns
the original result. A later error does not undo completed file writes.

## Interface and ownership

| Rust item | K counterpart | Owner and result |
| --- | --- | --- |
| auth::C_HEADER, START | at_auth_header, at_auth_start | K owns immutable header and linker root bytes. |
| auth::prepare | at_distribution_manifest, at_auth_selection | Contract K builds the arena, validates auth and returns a callback span or diagnostic. K publishes the header, source and callback together. |
| auth::hooks | at_auth_hooks, at_auth_fragment | K owns the template, escaped literal and substitution. Build adopts Swift bytes. |
| auth::link | at_auth_arguments | K selects the archive, framework and ordered linker roots. Build retains argv. |
| delivery::C_HEADER | at_delivery_header | K owns the immutable declarations. |
| delivery::prepare | at_delivery_prepare | K selects file checks, errors, header and host, and serializes validated fields. Delivery owns signed bootstrap validation with a wall clock. |
| delivery::hooks | at_delivery_hooks | K returns the shared None, View, Origin or Account tag. |
| delivery::stage_bundle_assets | at_delivery_stage_bundle_assets | K sequences metadata, plan, launch rows and carrier copy. K accumulates request fields and the Loader encodes EXLS. |
| delivery::write_bundle | at_delivery_write_bundle | K requests the carrier read and selects the launch plan or origin envelope. |
| delivery::record | at_delivery_record | K owns SHA-256, replacement, sorted asset map, JSON and metadata write order. |
| delivery::link | at_delivery_arguments | K issues an archive request and publishes linker arguments after success. |
| delivery::target_archive | at_delivery_target_archive | K selects the delivery unit for the supplied target. |
| delivery::build_archive | at_distribution_recipe, at_distribution_artifact | K selects the target directory, package, library, arguments and artifact. Catalogue owns device wrapper and command execution. |

## Checking the port

Run `./check.sh` in the sourced port environment. Set `RUST_TREE` to the
pinned Exact3 source tree outside the lane layout. The check expects
`LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `K_PIN`, `EXACT3_PIN`,
`CARGO_TARGET_DIR`, pinned Rust and a populated offline Cargo cache.
It uses Python 3, Git, Cargo, Node and the Apple SDK. The scratch path
for the macOS socket tests must fit SUN_LEN. Set `DIST_SHORT_TMP` to
a short writable scratch directory if needed.

* `./check.sh build` builds the distribution and Contract provider libraries
  and their native ABIs with Lean, without reading the Rust tree.
* `./check.sh` regenerates and compares the Rust vectors, runs Laser's
  optimized, forced-check sanitizer and Pilot tests, checks the Wasm
  exports in Node and uses the lead join for the two map cases. It
  verifies the mutation ledger against the exact source, fixed tests,
  compiler pin and vectors and reseeds follow-up changes. It then runs
  stock and integrated suites and the per-entry controls.
* `./check.sh --sweep` refreshes the original distribution sample.
  For the separate providers and batches see the file-specific commands
  in evidence.json. Only refresh a changed implementation or test input.
  The original order and argument order are saved with their ledgers.
  The check requires those exact prefixes, then independently checks
  the appended files. The original sample keeps its original pin.
  `./check.sh --record` refreshes the asset, private and host vectors.
* `./check.sh bench` measures the in-memory three-asset writer with nine
  alternating Rust and K sample pairs of 1,000 calls, Rust noise pairs
  and separate peak RSS probes. See benchmark.json for the raw data.

## Host boundaries and limits

The build holds file handles, buffers, paths and result lists. The job
prefix follows the shared AtJob and AtRequest layouts. Use 20 zeroed
u64 cells with the caller's generation and remaining credit. Supply
eight AtCompletion words to at_distribution_step. A mismatched identity
leaves the pending request intact. The job consumes valid completions
once and releases borrowed data at completion or cancellation. A caller
that gets a negative capacity answer retries the writer before issuing
the corresponding file operation. Byte loans and outputs fit u32.

The overlay keeps the original test modules and integration files.
It lends the existing Manifest as preorder node metadata and raw text.
The separate Contract library reconstructs the typed tree and evaluates
the original K auth rules. The account-origin START constant comes from
at_auth_start at build time. Hooks use scalar-aligned windows above
64 KiB. A complete manifest must still fit the provider's u32 offsets.
No sign-in credentials or simulator sessions are used.

K builds commands in a local array of 16 AtDistributionArgument rows.
The output loan contains concatenated UTF-8. Word zero gives the count,
words 1 through count are cumulative ends, and words 17 and 18 give the
Cargo working directory argument's range. The last Cargo row is the
expected library name. The adapter passes the remaining argv to catalogue.
Rust still supplies signed bootstrap verification, Plan decoding,
launch-set derivation, guard and route resolution, device wrapping and
actual I/O. The Loader K library accumulates closed request rows and
publishes EXLS. The private archive oracle uses a captured command reply.

The suite compares failing test names with the stock control and records
both results in evidence.json. It runs the library, binary, both assigned
integration targets and the default exact-macos suite. The Swift budget
failure blocks rung 3. The ignored simulator builds, HTTP server and
on-device journeys have no offline substitute. Both Rust test files
therefore stay at rung 0. See coverage.csv and research.md for details.

## Size of scaffolding

The four Rust adapter modules contain 600 physical lines. The two
provider entry files contain 89 K lines. Adapter installation, probes
and integration scripts add 371 lines. Other oracle code, K test
helpers, the paired driver and check script contain 2,089 lines.
These counts exclude fixed data, dependency sources, manifests, locks
and compiler output. None increase the 500 assigned source lines.
