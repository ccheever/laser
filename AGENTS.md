<a id="working-on-fire"></a>

# Working on Laser

<!-- BEGIN CDCSTACK MANAGED BLOCK -->
Read [the rules](rules/RULES.md) and [the scope fence](rules/NOT-DOING.md)
before making substantial changes. This repo uses
[cdcstack](https://github.com/ccheever/cdcstack); the adoption request authorizes
the initial rules, checks, skills, and LLP scaffold. Future additions of process
apparatus need explicit human authorization under the rules.

**Laser is the language in `r/`**, which documents from before 2026-12-29 call
Laser S. Charlie Cheever made it what this branch is about on that day. Start
with [r/README.md](r/README.md) to write it, [r/guide/changing.md](r/guide/changing.md)
to change a program, and [LLP 0068](llp/0068-laser-s.rfc.md) for why it is as it
is. [LLP 0068.013](llp/0068.013-getting-better.rfc.md) has the goals and the rules
for adding something: correctness > top speed > agent effort > the rest, one
change lands at a time, and what decides if a program is accepted is attacked
by agents of two model families first. Try
`python3 -B r/laser.py check r/examples/ring.lsrr`. The tests are
`cd r && python3 -B tests/test.py [NAME ...]`, and all of them take 20 minutes or
more on a quiet Mac, so run the nearest ones while you work.

**Publish only `main`, and only when Charlie Cheever says so.** Branches that began
before that day, and `refs/private/`, stay on the machine where they are: their
history has things that aren't ours to publish. To go on with such a branch, put
its changes on top of `main` (`git rebase --onto main OLD-BASE BRANCH`).

Laser K, its compiler and its examples left the tree with that change. They are
at the tag `archive/k-2026-12-29`, and Laser v0 is at `archive/v0-2026-12-11`.
Older LLPs point at files that only exist there. Only implemented specs bind.

Run `npm run check` before handing off changes (Node.js 24+ and Python 3).
It runs caps, their regression tests, issue formatting, and LLP reference and
metadata validation, reporting all failures through one CI check: `caps`.
These tools inspect tracked files; add new files to git before checking them.

Use filesystem issues: `node scripts/issue.mjs new "Title" --systems "Compiler"`.
Close with `node scripts/issue.mjs close issues/<file>.md --resolution "..."`.
The format and commands are in [docs/issues.md](docs/issues.md). Do not add a
second tracker for the same live state.

The `style`, `panel`, and `orchestrate` skills are available on demand. Use
`style` for structural code changes; use `panel` for consequential directional
decisions. Installing these skills does not require invoking them for every task.
<!-- END CDCSTACK MANAGED BLOCK -->

<!-- BEGIN LLP SKILLS MANAGED BLOCK -->
Start at [LLP 0000](llp/0000-fire.explainer.md). For substantial work, invoke
`llp-orient`: read `llp/foundation/`, then `llp/current/`, then references in
scope. LLP 0068, the design of the language, is a Draft until a human
ratifies it.

LLPs live in `llp/NNNN-slug.type.md`, with dotted numbers for refinements.
Include Type, Status, Systems, Author, and Date metadata; start new documents
as Draft. Prefer extending a covering document. Numbers are never reused,
including after deletion. Documents keep their paths throughout their lives.

`llp/current/` and `llp/foundation/` contain relative links only. New work goes
in current; removing its link archives it. Foundation contains Active documents
that collectively capture the design still in force. Reviews go in llp/reviews/.
Only implemented specs bind; Draft proposals cannot block a change.

When implementing a non-obvious documented decision, add a precise reference
such as `// @ref LLP 0001#part-2-design-principles — local reasoning`.
Check existing references when editing code and update documents alongside the
changes they describe. Flag disagreements between code and its referenced design.

Generated rationale must distinguish [observed] facts (with sources),
[confirmed] rationale (named human and date), and [inferred] claims.
Inferences remain Draft until a human ratifies them. Review intensity scales
with stakes; never fabricate reviews or accept a document on its author's behalf.

Project-local skills are copied into `.agents/skills/` and `.claude/skills/`:
orient = context; create = one LLP; review = honest review; maintain = propose
repairs; adopt = install/update. The LLP copies are pinned to v0.5.2 with hashes
in `.llp/skills-receipt.json`; update through `llp-adopt`, never overwrite forks.
The cdcstack receipt is `.cdcstack/receipt.json`; no upstream installer exists yet.
<!-- END LLP SKILLS MANAGED BLOCK -->

## Reassess each port

Charlie Cheever requested this loop on 2026-12-12. After each coherent
section port, before starting the next, write a short research LLP or
extend the one covering that port. Compare with the reference on matched
inputs. Record authoring friction, syntax, correctness, allocation, time,
what the host still owns and where the evidence is weak. Include misses
and regressions. Link reproducible evidence and retain the reference.

First establish correctness, including ownership, failure and cleanup
behavior. Record timing and memory baselines against equivalent Rust
and note unresolved costs in the port LLP. Once those checks pass and
the baseline is recorded, proceed to the next experimental section
even if Laser is slower or the comparison is inconclusive. Profile and
optimize the integrated subsystem in a separate pass.

Aim to beat optimized Rust. Require evidence of at least parity on every
primary workload before replacing shipping Rust. Name the workloads and
timing rule before measuring. Compare
equivalent optimized Rust and Laser with the same inputs, outputs, checks,
ownership, target and build settings. Include the shipping Rust baseline
if different. Test both the section and the integrated path. Keep raw
paired timings, uncertainty, a noise control and memory costs. Separate
compiler, boundary, algorithm and allocation effects where possible.
Do not infer parity from an interval that crosses zero or demand exact
equality of noisy timer readings. For identical generated work, document
equivalent instructions, data layout, allocations and surrounding costs.
Otherwise target a measurable win. Keep Rust in place on a loss or an
inconclusive result. Remeasure after changes in the optimization pass.
Ask every reviewer to challenge the comparison and identify language
or compiler changes that could make Laser faster without weakening guarantees.

Draft a sub-RFC for each distinct language change worth testing. Consider
library fixes and keeping the language unchanged. Send the research, all its RFCs
and the same supporting examples independently to Neon
(`google/gemini-4-neon` through OpenRouter), Astra 6.3 (`gpt-6.3-astra`)
and Opus 5.6 (Claude CLI, `claude-opus-5-6`). Charlie Cheever dropped
Fable from the panel on 2026-12-21. This lineup supersedes older panel
skill defaults. Report unavailable seats, never substitute.
Keep the author's assessment separate from independent reviews.

Record each review, test objections, revise and take material changes of
direction back to the panel. Implement supported changes in the experiment
with regression tests. Repeat the affected port when the change could alter
the result, compare again and record what to keep, defer or discard.
Capture a no-change conclusion when warranted. Review does not ratify a
draft or authorize publication. See [LLP 0035](llp/0035-exact3-release-port.research.md).
