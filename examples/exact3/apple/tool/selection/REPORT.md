# Apple tool selection

The selection group owns eleven pinned Rust files. The three production
files were already complete at rung 2. This pass moved image-symbol
accumulation across windows and ordered vector ID publication into K.
Three internal consumers now use that vector directly. Rust provides
the public set type, static string addresses, an open predicate and
the requested host operations. The dictionary executes on every call.
No coverage row changed rung. See [ownership.md](ownership.md).

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0, untouched tests | 2 | 1,799 |
| 1 | 0 | 0 |
| 2, complete production | 3 | 1,786 |
| 2, replayed tests | 6 | 1,050 |
| 3 or 4 | 0 | 0 |
| Total | 11 | 4,635 |

Rung 2 covers 9 files and 2,836 lines. The production order contains
51 local K files with 3,904 physical lines. The totals exclude host
scaffolding, vendored code, adapter lines and the oracle.

## Pre-change control

The fresh baseline on compiler 3214567e compared the same 4,988 Rust
records and passed 4,994 tests per native arm and in Wasm. It rejected
all 111 early exits. Both library runs passed 423 and failed the same
Swift source limit. The Mac dependent passed 128 on stock and 127
on the linked build. The latter failed the AppKit resting-offset
assertion again in a full independent invocation. The differential
gate rejected that mismatch. The earlier control failed on the stock
side. Both receipts are preserved alongside the first port history.

## Current check

The full `./check.sh` run on compiler 3214567e and Exact3 fa6a2bcc
ended with a dependent outcome mismatch. The recorded failure is
retained in [evidence.json](evidence.json). A second, separately
recorded pair passed all 128 active dependent tests on both builds
with identical names and outcomes. See [oracle/paired.json](oracle/paired.json).

* All 4,988 fresh Rust records matched byte for byte. With six
  private tests, 4,994 checks passed per native arm and in Wasm.
  Two additional handoff cases passed per native arm and in Wasm.
  Both host boundary cases passed on the three native arms.
* Lean approved 6,197 sites with 3,987 residual in the release
  library. The Wasm test build had 93,917 approved and 28,421
  residual. All ten base inputs matched snapshot 007 byte for byte.
* One million cases each covered typed plans, link plans, registries,
  role queries, composed roster replies, worker stderr and numeric
  scale inputs. The predicates agreed on 250,624 unit scales. The
  image differential checked 5,107,275 successive page results.
* Five byte readers each matched one million Rust comparisons,
  including 31,250 accepted cases per reader. Additional checks
  covered 2,197 roster perturbations, 4,608 link row sets, six SVG
  limits and four loan tests including three real symbol splits.
* The new handoff sweep rejected 39 of 40 faults. There were 32
  value failures and seven compiler refusals. One larger private
  array is equivalent. The previous 50-file sample, nine query
  faults and 186 drawing faults were retained with their pin and
  input hashes. The original 50 included 49 value refusals and
  one build refusal, with an additional compilable glyph fault
  rejected. These overlapping checks are separate from an exhaustive
  sweep. The current archive passed the original native comparison.
* The probe traced 67,790 calls across 111 selection bindings and
  one direct dictionary binding. All 112 skips and all 112 observed
  Rust answer substitutions were detected. Each altered response
  produced a different record. The per-entry processes used one
  instrumented binary. The four selection exports used internally
  by K are listed in the receipt.

## Original test outcomes

All eight assigned test sources retained their hashes. Both builds
passed the same 73 active filtered tests, with six ignored. The clock
binary ignored three tests. The explicitly enabled ignored suspension
case failed identically on four missing registrations. Each Apple
library run passed 423 cases and failed the same Swift source ceiling,
with 43 ignored and the PID 1 case excluded. The first Mac pair
passed 128 on Rust and 127 with K linked, with 77 ignored on each.
The only difference was the AppKit resting-offset assertion. The
second pair passed 128 with 77 ignored on each. No test was changed
or removed to resolve that discrepancy.

## Measurement and limits

The optimized image_roots benchmark ran 21 alternating pairs, each
with 20,000 queries. Median Rust time was 1,124,833 ns and median K
time including the adapter was 4,069,916 ns. The median paired
increase was 193.51%. Allocation calls and bytes on the host went
from 15,000 and 1,280,000 to 10,000 and 720,000. This measures
allocation traffic, without a peak memory estimate. Shared host
timings varied widely. See [the raw samples](oracle/pairs.csv).

The unmodified repository gate passed in 51.28 seconds after two
reference-scan timeouts. The final repository check passed in 39.01
seconds with 0 errors and 0 unchecked references.

Rung 3 remains blocked by the stock Swift ceiling and the excluded
signal case. The explicitly enabled suspension assertion also fails
on both builds. The remaining whole-file checks require release
archive observations, a Linux linker and simulator execution.
[BLOCKERS.md](BLOCKERS.md) describes the host boundaries and
[repro](repro/) contains the two minimal K cases.
