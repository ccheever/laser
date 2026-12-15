# Audit response for session/verify/api

Commit ec4429be captured the Rust answers before the K fixes. The earlier implementation disagreed on 24 nested replay cases.

## Session findings

| Finding | Change | Regression check |
|---|---|---|
| S1 | Run the replay check before rendering a nested refutation. Propagate its domain error text separately from malformed input. | The audited `open /` input and additional mismatch cases run in claim, property and receipt requests with both display settings. |
| S2 | Check nested replays in input order before fact counts or canonical ordering. | The empty input with walk 4294967295 and session 1 competes with a duplicate termination fact and a missing fact. The replay error wins. |
| K5 | Check both walk widths before constructing Rust values. Use checked conversion instead of truncation. | Standalone and nested depth and deepest at 2^32−1, 2^32 and 2^64−1. |

Both test files are replayed. The ten older K tests remain additional checks. The [adapter inventory](README.md#integration-scope) names the Rust-only portions of that experiment. Direct vectors pass the original counterexamples. The display adapter reconstructs already checked values from the fields the public API retains. Six dependent failures keep the crate at rung 2. See [the control diagnostics](research.md#integration-remains-blocked). The stock control reruns the failing names in an unmodified export without Git metadata.

An initial portability rerun placed temporary sockets under a long build path and reported `path must be shorter than SUN_LEN`. Both runs now use the same short temporary root.

## Round 2

| Finding | Change and regression check |
|---|---|
| G4 | Vector 127 puts a state mismatch in a claim and a checkpoint mismatch in a property. Replaying properties first reports the wrong error. |
| G5 | Vector 126 compares state keys 1 and 4294967297. Their low words agree, but the full keys differ. The refusal prints both 16-digit values. |
| K5 | `sv_valid_widths` scans the parsed request before dispatch. Vectors 128–139 combine both width fields at 4294967295 and 4294967296 with a checkpoint error, a missing fact or an earlier claim failure. |

Commit c1e09a943 captured these cases first. Before the fix, vectors 131–133 and 137–139 returned domain errors where Rust rejected the request. The `late width check` seed removes the new check and leaves the original checks in `sv_walk` in place.

The [round 2 sweep](oracle/mutation-followup.tsv) of `session.lsrk` initially refused 37 of 40 seeds. Vector 140 checks that a successful replay inside an authored claim is emitted once. The private test `test_sv_receipt_capacity` supplies 708 and 709 bytes for a 709-byte intermediate receipt. These checks refused all three survivors on the repeat sweep. Both runs used the command below with a 30-second timeout.

## Reproduction and mutation checks

- **K1** — `check.sh` takes the reference checkout and tools from the [environment](README.md#reproduction). The manifest with the reference path is created only in the build tree. No source generation from Rust is needed to compile K.
- **K2** — Every named seed runs against the native vector comparison. Any survivor must also pass the full three-arm suite, including private K tests. The leading-zero seed reaches that second check. Results are in `mutation-results.log` in the build directory.
- **K3** — The replay and mutation readers split JSONL as bytes. A vector puts U+2028 and U+0085 inside one answer.

The initial kmutate sweep covered 9 implementation files, including declarations. Of 303 seeded changes, 300 were refused after replaying survivors with expanded tests, 1 timed out separately and 2 were equivalent. [Sweep results](oracle/mutation-sweep.tsv) retain the original locations. A difference number is a zero-based vector index. [Equivalent changes](mutation-survivors.tsv) give the reason for each remaining survivor.

The writer timeout repeated inside test_sv_codec when the sibling test was forced true. Timeouts are excluded from the refusal count.

Run the following from the crate directory for each module in the `files` list in `oracle/check.py`. The probe builds the copied source with Lean and forced checks, runs the private tests and compares output bytes, refusals and short-buffer behavior to committed vectors. It writes build files only in the disposable copy used by kmutate.

```bash
kmutate "$module.lsrk" --root . --jobs 1 --timeout 18 --run 'python3 oracle/probe.py' --out "$CARGO_TARGET_DIR/$module.tsv"
```
