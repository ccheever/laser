# Apple tool packages

Experimental port at Exact3 fa6a2bcc and Laser 335a4d45. Keep shipping
Rust. No crate-wide rung 3. No review or adoption claim.

| Rung | Files | Rust lines |
| --- | ---: | ---: |
| 2 | 10 | 3,242 |
| 1 | 2 | 850 |
| 0, 3 or 4 | 0 | 0 |
| Total | 12 | 4,092 |

Three complete sources (calls, routes, views), one replayed test file
(registration_tests) and eight partial files. See coverage.csv for
the ownership of each row. The line counts are the sizes of the
assigned Rust files, including the portions still in Rust.

## Checks

* ./check.sh passed. Native optimized, ASan with UBSan, Pilot and Wasm
  each passed 357 Rust comparisons and seven private checks. Lean
  approved 1,301 sites in the production archive, leaving 798 runtime
  checks. The symbols and packages join had 1,843 and 1,093. The
  Wasm test module had 5,878 and 865.
* All 38 deliberate faults failed. The current 75 sampled changes
  across 18 implementation files include 71 refusals, two equivalent
  changes and two timeouts. No credit for timeouts. See research.md
  for surviving faults caught on rerun.
* The linked overlay preserved eight test files or modules and
  checked 27 forwarding names. It passed 16 original tool cases
  (8 ordinary unit, 5 Swift, 2 native views, 1 native input link),
  two extra signed package fixture probes and 128 active exact-macos
  tests. The latter suite ignored 77. These are 146 passes total.
* The 267-source six-group release joined with 9,581 approved and
  5,761 residual sites. The full 328-source build failed on duplicate
  plan and TOML declarations. See NOTES.md and joined-failure.json.
* npm run check exceeded its 60-second deadline on three attempts.
  Its components passed separately. Seven budget categories, all
  22 caps tests, issue format and 328 LLP documents with 2,233
  references passed. See gate.json.
* ./check.sh bench measured the pump writer only. The median
  K/Rust ratio was 2.44 against reserved Rust (95% interval 2.05–2.91)
  and 1.10 against shipping Rust (0.98–1.28). Peak output capacities
  were 2,048 bytes for K and reserved Rust and 2,422 for shipping
  Rust. No integrated parity result.

## Outstanding

Both the Rust probe binary and the linked test binary fail the
unchanged budget assertion with “Swift has 23066 lines, ceiling
23000; reduce its source”. The wider unit run reported 425 passed, one failed and 43 ignored.
That total includes the two probes and overlaps the scoped suite.
The one filtered case targets PID 1. Additional product checks
are in progress.

Nine native view tests operate on the default CoreSimulator device
set outside the lane. Their UI assertions remain unverified. The two
fixture probes use an ad hoc signed bundle with a minimal executable.
They cannot establish actual app behavior.

Rust retains entry into local resolution, live plan and schema
checks, grants, receipt and command metadata, SwiftPM and resource
copying, plist and image inspection and staging, and process
lifetimes for host compilation and signing. The build still needs
owners for the live package, graph, command and cancellation handles.
See the lane BLOCKERS.md and the group NOTES.md.
