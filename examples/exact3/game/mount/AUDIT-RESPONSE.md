# Response to the independent game/mount review

The reviewer verified the 18 coverage rows and reported three gaps.
The table keeps the same rungs. The earlier review's 5,000,031 arithmetic
comparisons were the reviewer's experiment. The checks below are local.

## G1. Link the disputed behavior to stock answers

The ordinary mount Cargo run now includes four extra unit tests in a
child of the private ledger in each disposable workspace. No original
test body changes. The stock test writes each observation to scratch.
The adapter does the same. Both the tests and the final evidence step
compare against [the stock transcript](oracle/review.txt). The projection
files only expose the buffered value and the surface query to the tests.

| Fault | Stock behavior and inputs | Test that fails after relinking |
|---|---|---|
| M1, floor instead of ceiling | Eight caps include 2 Hz, 3 Hz, 144 Hz, one billion and one more. A simulated park advances to the actual target. At 144 Hz both period and target are 6,944,445 ns. | cap_rounds_up |
| M4, replace a tie | All nine ordered pairs of NotReported, PresentSkipped and Presented. A shown time of 30 survives a later shown time of 32. An improved grade replaces a weaker grade. | duplicate_early_answer |
| M5, exclude an exact run start | The stock Ledger receives up to 140 runs. The 144 queries include the empty history, before, at and beyond starts, both sides of a page boundary and the maximum id. | surface_run_boundaries |
| M6, full one window early | The initial owner plus offers through id 128 fit. The next valid id receives Capacity. Skipping it receives Invalid. | last_window_slot |

Run `python3 -B oracle/reviewer.py DIR` with the scratch directory printed
by a successful `./check.sh`. This compiles each fault separately and
relinks the Rust tests against its static library. All four tests must
pass unchanged. Each fault must compile, fail its own test and pass the
other three. A compilation error does not count as detection.

### A1 and A2. Output-equivalent substitutions

The public limits driver now calls every one of the 15 forecast operation
numbers. The instrumented generated bindings mark the completed operations
after a successful K return. The driver uses its own marker directory,
so an unrelated test cannot cover a missing call.

The full check also builds a second adapter in scratch. It substitutes
Rust saturating addition in wall_time and a Rust reply query in poll_by.
Its public transcript must still match the stock bytes. The binding audit
must report exactly the missing gm_wall call. A second assertion must
report exactly operation 0 missing, even though gm_forecast still returned
for 14 other operations. The original gm_step bypass and the individual
binding controls are separate checks.

## G2. Remove transport-only refusals

* K requests at most 64 replies at a time. The adapter lends five words
  per reply and retains the original batch for callbacks. K keeps a u64
  base and total. It finishes classification across all pages before the
  fault scan and finishes that scan before delivery. Global preference
  retains the first equally good answer across pages.
* K directs every append and binary search of the surface history. A
  request for a midpoint halves a large interval. At most 64 remaining
  run pairs enter the local partition-point search. The fallback surface
  travels with the lower bound. Clearing the count on retirement excludes
  stale history from the next generation.
* The reference GPU index is the command position modulo 2^32. K computes
  that value before adding its one-based presence tag. The command count
  itself stays wide. The submission serial still signals exhaustion.

The old driver failed the new high-index test. The portable suite now
checks the old word-count limits, a position beyond 2^32, page restarts,
receipt ties, command fault positions and the final one-row loan. These
tests simulate the large offsets without allocating billions of objects.
The real Rust history comparison uses up to 140 pairs.

I also ran `python3 -B oracle/pages.py DIR` on the release ABI. It adds
one test to a private drive harness. For each of 63, 64, 65, 127, 128,
129 and 257 replies, a fault or commit and a shown time occupy opposite
ends in both orders, separated by uniquely identified readbacks. All 28
stock and adapter transcripts matched, including readback order and input
measurements. This supplemental test is separate from the original drive
cases and the default check.

## G3. Avoid the unrelated desktop registry requirement

The failed review machine lacked x11rb in its Cargo index. The scratch
headless workspace now drops the unused native host's desktop edges and
Greybox's desktop development edge. The scratch lock keeps the original
versions and checksums, pruning unreachable packages and the optional
features enabled only by those edges. Cargo validates it with
`--locked --offline`. The shipping manifests and lock remain untouched.

I compared the active mount and hosted dependency trees including
features before and after the change. All 140 lines matched after
normalizing the scratch prefix. The Cargo registry trace made no x11rb
or winit lookup. The remaining packages must still be cached. No network
fallback is part of the check.

## Remaining scope

The clock uses thread parking. Its import now lives in forecast.rs.
Evidence records the local compiler binary digest, host, compiler commit
and rustc output. Rebuilding a compiler on another machine may change
the binary digest.

There is no vendored base snapshot. I compared all local host and device
copies with the merged tree and refreshed the device wire source.
The only partial row is tests/mutations.rs. Its holder case runs
explicitly. Its ignored production test asks a Python script to replace
62 exact text fragments in the former Rust implementation. Those
fragments do not exist in K. All 55 distinct named acceptance cases
still run. Neither the K sweep nor the four relinks claim to replay
that source-rewriting script.

## Recheck

The full archive passed with 127 mount tests on each side (123 original
and four review cases), 37 hosted tests, the holder case, 118 contact
tests and 31,536 matching callbacks. The 112 portable cases passed on
all targets, including in a separate run with RUST_TREE unset. The K
sweep refused 380 of 385 edits. Five equivalent changes survived and no
trial timed out. The [evidence](evidence.json) records the tool versions,
calls, operations, transcripts and counts. The hosted limitation and the
partial source-mutation test still apply.
