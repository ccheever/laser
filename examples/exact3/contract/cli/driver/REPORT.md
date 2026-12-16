# Contract CLI driver handoff

Partial port on lane/contract-cli-g-driver. The scope is eight files
and 2,982 Rust lines at fa6a2bcc. The native and Wasm libraries build
with the pinned K compiler 3214567e. No source file is complete.

| Highest evidence | Files | Rust lines | Scope |
|---|---:|---:|---|
| Rung 0 | 5 | 1,237 | Four tests with varying driver exposure and one collection-only file |
| Rung 1 | 0 | 0 | |
| Rung 2 | 3 | 1,745 | Partial lib.rs, properties.rs and testing.rs |
| Rung 3 | 0 | 0 | The full suite fails and still calls Rust providers |
| Rung 4 | 0 | 0 | Reserved for review |

The line counts identify the rows of origin. They do not measure
translated code. The 734 implementation lines in eleven K files own
dispatch and refusal decisions, warning and diagnostic rendering,
launch selection, property and snapshot sequencing, six fact families,
trap parsing and resource publication rules. coverage.csv gives the
path mapping. README.md gives the interface and retained ownership.

## Reproduction

Run ./check.sh with the pinned tools and RUST_TREE. It builds both
targets under Lean, compares Rust vectors with K, checks mutation
records and compares two scratch suite runs. The comparison can pass
when both raw suite exits are 101. The script also runs the ignored
profile separately. Use ./check.sh bench for the timing baseline.
See research.md for raw samples, the initial misses and the scope of
the controls. evidence.json contains the run commands, counts, failed
names, target exits and output excerpts. The scratch logs are in
CARGO_TARGET_DIR/driver.

## Rust work that moved into K

No coverage row advanced. Six files remain partial, one test file is
replayed and one is untouched. Each row is held at its previous rung.

* lib.rs now derives read and lowering history from a single producer
  reply. K ranks the packed warning text and stores the stable order
  in the shared arena, including the web publication path.
* properties.rs now decodes launch metadata into a typed arena once
  per file. K selects indices across all tests and handles a failed
  canonicalization without a second adapter call to repair history.
* testing.rs now classifies a whole producer batch, collects the
  retained rows in the shared diagnostic arena and emits warning
  order, conversion tags and the first refusal in one call.

## Checks

* 60 fixed Rust vectors and 88 tests on each of native O3, native
  ASan and UBSan, Pilot and Wasm. The adapted Rust producer
  reproduced all 60 rows, including plan digests.
* Both libraries recorded 814 approved and 480 residual Lean sites.
  The Wasm test build recorded 1,788 approved and 572 residual sites.
* 1,000,000 iterations of each native generator. They cover warnings,
  launch batches, standalone root refusals, snapshots, import errors,
  displays, resource fields and journal sites. See research.md for
  the input distributions and the separate journal oracle.
* The ten sweeps refused 394/400 changes. The five warning and one
  compile equivalences are in mutation-survivors.tsv. Each sweep
  records the pin and a digest. The step declaration is included
  with the properties implementation.
* The controls detected 36/36 changed returns and 39/39 original-body
  substitutions. They establish that the tested calls affect the
  results. Unchanged Rust providers remain outside these controls.
* Seven pairs of 100,000 web_only_line calls had median elapsed
  times of 10.58 ms for Rust and 16.03 ms for K. The paired peak RSS
  was 1,785,856 bytes. Only warning formatting was timed here.

## Remaining work by file

| Rust path under contract/cli | Result and dependency |
|---|---|
| src/lib.rs | The graph, CLI analysis, target and edit producers lack callable implementations. Lowering, graph lifecycle, manifests, JSON with fixes, source maps, session state and publication still use Rust. The bake group lacks cli_boot and cli_compute_layout. |
| src/properties.rs | Needs complete syntax and expansion, graph load and source resolution. The K analyzer accepts its own document format. Actual foreign declarations and checks remain Rust in this join. |
| src/testing.rs | Requires the full parser, params, vars, string, type, analysis, lowering and layout passes. Rust holds the plan and diagnostic objects. |
| tests/account_work.rs | Three Rust passes. Its sole compiler entry is the analysis group's missing collection mapper. Untouched. |
| tests/compile_cost.rs | Both builds exceed the notes app ceiling. The counter self-test passes independently of K. |
| tests/growth.rs | Nine pass. Some exercise the parser or clock analyzer directly. |
| tests/it/properties.rs | Ten pass. Command and direct analysis paths still rely on Rust. |
| tests/plan_bytes.rs | Four replayed through K driver selection. Plan production, omission maps, encoding and digest remain Rust. |

The next join needs the loaded graph and checked plan with independent
diagnostic and warning stores. An empty refusal must remain distinct
from a successful plan. NOTES.md describes the exact shared operation.

See BLOCKERS.md and repro/ for one minimal missing call per row and
the number of affected lines. All eight dependency probes reproduced
LSR0102 against the final join. A separate Wasm probe reproduced
the public arena export restriction. The driver uses slice exports.
Aggregate host loans must fit the u32 ABI. A conversion or allocation
failure at that boundary is still a limitation.

## Suite outcome

| Build | Contract passed | Failed | Ignored | Dependent passed | Exit |
|---|---:|---:|---:|---:|---:|
| stock | 1,792 | 84 | 1 | 19 | 101 |
| adapter | 1,792 | 84 | 1 | 19 | 101 |

Both runs aborted in the it target with a stack overflow. Neither
completed the entire integration suite. Both passed all 19
exact-agent-mcp cases and the separate profile_duo test.

The final ./check.sh comparison passed with the same failed test
names and targets. Both underlying suites exited 101.

The notes fixture reported the following instruction counts.

    stock    apps/notes/app.contract: 33927804 instructions exceed 33762858; reduce compile work
    adapter  apps/notes/app.contract: 33776036 instructions exceed 33762858; reduce compile work

The earlier baseline had one extra adapted compile_cost failure.
The property run had a stock-only rollback failure. Both are recorded
in research.md. Failed target names, test names, and available excerpts
are in evidence.json. The earlier exact-session-verify attempt hit
`path must be shorter than SUN_LEN` in the scratch tree.

npm run check passed, including 22 cap regression tests, issue
format and LLP reference checks. All eight row counts match the pin.
Changes in the Laser checkout are confined to the driver group.
