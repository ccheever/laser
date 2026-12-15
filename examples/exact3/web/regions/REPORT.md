# Web regions handoff

Keep shipping Rust. The experimental loader is complete at rung 2.
The seven other source files still share ownership with Rust. No row
qualifies for rung 3. The lane brief excludes reviewers and remote work.
Astra 6.3, Fable and Neon were unavailable under that restriction.

| Highest rung | Paths | Rust lines | Extent |
|---|---:|---:|---|
| 2 | 8 | 3,288 | One complete loader (126 lines) and seven partial files (3,162 lines) |
| 1 | 3 | 440 | Replayed continuation, scalar and shared-document tests |
| 0 | 2 | 413 | Publication inputs replayed, browser outcomes unavailable |
| 3 or above | 0 | 0 | No adoption |
| Total | 13 | 4,141 | Counts refer to source rows, including unported parts |

## Checks

* The production library passed Lean on native and wasm32. Native
  reported 1,986 approved sites and 911 residual runtime checks.
  The release wasm32 artifact was 280,282 bytes.
* All 697 cases passed on native O3, ASan/UBSan, Pilot and wasm32.
  The deterministic suite refused 27 seeded faults. The separate
  optimized generator matched four million comparisons across four
  entry points. Stock Rust generated 104 loader vectors and 562
  private observations. All 562 matched through the final adapter.
* The 25 active region library tests passed with one ignored. Nine
  are in the three assigned active library test files. A separate
  K loader fault made the unchanged Rust hook test fail on the data
  marker, and the restored control passed. The early-return probe
  changed 23 observations and triggered two panics. It did not reach
  17 of the 42 bindings referenced by adapter code.
* The ignored loading publication passed explicitly. The 52 generated
  cold cases completed 208 builds. Of 32 additional route fixtures,
  31 published and visit-resource.contract returned a credential-field
  refusal. All 16 stock app builds succeeded.
* The six-group build verified native and wasm32. It exposed all 49
  region functions. The embed smoke test made 189 calls. The Laser
  repository checks passed, including 22 cap tests.

## Failed gates and remaining dependencies

The full earlier partial adapter run of exact-static-web returned 101
with 1,042 passed, 43 failed and 250 ignored. Its library alone passed
455 with 117 ignored. The earlier exact-session-web run returned 101
with 6 passed, 74 failed and one ignored. The sanitizer group's stock
logs contain all those failing names at this pin. Causes were not
independently matched for every failure. Failures include byte limits,
snapshots, retired source syntax, browser dependencies, hostless
comparisons and publication assertions. Separate rustdoc runs passed
after adding the K library to its dependency search and extern list.

The final exact-web-routes-check and its local stock control returned
101 with 86 passed, five failed and 21 ignored each. Two awaited-record
assertions report missing region records. The other failures concern
the release split byte delta, the keyboard seed and the tabs line
limit. An earlier run also failed two file writes. Creating target
in the private workspace fixed those. Stock and adapted authored-data
tests produced the same unexpected provenance hash.

Bun reports "Cannot find module .../node_modules/playwright-core"
from tools/browser/launch.mjs. Both active cold-entries tests failed
at line 185 in stock and adapter builds. The explicitly invoked typed
navigation test failed at regions_tests.rs line 168. No install was
permitted. The later runs checked the final adapter on scoped tests,
harvest and routes. The full web and session runs were on an earlier
checkpoint. Results come from separate invocations, not one green run.

The remaining owners are route matching and helper generation, static
page expansion and projection, immutable plan traversal and VM
settlement, active operations, controls, resource and expression
lowering, full ECMAScript closure and local-delivery analysis, census
and file publication. The K chunks parser covers a fragment. The pages
root validator cannot supply activation spans. NOTES.md requests the
needed interfaces. Keep the existing owner until these are integrated
and the browser and regression checks pass.

Loader-five took longer in K in 10 of 11 pairs. The median paired
ratio was 1.918, with second and tenth order statistics 1.148 and
2.465. K retained 377 bytes and Rust 512 for 293 bytes of output.
Peak memory and integrated performance are unresolved.

See examples/exact3/web/regions in Laser for coverage.csv, evidence.json,
integration.json, combined.json, baseline.csv, research.md and NOTES.md.
BLOCKERS.md in the lane root records compiler friction. The next step
is to integrate the missing upstream providers, then rerun the full
crate and dependent comparisons before any performance adoption decision.
