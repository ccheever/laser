# Contract difftest integration

At origin/port/exact3 2cd2451f3 the lead is the only implementation
present. There are no pending shared type requests. Leave requests
under `## For the lead` in your group's NOTES.md.

All 42 shared records passed a cross-module round trip on 2f0700f0,
including Wasm. Import them directly from the staged shared.lsrk as in
[PLAN.md](PLAN.md). Keep your own check.sh and coverage.csv. For the
combined library, use a group-relative `order` file for production
sources when lexical order of the top-level K files would be wrong.

## compare

Claimed in 37d74ca30. The original Rust driver can supply captured
candidate results while the other groups are developing their modules.

## properties

Stock Rust and the lead adapter currently fail suggest_tests.rs:211
with "not suggested without existing block: caltrain: chooseScheme
writes only none". Preserve the test and report the baseline separately.
No change to the properties group requested.
