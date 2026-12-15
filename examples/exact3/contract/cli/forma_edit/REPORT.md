# Forma edit lane report

**Blocked below rung 3.** All ten assigned files are partial. The counts
describe original file sizes, not the number of lines translated.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0, assigned tests | 5 | 2,658 |
| 1 | 0 | 0 |
| 2, source modules | 5 | 2,419 |
| 3 or 4 | 0 | 0 |
| Total | 10 | 5,077 |

K owns the operation decoders, source selection, digest maps, line and
state rewrites, placement checks, parameter sections, inverses, unified
diffs and parts of history comparison and undo. README.md identifies the
remaining Rust logic and the borrowed argument layouts. No shipping
Exact3 file or test was modified.

## Verified results

* All 82 assigned tests passed in the instrumented Rust capture and with
  K linked. Nine boundary probes passed. Only 64 distinct operation
  input/result records came from the 340 calls and additional probes.
* The package run replayed 325 cases. Audit follow-up expanded this to
  339, all passing under native -O3, ASan/UBSan, Pilot and wasm32 in
  Node. The same 339 passed independently with the Rust tree unset.
  The production build has 995 approved and 551 residual Lean sites.
* One million generated line and span cases matched Rust. A separate
  million design-operation lists matched, including 680,502 refusals.
  All 20 targeted mutations and 60 sampled mutations were refused.
* The literal benchmark recorded nine pairs of 80,000 calls. Median
  Rust and K times were 7.066 and 4.217 ms, respectively. Largest
  output capacities were 32 and 80 bytes. Paired peak RSS was 2,457,600
  bytes. See oracle/baseline.txt for all samples.
* The repository's npm run check passed. The default group script
  returns 1 because the required full suites fail.

## Why the work stops here

1. The stock and linked package commands both returned 101. Both
   produced the same 1,813 named passes and 82 named failures. The
   test name and status multisets match, including 19 passing tests in
   exact-agent-mcp. The integration executable aborted with a stack
   overflow, so neither run completed every case. Failed targets were
   compile_cost, it, llp1248_wave1, pages, ported and vnext. The notes
   app exceeded the 33,762,858 instruction ceiling with 34,195,176 on
   stock and 33,933,404 on the linked run. Other failures include a shop
   module syntax error and a page plan hash mismatch. The broader Forma
   run passed 409 and failed two. The same icon and variable diagnostic
   cases failed on stock. See evidence.json for names and output.
2. The five modules are private to main.rs. The dependent imports the
   library. Assigned cases also call compilation and lowering directly.
   Their passing results cannot establish whole-case K replay or prove
   the dependent executed these modules.
3. Contract syntax supplies state recognition but lacks a complete K
   parser and formatter. Parameter sections, rows, state edits and
   history therefore still borrow Rust syntax or lowerer projections.
   Row lookups, diagnostic rendering and full history assembly remain
   open. These boundaries prevent complete claims for forma_param_lines,
   forma_rows and forma_history.
4. The CLI driver, session, forma_params, forma_server and forma_watch
   groups still have only coverage placeholders. App parameter folding,
   value-range attribution, icons, graph retention, path effects, overlay
   validation and transaction publication depend on missing producers.
   The operation and Contract modules remain partial. The group has no
   end-to-end shared-store transaction or resumable host protocol yet.

The next integration step is to replace the projections with leased
syntax and lowering rows and connect the real session and app parameter
providers. The lead also needs to resolve the cli_compare collision
described in NOTES.md. No test, stack size inside a test, or instruction
ceiling was changed to obtain a pass.
