# Response to the paint edits audit

The audit reviewed 513a16a27. It found no Rust/K result difference
in its differential runs. It did find an exported K policy with no
direct test, an ambiguous integration exit and a wasm size difference.

## Verification on Update 5

A single `./check.sh` invocation exited 0 on a clean Git export of
e3c670bf9 with the lane variables unset and the Cargo caches reused.
The committed [evidence](evidence.json) comes from that invocation.
All 228 tests passed on the three Laser test arms and wasm32. The
replay file measured 530,797 bytes. All 284 Rust vectors and five
million generated comparisons matched. Of 280 sampled mutations, 278
were refused and two were equivalent. All 13 separate semantic seeds
and 13 adapter bypasses were detected.

The 13 scoped tests passed. Linked web reported 1,034 passes and 50
failures. The routes dependent reported 85 passes and six failures.
All 56 failures reproduced on stock Rust with matching diagnostics.
That gives a passing regression check and a failed strict verdict.
The four source rows remain at rung 2. The five Rust test rows remain
at rung 0. The separate `./check.sh build` passed with RUST_TREE unset.

## M2 — token policy in web_edits_render

I changed only the render function's token expectation from 3 to 1 in a
scratch copy. With the old tests, `./check.sh focus paint_edit` exited 0
with 32 passes. With the new tests, the same copy exited 1. The failing
case was `test_web_edits_token_render` in native O3, ASan/UBSan and Pilot.
The unchanged implementation passed all 33 focused tests.

The new test in oracle/state.lsrk calls the exported function directly.
Its first row is `[0,0,10,1,0,10,3,10,11,3]`. For retained `color:red;`
and declarations `color:red;color:blue;` the token edit must return 11,
write `color:blue;` and report binding 0 at [0,11). Other cases exercise
an unthemed retained or replacement leaf, an absent leaf, the root-height
flag, mismatched pairing, paired success, and the corresponding non-token
policy. They check the first refusal code as well as successful outputs.
The `token_policy` seed in oracle/targeted.py now makes this exact edit
on every full run. It requires the named test to fail after compilation.

## G1 — distinguish a regression from an existing suite failure

The default `./check.sh` requires successful scoped library tests and
all differential, build, mutation, bypass and negative controls. If the
linked web suite fails, it reruns the failed cases by exact name and
target on an unmodified Rust mirror. For a failing routes suite it reruns
the entire dependent. The Rust commands, exits, totals and failures
remain in evidence.json. No test is marked ignored by the adapter.

The gate in oracle/gate.py compares names, targets, panic locations and saved
diagnostics. It disregards scratch directory names, Rust thread IDs,
the process-wide backtrace hint and trailing whitespace. No failure
list or failure count is an allowance. A missing result, abnormal
exit, unmatched failure or different diagnostic fails the check.
The full routes counts must also match. The test in oracle/gate_tests.py exercises
two accepted cases and seven refusals, including a changed message
at an unchanged panic location. The negative link check separately
proves that disabling K shifts breaks an original consumer test.

`integration_gate.passed` records this regression check. The stricter
`integration_gate.rung3` requires clean linked suites. Running
`./check.sh strict` enforces both in the process exit. A reproduced
stock failure keeps rung 3 blocked even when the regression check passes.

## G2 — wasm replay size

The audit measured 476,182 bytes against 529,680 bytes on this host for
the old 226-test build. Both executions passed every test. The cause
of that historical size difference is unconfirmed. The runner in oracle/modules.py
now records the SHA-256 of the replay source and wasm file, their actual
execution count and binary size, and the versions of clang, wasm-ld
and Node found on PATH. These are diagnostic metadata. The wasm runner
requires the full set of test exports and checks every result. It
does not require identical binary size across toolchains.

## M3 and the remaining audit observations

At paint_ranges.lsrk line 15, changing `stop>0` to `stop>1` only changes
whether a single CR before LF survives until the indentation scan.
That scan consumes the CR and leaves an empty lexer input either way.
The equivalence is in mutation-survivors.tsv. The new CR test checks
empty LF, empty CRLF and a one-digit line before CRLF. Other audited
mutants already failed existing tests.

The audit confirmed the sibling plan, mode, color and storage boundaries.
There are four complete runtime rows and five native-only test rows.
There is no partial or untouched row. No edits path was listed in
STALE-BASE.tsv. The check verifies both vendor directories against the
published snapshot before assembling K.
