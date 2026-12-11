<a id="working-on-fire"></a>

# Working on Laser

<!-- BEGIN CDCSTACK MANAGED BLOCK -->
Read [the rules](rules/RULES.md) and [the scope fence](rules/NOT-DOING.md)
before making substantial changes. This repo uses
[cdcstack](https://github.com/ccheever/cdcstack); the adoption request authorizes
the initial rules, checks, skills, and LLP scaffold. Future additions of process
apparatus need explicit human authorization under the rules.

Laser v0 was archived on 2026-12-11 (git tag `archive/v0-2026-12-11`, working
tree cleared) to restart Laser from scratch around lessons from `ibex3` and
`.ibx.ts`. The active design is [LLP 0011](llp/0011-laser-v2-ibex3-systems-partner.rfc.md)
and [LLP 0011.000](llp/0011.000-laser-v2-core-spec.spec.md): an agent-native,
cheaply verifiable systems language (Beam syntax) built to pair with `ibex3`
(replacing Rust as the native lower half of our stack). Phase 1 (`laserc`,
zero external crates) is implemented in `crates/laser-*`: build with
`cargo build --release --bin laser`, test with `cargo test --workspace`, and
try `./target/release/laser test examples/http_head.lsr`. Only implemented
specs bind.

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
scope. The root and original language design are Draft; foundation is empty
until a human ratifies current truth.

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
