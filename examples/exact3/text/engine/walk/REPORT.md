# Walk audit handoff

Both assigned files reached rung 3. One source is complete and one test
is replayed. There are no rows at rungs 0, 1 or 2. Rung 4 belongs to
the coordinator. [Evidence](evidence.json) records the commands.

1. The complete check on Laser 3214567e and Rust 1.100.1 matched 1,261 Rust vectors in 30 tests per arm plus the retained visitor test. All 616 platform round results matched libm.
2. A clean archive of 4ed6388162 passed on macOS arm64 with lane variables unset. SHA-256 manifests of the engine tree matched before and after. Linux was unavailable.
3. With RUST_TREE unset, `./check.sh k` built the native64 ABI and Wasm library from the committed K modules.
4. The stock and K-backed suites each passed 81 exact-text, 3 exact-text-balance and 3 additional release tests. The native driver detected 10 skipped calls and 10 corrupt returns.
5. [Coverage](coverage.csv) counts 751 source and 644 test lines by newline. All five assigned cases matched in a separate recording of 33,025 ranges and 244 solver answers.
6. The wider advance interface preserved native offsets through usize::MAX. Both builds matched panic text and zero callbacks on missing breaks and on an undefined height with missing breaks.
7. All 31 targeted faults failed. The three new kmutate sweeps rejected 115 of 120 faults with no timeouts. The unchanged arena sweep retained 40 of 40 on the same pin. [Five survivors](mutation-survivors.tsv) are equivalent on reachable states.

Lean approved 331 sites with 129 residual checks on both targets.
The arena build had 362 approvals and 140 residual checks. The combined
1,552-symbol engine had 1,784 approvals and 1,104 residual checks.
The approval counts held steady and each build gained one checked site.
The repository check passed 22 caps tests, issue format and LLP references.

## Ownership and costs

K owns candidate selection within the scan, range decisions, refit
polling, delivery order, metrics and width search. The adapter borrows
the paragraph, forwards requests to prepare, paint and selection and
calls the supplied Rust closure. The original tests stay in Rust.
The native comparison covers the landed K portions of those providers.

The [benchmark](bench.json) measured 3.48 ms K and 1.23 ms Rust per batch
with 16 additional requested heap bytes on each path. Keep shipping Rust.
See [research.md](research.md) for workload limits and initial failures.

## Shared issues

The engine inventory still stops at `AssertionError: .../text/engine/src/bidi.rs`.
It counts a final empty field. Both bidi and walk use physical counts.
The compact ABI omits the shared visitor, so retained history is tested
in the separate K arena join. Immediate callback delivery runs in the
native comparison. See [NOTES.md](NOTES.md) for the shared changes.
Seven tests are ignored by default. Three ran in release. The other
four require the unavailable Unicode 18.0.0 conformance data. No walk
implementation blocker remains.
