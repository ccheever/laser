# Loop checks

This is a partial port. The pin has no dependent. The full loop driver
also stops at duplicate rows for inventory in the lead and group ledgers.

| Highest rung | Files | Pinned lines |
|---|---:|---:|
| 1 | 2 | 1,157 |
| 2 | 8 | 2,011 |
| 3 or higher | 0 | 0 |
| Total | 10 | 3,168 |

One complete source (substitutes.rs, 43 lines), five partial sources,
two replayed Rust test files (conflicts and file_cache) and two partial
test files. The line counts describe whole Rust files at their highest
evidence rung. They do not measure how much Rust has been replaced.

## Evidence

* 481 Rust vectors across 64 batches including private state tests in O3,
  ASan/UBSan, Pilot and the Node Wasm probe. The public Wasm entry points
  separately matched the 481 vectors. Native and Wasm Lean each approved
  652 sites and retained 379 runtime checks. An independent build without
  the Rust tree produced a byte-identical native archive.
* One million deterministic native comparisons and two native capacity
  boundaries passed. All 40 sampled mutations across ten implementations
  were refused after strengthening the replay. Sampling leaves gaps.
* Seven-group graph probe passed for 89 records, 503 fields, seven
  round trips, three test arms and Node. Each release target has 7,022
  approvals and 6,541 runtime checks. The combined Wasm also matched all
  481 checks cases. Use bash check.sh joined for this isolated probe.
* On the 59 assigned originals, pristine Rust passed 58 in the first
  run. Its thread limit fixture passed unchanged in isolation in 36.78s.
  The earlier adapter passed 59. The expanded adapter passed 58. Its
  low file limit fixture passed unchanged by itself in 95.47s. The first
  comparison failed on that extra failing name. Both outputs remain in
  evidence.json. The contract passed, 32 bypasses broke it and six
  bypasses broke targeted originals. This does not cover all exact-loop
  tests or establish integration through a real dependent.
* Seven paired runtime scanner samples, 10,000 calls of 128 lines each,
  yielded median 95.52 ms Rust and 71.94 ms K. Both median peak process
  RSS readings were 12,616 KiB. No end-to-end performance claim.
* npm run check timed out. All four component checks passed individually,
  including 22 cap tests. See BLOCKERS.md for exact results and friction.

The commands were exercised in stages, with separate indexed stock and
adapter trees. The group driver runs these stages sequentially. The local
indexed fixtures use a synthetic main and HEAD at the same pinned tree
because the supplied archive omitted Git metadata. The Rust test files
are unchanged. Original failures are retained regardless of retries.

## Remaining work

The Rust overlay still holds configurable and some built-in regex rules,
TOML and JSON codecs, report values, package and input walks, the
declaration cache and identity rendering, file listing and removal,
formatter workers and commands, generators, git and revision coordination.
The joined calls to trace and replay are unavailable on this integration
branch. See README.md and coverage.csv for boundaries per file. The lead
needs to reconcile the ledgers. No compiler change requested.

The repeat runs use the already-linked executables and original 59 names
with --exact --include-ignored --test-threads=1. No fixture limits changed.
The stock repeat passed 58/59. Its only failure was the low file limit
case as on the first expanded adapter run.
The adapter repeat passed 57/59 and failed both resource fixtures. In
the other two isolated runs the adapter thread test passed in 65.50s
and the stock descriptor test failed in 123.51s. Both full comparisons
therefore fail on a name unique to the adapter in the respective run.
The combined group probe and all fixed replays are independent of these
failures. No new failures occurred outside the two formatter fixtures.

The final separate checks reported seven budget categories, 22/22 caps
tests, issue format OK and 2,475 references checked in 337 LLP docs with
zero errors or unchecked references. The aggregate deadline failure remains.
