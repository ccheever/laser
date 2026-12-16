# Web output lane

Experimental. Keep shipping Rust. No reviewer was convened under the brief.

| Rung | Source files | Test files | Rust lines |
|---|---:|---:|---:|
| 0 | 0 | 2 | 1251 |
| 1 | 0 | 1 | 136 |
| 2 | 5 | 0 | 983 |
| 3 or 4 | 0 | 0 | 0 |
| All | 5 | 3 | 2370 |

The local delivery checker is complete for generated continuations at the pin.
Four production files remain partial. The agent manifest test is replayed.
Both other test files have uncovered cases.

## What moved in Update 6

No coverage row advanced. The four partial production rows now give K
more of the work. The remaining owner or blocked case for each partial
file has a small example under repro and an explanation in BLOCKERS.md.

| Rust file | New K ownership | Outstanding dependency |
|---|---|---|
| output.rs | Revision selection, measurement rows, outcome JSON, summary and IO errors | Live staging, fingerprint and receipt resources plus conversion to the Rust outcome |
| output_measure.rs | Job claims, completion, first error, count lookup and codec diagnostics | Scoped threads, mutex and the brotlic stream |
| delivery.rs | Ordered file merge, replacement of both reserved keys and outer errors | DeliveryBootstrap field decoding, URL checks and digest state |
| agent_manifest.rs | Sidecar key, canonical payload transfer, refusal and repair | Plan transport, live census and build_for |

## Current verification

Laser 335a4d45, Exact3 fa6a2bcc, rustc 1.100.1. Reproduce with
`./check.sh` after sourcing the lane environment. The pre-edit full run
is preserved in oracle/update6-before. The final evidence combines the
full post-merge run with two additional private guard tests and the
repeated sweeps for those tests. The production K matched byte for byte.

All 272 Rust vectors and 22 private cases passed on optimized native,
the sanitized build, Pilot and Wasm. Native64 and wasm32 each approved
1,210 Lean checks and retained 740 runtime checks. Native generated
comparisons matched one million scripts, one million HTML inputs, one
million delivery maps, one million measurement batches, 100,000 file
indexes and 59,218 browser module bytes. The maps reuse the HTML corpus.

The check caught 35 of 35 default substitutions. Removing each of 29
required call counts separately failed the trace predicate. The mutation
sweep refused 40 of 42 seeded changes. The two equivalent changes are
listed in mutation-survivors.tsv. Nine files retained their verified
results. Five were swept afresh. The five-group join covers 68 sources
in three modules and produced no diagnostics.

| Cargo package | Passed | Failed | Ignored | Traced K calls | Exit |
|---|---:|---:|---:|---:|---:|
| exact-static-web | 1,038 | 46 | 250 | 429,472 | 101 |
| exact-web-routes-check | 85 | 6 | 21 | 11,789 | 101 |

The web count includes the passing doc test. All 455 enabled library
tests passed, including the style guard and 11 focused output cases.
Five of six cases in output_tests reached K. The bake-only case returned
earlier. The agent sidecar test made 101 calls. Delivery passed three,
failed once at a loopback bind after the signed builds and ignored two
hourly browser cases. Its JavaScript mutation case runs the script
directly. The six routes failures match stock at their panic location
and first diagnostic line. Logs are in oracle/exact-static-web.txt and
oracle/exact-web-routes-check.txt.

All 46 failing web cases also failed on stock. The normalized diagnostics
matched in 45. The last, seeded_text_geometry, hit the same 60-second
Bun hook timeout with different build messages and timing. See
oracle/control-comparison.json and oracle/stock-controls-7.txt.
These failures still count against integration.

## Remaining work

Rung 3 remains blocked. See BLOCKERS.md for the Rust owners of compression,
host threading, file payloads, staged receipts, image state, diagnostics,
typed delivery decoding, URL validation and build planning. The next
integration pass needs live handles from the build and receipt owners,
a matching Brotli implementation, and a permitted browser test host.
The full suites also need the upstream failures resolved or explained.
The reference files, upstream budgets and ignored tests are unchanged.

## First complete suite run

At compiler 91ed8193 the unmodified web targets recorded 1035 passes,
48 failures and 250 ignores across 87 test binaries. The doc-test step
could not find several compiled dependencies. The routes dependent recorded
85 passes, 6 failures and 21 ignores. Both runs reached K and returned
101. See oracle/91ed/evidence.json. The current run above adds the K
publication index and retains the earlier evidence separately.

## Measurements and checks

The optimized HTML attachment section took 4.29 times Rust's elapsed
time at the paired median. The integrated three-file publication ratio
was 1.02 on unoptimized Rust with release K, with a wide spread. See
research.md for controls and uncertainty. Median process RSS was
3,047,424 bytes for K and 2,949,120 for Rust on attachment. The mixed
publication used 14,516,224 bytes and Rust used 16,367,616. The optimized
attachment regression rules out adoption.

The repository gate timed out after 60 seconds. All components passed
separately, including 22 cap tests and 2,233 checked references.
