# Vocabulary group report

Keep shipping Rust. K passed the differential checks. The integration
gate exited 1 and both Cargo runs returned 101. This group has no
rung 3 or independent review claim.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 2 | 6 | 2,579 | Complete production sources |
| 1 | 0 | 0 | |
| 0 | 3 | 2,315 | Partial Rust test replay |
| 3 or 4 | 0 | 0 | |
| Total | 9 | 4,894 | This group only |

## Shared compiler calls

Laser 3214567e49a7c269f30b969994aa3e2fde1541a2 and Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f were used for this run.
See [the evidence](evidence.json), [coverage](coverage.csv) and
[the producer requests](NOTES.md). No test row was raised.

K now selects text, path, path with supplied source and warned path
calls. It resumes the shared call after each requested producer, keeps
the first or all errors, suppresses warnings after syntax refusals,
sorts other warnings by rank and returns the published diagnostic
prefix. The adapter still relies on Rust to supply real producer
state. All three test rows stay partial.

- **vocab.rs tests, 1,481 lines.** Of 50 enabled cases, 46 made 267
  vocabulary calls. The other four exercise the compiler, runner,
  function roster or the contextual table. Rust also runs the separate
  help and symbols commands in the broken-pipe test. The Linux-only
  /dev/full error case did not run on this Mac. This row stays partial.
- **docs.rs, 645 lines.** K stores guide blocks in an arena of shared
  records and finds preceding Contract and Forma bodies within each section. It matched
  131 blocks from 73 documents and all seven full starter sources.
  The Rust tests still assemble the split app and need path lowering,
  the parser and the runner for their assertions.
- **entries.rs tests, 189 lines.** Four cases made 40 vocabulary calls.
  K searches every recipe for the five retired terms in the fifth
  case. It found ExactModule in native-views.md. Compiler admission
  and diagnostic checks still need Rust producers. This row stays partial.

K orders the override map, separates standard and intrinsic calls,
emits individual steps and selects static ranges for rules, tags and
concept aliases. This removed three caches, a map reconstruction and
display-line parsing from the test adapter. No production rung changed.
A source edit to the fixture Markdown requires rechecking the ranges.

## Checks

- The joined release and Wasm builds each had 2,114 Lean approvals
  and 1,079 residual checks. The fixture build had 321 and 125.
  The separate compiler-call builds each had 57 and 41.
- All 4,656 differential, boundary and pending producer cases passed
  native optimization, forced-check sanitizers and Pilot. All 3,233 command vectors passed
  Wasm along with 96 compiler vectors at full and short capacities.
  Of the 4,656 tests, 125 cover the new protocol and three exercise
  the pending producer examples. Native compared stdout, stderr,
  merged order and exit.
- Twelve readers each passed one million generated inputs and 128
  invalid single-byte probes. Most generated command inputs stress flags.
  One million structured producer replies matched a separate Rust
  model of the protocol. This measures dispatch without compilation.
- Tests rejected 23 deliberate K faults, 16 early adapter returns and
  two substitutions that returned the actual Rust answer. The one-sample
  kmutate runs rejected 20 of 21 changes. The surviving signedness
  change is equivalent on a zero-extended u32. The final collection
  kept the pinned samples for 20 unchanged modules and ran kmutate
  on compile.lsrk. See oracle/previous-mutations.json for the hashes.
- The original seven card and two function unit tests passed through K.
- The aggregate npm gate exceeded its 60-second budget. All seven
  budget categories passed. The other component runs passed 22 cap
  tests, issue format and 2,288 references in 337 LLP documents.
  Git's whitespace check passed.

## Compiler replay

In the isolated pass, 15 original cases called the shared compiler
entry 203 times. The observer compared each result with the original
Rust call on the same input. Every encoded plan, serialized map, full
error and ordered warning matched. The calls made 807 K turns.

| Rust test file | Calls | Refusals | Warnings |
|---|---:|---:|---:|
| vocab.rs | 53 | 7 | 0 |
| docs.rs | 114 | 0 | 47 |
| vocab/entries.rs | 36 | 10 | 0 |

A separate scratch target compared another 55 calls. It covered 48
contextual examples and one notification example behind failing stock
assertions, plus six path cases including a missing file, mapped
successes and malformed input. The original failures remain visible.
The isolated replay rejected nine injected faults. Each file caught
a skipped call, a stock answer substituted for K and a changed
diagnostic ID. The per-case counts in oracle/turn-inputs.json also
guard against a skipped iteration within a loop.

## Post-edit integration

The full runs use a disposable workspace. They include exact-agent-mcp.
After the stack overflow in stack_depth::deep_whens_fit_a_small_stack,
the harness runs the assigned tests separately and bisects unfinished
cases. The main and focused results overlap.

| Check | Stock Rust | Rust tests through K |
|---|---|---|
| Contract cases reported directly by Cargo | 1,794 passed, 82 failed, 1 ignored | 1,794 passed, 82 failed, 1 ignored |
| Main integration binary with recovered cases | 1,819 passed, 107 failed, 1 ignored, 1 abort | 1,819 passed, 107 failed, 1 ignored, 1 abort |
| Focused vocabulary and documentation | 55 passed, 6 failed | 55 passed, 6 failed |
| exact-agent-mcp | 19 passed | 19 passed |

Both sides captured 307 calls with 278 distinct vocabulary argument
lists. Each test's calls and outcome matched. Both runs failed
compile_cost, it, llp1248_wave1, pages, ported and vnext. No failure
was unique to either run. The six assigned failures concern outline-width,
the contextual attribute inventory, ExactModule, toast placement,
the negative min hint and the size of the send answer. All six docs
tests passed with the surrounding Rust producers. No reference
assertion, fixture or threshold was changed.

The frame lookup median was 3.831 times Rust's time. The median ratios
for card, mixed lookup and catalogue were 0.177, 0.093 and 0.677.
The catalogue's 95% bootstrap interval included a slowdown.
Different indexing strategies, disabled LTO and shared load leave
parity unresolved. See [the research notes](research.md) for paired
timings, uncertainty and allocation sizes. The brief excludes reviewers.
