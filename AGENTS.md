<a id="working-on-fire"></a>

# Working on Laser

<!-- BEGIN CDCSTACK MANAGED BLOCK -->
Read [the rules](rules/RULES.md) and [the scope fence](rules/NOT-DOING.md)
before making substantial changes. This repo uses
[cdcstack](https://github.com/ccheever/cdcstack); the adoption request authorizes
the initial rules, checks, skills, and LLP scaffold. Future additions of process
apparatus need explicit human authorization under the rules.

Laser v0 exists: a Rust workspace at the repo root (zero external crates)
builds the `laser` executable, which checks, formats, runs, tests, and queries
Laser programs under Pilot: the subscription slice of LLP 0001 §8.2, the
2026-10-21 amendments of LLP 0001.018, and LLP 0001.019's composition
improvements ([LLP 0007](llp/0007-v0-implementation.plan.md) records each
iteration, its policy decisions P1–P57, and its status).
A first native path lowers the key encoder's subset, `value` and `object`
records, methods, and contracts to C or Rust for the system compiler:
`laser test <pkg> --target native --emitter c|rust`, and `laser build <pkg>
--target native` for a standalone `fn main(caps: Caps)`.
Build with `cargo build --workspace`; test with `cargo test --workspace`;
try it with `./target/debug/laser test examples/key_encoder`. Everything outside
the v0 subset is rejected with `E_UNSUPPORTED`; the specs stay Draft and only
the implemented subset binds.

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
