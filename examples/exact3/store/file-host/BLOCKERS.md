# Remaining file-host work

The following checks reproduce the boundaries in the integrated build.
Run `python3 -B checks/overlay.py` from this directory. Set
`host="$CARGO_TARGET_DIR/file_host_overlay/fh/integration/store/file-host"`
in the same environment. Each command below inspects the copy with the
K replacements applied. The 17 partial rows span these 12 groups.
[NEEDS.md](NEEDS.md) lists the provider loans and payloads they require.

| Group | Remaining Rust behavior or platform dependency | Reproducer |
|---|---|---|
| Core | The observer owns callbacks and the name session still keeps the native trace and live path list. The K disk model limits individual images to 16 MiB. | `rg -e 'observer.take' -e 'type Trace' -e 'pub made' "$host/src/fault.rs" "$host/src/native/names.rs"` and `rg -e '16777216' vendor/faults/disk.lsrk` |
| Identity | Web still decodes header bytes and selectors. The directory still enumerates entries and retains ancestor and namespace leases. | `rg -e 'header_version' -e 'read_selector' -e 'read_dir' -e 'Lease::namespace' "$host/src/native"/{kind,publication}.rs` |
| Disk | The numbered descriptor inventory, lease and native dispatch share live file descriptions. The Android lock branch needs an Android host. | `rg -e 'fn claim' -e 'Self::Two' -e 'flock' "$host/src/disk.rs"` |
| Handles | Eviction still removes live files from the volume's cells and updates usage. Retirement now uses K throughout. | `rg -A22 'fn room\(' "$host/src/native/handles.rs"` |
| Log | Append and close operate on the same web Group and underlying buffers across a failed barrier. | `rg -e 'stream.append' -e 'stream.close' "$host/src/native/log.rs"` |
| Segments | Installation needs the same frozen image and live map through root sync, retry and replacement. | `rg -e 'self.with_log' -e 'write_root' "$host/src/native/segments.rs"` |
| Recovery | K orders head publication and retry. Rust retains the hydrated layout, encodes slot fields and publishes certification after replay. | `rg -e 'layout_slot_bytes' -e 'publish_certification' "$host/src/native"/{heads,open}.rs` |
| Fill | Real hole seeking needs Linux or Android. The witness still borrows a live stream and its lease. | `rg -e 'AHEAD' -e 'fn witness' -e 'seek' "$host/src/native"/{fill,witness}.rs` |
| Volume | Cleanup, reservation and settlement still share mutable stream, segment and root maps. | `rg -e 'self.files' -e 'self.segs' -e 'self.root' "$host/src/native/volume.rs"` |
| Native | Admission calls a reader over a live handle while preserving lease ordering and callback reentry. | `rg -e 'OpenReader' -e 'namespace_if_present' "$host/src/native/mod.rs"` |
| Store | K maintains web-host debt. The web handle, service cells, visitor and admission callbacks still need live value and refusal loans. | `rg -e 'browser_debt' -e 'visit:' -e 'self.store.commit' "$host/src/lib.rs"` and `rg -n "record SapiRefusal|reason:" vendor/api/shared/refusal.lsrk` |
| Probes | The external guest process, ordered ledger and device power cuts require the guest protocol and an actual test device. Profiling, VFS and comparison workloads use platform features. | `rg -e 'fn inspect' -e 'fn matching' -e 'fn parse' "$host/powercut"/{guest,ledger}.rs` and `rg -e 'required-features' -e 'harness = false' "$host/Cargo.toml"` |

## Missing whole-file replays

Each group ledger identifies its unclaimed cases. Run the standalone
group checks, then run `python3 -B checks/trace.py identity`, substituting
the group name for each group beyond core. Compare unmatched tests with
that group's `exact-store-file-host.log` in
`$CARGO_TARGET_DIR/file_host_groups/GROUP/fh`. The omissions include
early exits, tests of other crates, ignored hourly or exhaustive
schedules and nested suites. The examples and comparison harness have
no default test trace. An isolated successful call cannot establish a
whole-file replay.

## Friction

On 3214567e the scalar falsifier cannot load imported functions in
zero-argument fixture probes. After `./check.sh build`, run
`"$LASER" verify "$CARGO_TARGET_DIR/fh/joined/seams.lsrk" --lean --explain`.
The unsupported calls report `requires PilotState::new_program`.
The production join and individual shared module proofs require zero
counterexamples. The graph-aware Pilot, native and wasm32 checks run
the fixture calls. The lane's BLOCKERS.md includes the minimal two-file
reproducer and historical diagnostics for earlier pins.
