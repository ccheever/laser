# Vocabulary group report

Keep shipping Rust. K passed the differential checks. The independent
audit confirmed the six production rows with gaps in the evidence.
See [the response](AUDIT-RESPONSE.md) for the new checks. No test file
qualifies for promotion. Each of the nine paths appears once across
the port coverage tables. Both Cargo runs exited 101. The comparison
passed with identical failures, so rung 3 remains blocked.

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
  K matched the assembly of all three marked routes. The assertions
  still require path lowering, the parser and the runner.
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

The run used the differential, mutation and integration stages. The
documentation, dependency inventory and counter checks were refreshed
separately in the same build tree. The integration collector reconciled
both full Cargo logs, the isolated invocations and the recovered tests.
The benchmark used the same release compiler.

- The joined native and Wasm release builds each had 2,114 Lean
  approvals and 1,079 residual checks. The fixture build had 337 and
  158. The separate compiler-call builds each had 57 and 41.
- All 4,748 tests passed native optimization, forced-check sanitizers
  and Pilot. These include 3,344 command and helper checks, 819 guide,
  158 frame, 144 function and card, 153 documentation, 125 protocol,
  three pending producer and two injected counter tests. Wasm matched
  all 3,301 commands and 96 compiler vectors. Native compared stdout,
  stderr, merged order and exit.
- Each of twelve readers matched one million inputs and 128 invalid
  single bytes. The command run exercised 183,709 successes and 816,291
  refusals, including 333,334 JSON and 250,000 multi-name inputs. It also
  checked 977 extra flag cases and six large inputs. A million structured
  producer replies matched the Rust protocol model.
- The tests rejected 29 deliberate K changes. All fifteen private
  adapters rejected both early returns and post-call stock answers.
  The command adapter rejected skip, direct substitution and discarding
  K's result after a real call.
- Under compiler 3214567e the 21 implementation files received 675
  kmutate trials with no timeouts. The general replay refused 657.
  A focused test refused one more with injected counters. The
  [survivor table](mutation-survivors.tsv) explains 17 equivalent edits
  and the audit's separate M10 example. No earlier compiler samples
  contributed to the counts.
- The aggregate npm gate exceeded 60 seconds twice. The seven budget
  categories passed. The separate components passed all 22 caps tests,
  issue format and 2,305 references in 337 LLP documents. Git's
  whitespace check passed. A separate release library built with
  RUST_TREE and EXACT_ROOT unset.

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
For each file, the negative controls exercise a skipped call, a
stock answer substituted for K and a changed diagnostic ID. Five
pairs of probes also check marked K publications and their replacement
with a stock result. All 19 controls produced their expected failures.
The per-case counts in oracle/turn-inputs.json guard against a skipped
iteration within a loop.

## Post-edit integration

The full runs use a disposable workspace. They include exact-agent-mcp.
The seven original card and two function unit tests passed on both arms.
The Notes compile-cost test exceeded its 33,762,858-instruction ceiling
on both arms. Stock measured 34,623,369 and the adapter 34,473,315.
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
lists. Each test's calls and outcome matched. The two suites had
identical inventories, 116 target-qualified failures each and the
same single uncompleted test. Both runs failed
compile_cost, it, llp1248_wave1, pages, ported and vnext. No failure
was unique to either run. The six assigned failures concern outline-width,
the contextual attribute inventory, ExactModule, toast placement,
the negative min hint and the size of the send answer. All six docs
tests passed with the surrounding Rust producers. No reference
assertion, fixture or threshold was changed.

The median paired K/Rust frame ratio was 3.940. The ratios for card,
mixed lookup and catalogue were 0.180, 0.050 and 0.641. Shared load,
different indexing strategies and disabled LTO leave adoption parity
unresolved. See [the research notes](research.md) for paired timings,
uncertainty, allocation sizes and the limits of the comparison.
