# Walk group handoff

The eight published interfaces now run in the K implementation of
`src/lines/walk.rs`. Zero rows changed rung. The source was already
complete at rung 3 with 751 lines, and `tests/walk_and_tight.rs` remains
replayed at rung 3 with 644 lines. Rungs 0, 1, 2 and 4 have zero rows.
[Coverage](coverage.csv) lists the implementations. No walk row is
waiting for a shared declaration.

## Verification

The [full check](evidence.json) ran in a clean archive of 5f45d16f4d
on macOS arm64 with Laser 3214567e and Rust 1.100.1. Engine file hashes
matched before and after. Linux was unavailable.

- With RUST_TREE unset, the native64 ABI, Wasm library and native
  storage owner built from K. Lean approved 331 sites with 129 residual
  checks on both compact targets, 436 with 144 residual in the native
  owner and 362 with 140 residual on both retained visitor targets.
  The 1,640-symbol join had 2,340 approvals and 1,261 residual checks
  on each target with the extra source listed below.
- All 1,261 Rust vectors matched. The 30 replay tests and one retained
  visitor test passed on optimized native, sanitizer, Pilot and Wasm.
  The native owner also checked 156 offset cases and all 256 cell tags.
  All 616 platform rounding comparisons matched libm.
- Stock and integrated builds each passed 81 exact-text tests, 3
  exact-text-balance tests and 3 additional release tests. Seven were
  ignored by default. Four still require unavailable Unicode 18.0.0
  conformance files. The five assigned cases matched on 33,025 ranges,
  244 solver answers and 3,974 shaper targets.
- R9 controls caught 19 skipped calls and 19 corrupt returns. R11's
  parser workload does not apply to prepared numerical rows. R12 probes
  preserved terminal cursors through usize::MAX, error text, panic order
  and zero callbacks for malformed providers.
- All 31 targeted mutations failed. Only owner.lsrk needed a new sweep.
  It refused 38 of 40 with no timeouts. Four unchanged files retained
  155 of 160 on the same pin. [Seven survivors](mutation-survivors.tsv)
  have documented equivalence arguments.

The repository check passed all 22 caps tests, issue format and 2,549
LLP reference checks with zero errors or unchecked references.

## Ownership and remaining work

K stores the projected cells, source endpoints, styles and breaks.
It owns the local lease, cluster safety lookup, plain prefix trim,
refit ticket, line decisions, publication, metrics and width search.
The caller owns the prepared data and closure. Providers retain
isolated shape payloads and complex paint jobs. The native adapter
links the generated K session separately from the compact ABI.

The [benchmark](bench.json) measured 7.05 ms K and 1.94 ms Rust per
batch. Peak additional requested heap was 5,457 bytes K and 16 bytes
Rust. Keep shipping Rust. A shared read-only prepared loan could avoid
the repeated projection on every width probe.

The lead's manifest omitted itemize/buffer.lsrk. The first archive
failed the production source check. Walk includes that owner locally
in the joined check. The upstream manifest still needs the addition.
See [NOTES.md](NOTES.md) for the exact request and [research.md](research.md)
for the earlier failures and evidence limits.
