# Static web modules port

Experimental branch lane/web-g-modules. Keep shipping Rust. No integrated
pass or speed parity. See coverage.csv for the ten assigned paths and
README.md for the ownership boundary.

| Highest rung | Files | Rust lines | Meaning |
|---|---:|---:|---|
| 0 | 3 | 525 | Partial tests with upstream or engine inputs |
| 1 | 2 | 409 | Preview and both linked local tests |
| 2 | 5 | 1,847 | Complete message compiler and four partial source rows |
| 3 or 4 | 0 | 0 | No integrated pass or audit |
| Total | 10 | 2,781 | 2,057 source and 724 test lines |

A partial file's rung describes the compared operations in its notes.
Only world_message.rs, 109 Rust lines, is complete. The 199-line
local_tests.rs is replayed. The other test rows are partial.

## Evidence

K 91ed8193, Rust fa6a2bcc and rustc 1.100.1. Full pins and measured
counts are in evidence.json. Tests stay in Rust. The forwarding build
copies production files to scratch, redirects the modules declaration
and compares test sources with the pin. The original Rust tree and
frozen web types are unchanged.

- Native release and wasm32 release with Lean each approved 1,876
  sites and retained 1,194 dynamic checks.
- All 180 replay tests passed separately on native O3, ASan/UBSan,
  Pilot and wasm32. That is 164 Rust vectors and 16 private cases.
  The suite refused the wiring control, 19 directed Wasm changes and
  12 kmutate edits, one per implementation file. Sampling
  leaves untested faults. See mutation-results.tsv.
- The additional comparison in oracle/origins.tsv failed on six
  of eight inputs. Four normalized domains were refused. Two invalid
  encoded labels were admitted. Keep the existing preview reader.
- Seven optimized pairs of 2,000 pagehide calls gave a median K/Rust
  elapsed ratio of 4.37 and a range of 4.32 to 8.61. Requested heap
  bytes per batch were 4,648,000 for K with adapter and 9,428,000
  for Rust. See baseline.csv for raw times and repeated Rust controls.
  Integrated timings, peak memory and performance parity remain open.

## Rust suites

The complete earlier web run at 843023ce7 included 87 test binaries
and one doctest target. It passed 1,041, failed 43 and ignored 250.
Twenty-three targets failed. Two fixtures invoked a nested libtest.
Count only the last summary per target. See full-integration.json
and oracle/full-linked-failures.txt. This run predates the expanded
adapter. Do not attribute the other 41 failures to stock Rust without
a matched control. Some fixtures need the absent playwright-core.
The lane forbids installing it.

The expanded adapter ran the original library, pinned_modules, products
and static_data_pages including support/app_imports.rs. The stock and
linked runs agreed by test name and status. Each passed 478, failed two
and ignored 117. The library passed 455 with 117 ignored, pinned_modules
passed two and static_data_pages passed 13. Products passed eight and
failed products_documents_are_snapshots_without_script and
seeded_products_zero_ceiling at products.rs line 152. Both builds measured
300 Brotli bytes against a 294-byte ceiling. The two unmodified local
cases passed. Traces include seven local bundles, eight world bundles,
four send calls and 21 package calls. See integration.json and
oracle/linked-failures.txt. This expanded adapter has no full-crate pass.

The earlier linked dependent passed 86, failed five and ignored 21.
Its first stock control passed 84, failed seven and ignored 21.
Two additional errors at routes/check.rs lines 696 and 945 were writes
to the missing workspace target directory. See the initial diagnostics
in oracle/stock-no-target-failures.txt. A scratch stock copy with an
empty target directory provides the matched comparison.
The expanded adapter and the matched stock control agreed on all 112
dependent test statuses. Both passed 86, failed five and ignored 21.
The two output files appeared under the scratch workspace target.
Two awaited cases lack the same region record. The other failures cover
a release split byte delta, a keyboard seed and the route source line
ceiling. See oracle/dependent-failures.txt and
oracle/stock-dependent-failures.txt. Integrated checks exit nonzero.

The default check stages those tests in scratch. These results were
collected in stages, with the earlier full suite and the more recent
selected comparison stored separately. Raw logs are under scratch.
Obsolete test executables and the private linked build cache were
removed to free space after the tests finished.

## Repository checks

The repository command npm run check timed out. The capacity tests,
issue check and LLP check reported ETIMEDOUT and the runner reported
`4 check(s) failed in 60.05s.` All four independent reruns passed.
Seven categories were within budget, 22 of 22 cap tests passed, issue
format passed and ref-check validated 2,089 references in 310 LLP
documents with zero errors or unchecked references. Raw driver logs
are in the lane scratch directory.

## Remaining boundaries

- modules.rs needs the Contract package resolver, source maps, traversal
  requests and an owner for the final plan facts. modules/local.rs still
  depends on schema metadata, tool discovery, esbuild and Oxc graph
  extraction, and a Rust-generated API object.
- preview.rs needs Unicode domain mapping and validation plus diagnostic
  ranges. The K ASCII grammar alone is inadequate.
- world.rs consumes Rust route, analysis and expression facts. The
  enclosing census and plan still receive Rust maps. world_bundle.rs
  depends on directory handles, constant extraction and exact malformed
  bridge diagnostics. The K request checks cover one outstanding file.
- pinned_modules.rs has an unsupported-package refusal before module
  setup. app_imports.rs includes rejected imports outside this group.
  products.rs contains an engine-only case and two stock size failures.
  The crate and dependent gates block rung 3 across all rows.
- The lane prohibits independent reviewers. Astra 6.3, Fable and Neon
  remain open. No substitute review, adoption, remote publication or
  compiler change. The study is in research.md. The lane BLOCKERS.md
  includes the reduced Lean reproducer and the working alternative.
