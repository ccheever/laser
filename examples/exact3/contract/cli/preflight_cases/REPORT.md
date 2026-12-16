# Preflight fixture report

The four assigned test files contain 3,793 physical lines and 85 tests.
All four are partial at rung 1. Zero files are at rungs 0, 2, 3 or 4.
There is no full-file replay or replacement recommendation. Shipping
Rust remains in place.

## Completed runs

| Check | Result |
| --- | --- |
| Stock contract, selected unmodified tests | 84 passed, 1 failed |
| Initial scratch adapter, same tests | 84 passed, same 1 failed |
| Capture against unmodified Rust | 86 passed, same 1 failed, including two additional harness cases |
| Initial adapter, exact-agent-mcp | 19 runtime tests passed, rustdoc failed |
| Native optimized, checks forced with ASan and UBSan, Pilot | 495 passed per arm across component runs |
| wasm32 via Node | 493 passed. The two turn tests did not finish the Wasm rerun. |
| kmutate | 74 of 80 refused, six equivalent changes documented, zero timeouts |
| ref-check | 337 LLP documents, 2,373 references, no errors |
| Ordering benchmark | 15 pairs plus Rust control, 673 input bytes and 176 scratch bytes per arm |

[Evidence](evidence.json) aggregates completed component runs.
The [vectors](oracle/vectors.jsonl) have 1,196 observations including
the 85 test names. The 495 K tests consist of 302 distinct lexical
inputs, 82 manifests, 109 order and boundary cases and two callback
tests. The [mutation ledger](mutation-survivors.tsv) explains every
survivor. See [research](research.md) for limits of the timings.

## Failures and blockers

1. The targets group has only coverage.csv. K lacks cli_preflight,
   saved web admission and package checking. The manifest, driver,
   command and analysis producers are also missing. The adapter still
   invokes Rust compilation, schema checks and lowering. The publisher
   has a Rust filesystem host. The three-arm comparisons cover the
   named projections only.
2. Stock and the initial adapter both returned Cargo exit 101 for
   miswiring::a_template_location_names_its_path. At miswiring.rs:617
   the assertion called `Result::unwrap_err()` on an `Ok` plan. The
   [failure output](oracle/stock-failure.log) matches after replacing
   the thread number. The harness separately captured the five later
   inputs. The original assertion remains in the suite.
3. The dependent's rustdoc step reported `error[E0463]: can't find
   crate for contract` at agent/mcp/src/dev_preflight.rs:10:5.
   The check now supplies the generated dependency directory to rustdoc.
   This repair and the revised adapter with a diagnostic limit still
   require an integrated rerun.
4. During that rerun multiple local programs stopped at process startup.
   Laser, contract and exact-agent-mcp showed zero CPU time after five
   minutes. A one-second sample of Laser found all 811 samples in
   `_dyld_start`. The stalled lane jobs were stopped. Fresh
   `laser --version` and `node --version` attempts timed out after
   15 and 10 seconds respectively. npm run check produced no output
   before being stopped. The separate Python reference check passed.
   The full capture-to-adapter comparison, call markers, final native
   turn build and Wasm turn run remain unverified together. Run
   `./check.sh` once local program startup works again.

No independent review was performed. The lane disallows reviewers.
