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
translated code. The 615 implementation lines in ten K files own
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

## Checks

* 60 Rust vectors and 82 total replay cases on each of native O3,
  native ASan and UBSan, Pilot and Wasm. The adapted Rust producer
  reproduced all 60 rows, including plan digests.
* Both libraries recorded 759 approved and 478 residual Lean sites.
  The Wasm test build recorded 1,544 approved and 561 residual sites.
* 1,000,000 seeded native warning cases. The ten mutation sweeps
  refused 392 of 400 changes. mutation-survivors.tsv explains the five
  warning and three compile equivalences.
* The extra binding probes detected 35 of 35 individual return changes
  in one instrumented build. They do not perform the separate original
  Rust body rebuilds required to claim full bypass coverage.
* Seven paired samples of 100,000 web_only_line calls had median
  elapsed times of 10.52 ms for Rust and 16.18 ms for K. The combined
  peak RSS was 1,785,856 bytes. The sample does not measure compilation.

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

## Suite outcome

The unmodified reference and adapted library each reported 1,792
contract passes, 84 named failures and one ignored case. Both hit
`fatal runtime error: stack overflow, aborting` in the it target.
The seven failed targets were compile_cost, it, llp1248_wave1, pages,
ported, preflight and vnext. Neither run completed the full it suite.
Both passed all 19 exact-agent-mcp tests and both passed the separate
profile_duo run. No failure names were added or removed.

The final compile_cost runs reported the following errors.

    stock    apps/notes/app.contract: 33887035 instructions exceed 33762858; reduce compile work
    adapter  apps/notes/app.contract: 33878604 instructions exceed 33762858; reduce compile work

The other completed failing targets include a module declaration
refusal, a changed wire digest, ported-entry refusals, a missing file
and unsupported style and format-7 constructs. The it abort left only
the failure names for that target. See evidence.json for the exact
available output excerpts. An earlier attempt using exact-session-verify
reported `path must be shorter than SUN_LEN`. The earlier adapter's
empty-refusal panic and its repair are documented in research.md.

The final ./check.sh comparison exited 0. npm run check passed,
including 22 cap regression tests and the issue and reference checks.
All eight row counts match the pinned Rust files. The source tree
changes are confined to the driver group.
