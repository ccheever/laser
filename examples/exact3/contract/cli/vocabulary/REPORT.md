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

## Update 6

The full pre-edit check used Laser 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039
and Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. Commit 72e66eada
records the baseline. Stock alone failed compile_cost in that pair.
The post-edit rerun used the same pins and ran in stages. Its
[evidence](evidence.json) includes both suites. See [coverage](coverage.csv)
and [the reduced callers](BLOCKERS.md) for the remaining dependencies.

- **vocab.rs tests, 1,481 lines.** Of 50 enabled cases, 46 made 267
  vocabulary calls. The other four exercise the compiler, runner,
  function roster or the contextual table. Rust also runs the separate
  help and symbols commands in the broken-pipe test. The Linux-only
  /dev/full error case did not run on this Mac. This row stays partial.
- **docs.rs, 645 lines.** This row advanced from untouched to partial.
  K now stores guide blocks in an arena of shared records and finds
  preceding Contract and Forma bodies within each section. It matched
  131 blocks from 73 documents and all seven full starter sources.
  The Rust tests still assemble the split app and need the driver,
  parser and runner for their assertions.
- **entries.rs tests, 189 lines.** Four cases made 40 vocabulary calls.
  K now searches every recipe for the five retired terms in the fifth
  case. It found ExactModule in native-views.md. Compiler admission
  and diagnostic checks still need the driver. This row stays partial.

K now orders the override map, separates standard and intrinsic calls,
emits individual steps and selects static ranges for rules, tags and
concept aliases. This removed three caches, a map reconstruction and
display-line parsing from the test adapter. No production rung changed.
A source edit to the fixture Markdown requires rechecking the ranges.

## Checks

- The joined release and Wasm builds each had 2,113 Lean approvals
  and 1,081 residual checks. The fixture build had 320 and 126.
- All 4,528 differential and boundary cases passed native optimization,
  forced-check sanitizers and Pilot. All 3,233 command vectors passed
  Wasm. Native compared stdout, stderr, merged order and exit.
- Twelve readers each passed one million generated inputs and 128
  invalid single-byte probes. Most generated command inputs stress flags.
- Tests rejected 19 deliberate K faults, 16 early adapter returns and
  two substitutions that returned the actual Rust answer. The one-sample
  kmutate runs rejected 19 of 20 changes. The surviving signedness
  change is equivalent on a zero-extended u32. The final collection
  reused Update 6 samples for 18 unchanged modules and reran card and
  the new views module.
- The original seven card and two function unit tests passed through K.
- The aggregate npm gate exceeded its 60-second budget. All seven
  budget categories passed. The other component runs passed 22 cap
  tests, issue format and 2,171 references in 328 LLP documents.
  Git's whitespace check passed.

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

The frame lookup median was 3.859 times Rust's time. Mixed lookup,
card and catalogue timings favored K in these in-process samples.
Different indexing strategies, disabled LTO and shared load leave
parity unresolved. See [the research notes](research.md) for paired
timings, uncertainty and allocation sizes. The brief excludes reviewers.
