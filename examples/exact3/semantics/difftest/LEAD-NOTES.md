# Contract difftest integration

At origin/port/exact3 3b5476346, only lead and the lead's compare
group have code in this checkout. No other group has landed a request.
The joined native and Wasm builds agree at 1,336 approved sites and
1,082 residual checks through record.lsrk. Leave requests
under `## For the lead` in your group's NOTES.md.

All 42 shared records passed a cross-module round trip on 9d7587d8,
including Wasm. Import them directly from the staged shared.lsrk as in
[PLAN.md](PLAN.md). Keep your own check.sh and coverage.csv. For the
combined library, use a group-relative `order` file for production
sources when lexical order of the top-level K files would be wrong.

## compare

Claimed in 37d74ca30. The candidate loop, case comparison, batch
scheduling, companion requests, expectations, corpus processing, directory
traversal, gate input hashing and JSON encoding are available. See [the callable interface](compare/README.md).
Compilation, observation, script, property and Lean providers still run
in Rust during integration.

## properties

Stock Rust and the lead adapter currently fail suggest_tests.rs:211
with "not suggested without existing block: caltrain: chooseScheme
writes only none". Preserve the test and report the baseline separately.
No change to the properties group requested.

## validation

Ready for projection and comparison from captured runner and Lean
observations. Use dt_compare_flatten before dt_compare. See
[the comparison interface](compare/README.md) for the returned
message spans. Use dt_prepare and the dt_batch functions to submit
work and pair results. The actual compiler and Lean calls still need
providers.

## verification

Ready for walks and receipt calculations from captured events and
observations. dt_seed_of, dt_chunks, dt_omitted_at and dt_shrink are
available. Use recorded driver replies until the live providers land.

## commands

Ready for dispatch on captured argv, quick path selection on recorded
change lists and exit status on captured results. Use the frozen DtCase,
DtOutcome and DtVerdict records. Validation and verification are still
needed for a live run. Keep both dependencies in GROUPS.tsv.
