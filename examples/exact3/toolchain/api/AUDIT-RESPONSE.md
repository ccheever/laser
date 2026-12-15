# Audit response for toolchain/api

The artifact-only boundary already agreed with Rust. Its mutation now changes a committed answer.

## Toolchain findings

| Finding | Change | Regression check |
|---|---|---|
| T1 | Replace the five build-time lookups with ABI calls for Target::tag, ArtifactTarget::tag, CatalogReleaseStatus::as_str, DistributionProfile::as_str and permits_native_code_ota. | The oracle calls tag-at, status-at and profile-at across every index and the first out-of-range index. It checks OTA decisions with profile parsing. The adapter reruns the API and exact-toolchain tests. |
| T2 | Exercise the first artifact-only tag as a host, all other artifact-only tags and invalid spellings. | The `artifact as host` seed changes h>=4 to h>4. The platform request at zero-based vector 336 refuses it. |
| T3 (round 2) | Exercise `tc_accepts` with browser targeting Linux and the last host tag followed by the first artifact-only tag. | Vector 416 reports a Windows host mismatch. Vector 417 reports an unknown iOS host. The `accepts host bound` seed changes the second result to a mismatch. |

Only the four constants are generated from K at build time. Both Refusal constructors call K, including when a dependent supplies its own static error code. See [integration scope](README.md#integration-scope) for the test overlay's const qualifier change, borrowed results and the host boundary. The private SDK test also checks the explicit request and response sequence.

The [second schema sweep](oracle/mutation-followup.tsv) covers the revised enum writers. Of 40 mutations, 25 failed immediately. New vectors for malformed parts, hashes, release status, sequence and selector payloads and private tests for duplicate fields, invalid shapes and the quote cursor refused another 12. The three duplicate checks left over are redundant with the field type checks. They are included in the equivalence table.

## Reproduction and mutation checks

- **K1** — `check.sh` takes the reference checkout and tools from the [environment](README.md#reproduction). The manifest with the reference path is created only in the build tree. No source generation from Rust is needed to compile K.
- **K2** — Every named seed runs against the native vector comparison. Any survivor must also pass the full three-arm suite, including private K tests. The leading-zero seed reaches that second check. Results are in `mutation-results.log` in the build directory.
- **K3** — The replay and mutation readers split JSONL as bytes. A vector puts U+2028 and U+0085 inside one answer.

The initial kmutate sweep covered 12 implementation files, including declarations. Of 422 seeded changes, 409 were refused after replaying survivors with expanded tests, 6 timed out separately and 7 were equivalent. [Sweep results](oracle/mutation-sweep.tsv) retain the original locations. A difference number is a zero-based vector index. [Equivalent changes](mutation-survivors.tsv) give the reason for each remaining survivor.

The six timeouts repeated in the native probe. The cohort loop reached vector 268, the Unicode search stopped in test_tc_exact_spans or vector 290 and the writer stopped in test_tc_codec. Timeouts are excluded from the refusal count.

Run the following from the crate directory for each module in the `files` list in `oracle/check.py`. The probe builds the copied source with Lean and forced checks, runs the private tests and compares output bytes, refusals and short-buffer behavior to committed vectors. It writes build files only in the disposable copy used by kmutate.

```bash
kmutate "$module.lsrk" --root . --jobs 1 --timeout 18 --run 'python3 oracle/probe.py' --out "$CARGO_TARGET_DIR/$module.tsv"
```
