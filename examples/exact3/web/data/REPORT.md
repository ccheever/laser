# Web data

The nine assigned rows cover 4,861 lines. Five production files
(2,371 lines) are partial and two test files (848 lines) are replayed.
These seven rows (3,219 lines) reach rung 1. Two test files (1,642 lines) remain
uncredited at rung 0. No whole file reaches rung 2, 3 or 4. Narrower
differentials are recorded in evidence.json. The port is experimental.

* Native64 and wasm32 release builds passed Lean with 2,273 approved
  and 1,240 residual sites per target across sanitize, facts and data.
  The integrated adapter and benchmark use the build before the lead
  added long-list hints, with 1,957 approved and 1,030 residual sites.
  Both assemblies use compiler 91ed8193.
* All 197 cases passed on native-o3, ASan and UBSan, Pilot and Node
  wasm32. The three private Rust harvests yielded 11 plan, 92 ESM and
  27 argument cases. Count contributed 46 more. The remaining 21
  exercise private behavior and malformed inputs.
* The list-limit diagnostic matched the original Rust writer on all
  432 comparisons. These run directly against the linked native ABI.
* Two million generated Count cases matched. Four deliberate faults
  were rejected. The separate audit rejected 94 of 96 sampled changes.
  Both unchanged outcomes are explained in mutation-survivors.tsv.
* The seven exact-web-bake dependent tests passed. Three Caltrain
  tests, three browser exports, four optional Rust evaluator fixtures
  and one authored-data fixture passed. These fixtures export documents
  without executing a browser. The 12 publication tests all passed
  with recorded K routes or Count calls, including both source-free
  controls. These cases overlap the app-data filter and exports.
* The regular app-data filter passed 13 and failed one. Authored data
  passed 12 and failed two. The three failing inputs also fail in the
  untouched Rust reference. Output is in oracle/failures.
* The library passed 451, failed four and ignored 117. All four
  failures report missing esbuild. The app-data filter overlaps the
  library count. The single doc test passed.

The Count workload ran 30,000 calls per sample on 512 ASCII bytes.
Across seven pairs the median was 8.95 ms for Rust and 45.12 ms for K.
Both recorded 26,440 KiB peak process RSS. See baseline.json.

## Blockers

The application-data files still rely on Rust for settlement and
PlanBuilder, a settled Plan and cached facts, value conformance,
and active, lowering, mutation and resource projections. The carrier
needs an OXC parser and lexical semantics, import resolution and a local
TypeScript build provider. Evaluator and checker work needs plan and
diagnostic codecs, declaration collection, toolchain, process and
publication owners. See README.md and research.md for the exact boundary.

The pinned esbuild and tsc tools are unavailable. Bun cannot resolve
rolldown/parseAst. The original and linked provenance hashes agree but
differ from the fixture. The original files and expected hashes stay
unchanged. Live-reply rejection in app_data_tests and the dataset
formatter and manifest cases in authored_data bypass the K entry points.

## Wider checks

Eight batches of additional web integration tests on the older adapter
and compiler 9d7587d8 completed 32 targets. They passed 205 tests,
failed 22 and ignored 41. These counts overlap the home filter.
The ninth batch stopped during the mechanism matrix after the adapter
and compiler changed. The remaining 53 targets lack complete results.
The broader failures include offline socket restrictions, browser and
JavaScript runtime issues, source anchors, drawing diagnostics, publication
hashes, size ceilings, list declarations and script parsing. They have
no matching reference run. Logs are in oracle/failures. The full check
remains red.

## Repository check

The combined npm run check timed out at 60 seconds. All four commands
passed separately. The cap scan covered seven categories, all 22 cap
tests passed, issues passed and ref-check found zero errors or unchecked
references across 310 documents and 2,089 references. See
oracle/failures/gate-after-merge.txt and oracle/gate-parts.txt. Earlier
timeouts are in oracle/failures/gate-timeout.txt and gate-91.txt.
