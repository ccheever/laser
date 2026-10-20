# Fire

An agent-native systems language. Status: design phase, nothing to run yet.

Fire is designed for a world where most code is written by agents and reviewed by humans. Its goals:

- **Verifiable:** effects and capabilities in function signatures, contracts (`requires`/`ensures`) with checking from runtime asserts up to proofs, deterministic by default, and a compiler you can query.
- **Fast:** no GC and no runtime, Tiger-style static allocation and bounds checked by the compiler, and Wasm output with close to zero overhead.
- **Fast to compile:** explicit signatures at module boundaries, per-function incremental builds, and a content-addressed build cache shared across machines and agents.
- **Interoperable:** first-class C ABI and header import, plus TypeScript as the light scripting tier (`import { f } from "./x.fire"`).

## Toolchain

| Name | Role |
|---|---|
| `fire` | compiler / CLI |
| **kiln** | build system + shared content-addressed cache |
| **pilot** | instant IR interpreter / REPL (no build step) |
| **forge** | index, docs, and audit site on top of npm |

Packages are distributed through **npm**.

## Docs

- [LLP 0000: project overview](llp/0000-fire.explainer.md)
- [LLP 0000.000: the four goals of Fire](llp/0000.000-fire-goals.principles.md)
- [LLP 0001: language design](llp/0001-fire-language-design.rfc.md)

<!-- BEGIN CDCSTACK MANAGED BLOCK -->
## Working on Fire

This project uses [cdcstack](https://github.com/ccheever/cdcstack):
[rules](rules/RULES.md), a [scope fence](rules/NOT-DOING.md),
[LLPs](llp/0000-fire.explainer.md), and [filesystem issues](docs/issues.md).
The language design is a Draft RFC; it describes the intended toolchain.

Run repository checks with Node.js 24+ and Python 3 (no dependency install needed):

```sh
npm run check
node scripts/issue.mjs new "Issue title" --systems "Compiler"
```

Checks inspect tracked files; add new files to git before validating them.
One CI check, `caps`, runs budgets, caps tests, issue formatting, and LLP validation.
These are repository tools; there is no compiler build command yet.
Project-local LLP, style, panel, and orchestration skills are installed for Codex
and Claude Code. See [AGENTS.md](AGENTS.md) for the working conventions.

Upstream pins and file hashes are recorded in
[the cdcstack receipt](.cdcstack/receipt.json) and
[the LLP skills receipt](.llp/skills-receipt.json).
<!-- END CDCSTACK MANAGED BLOCK -->

## License

MIT. See [LICENSE](LICENSE).
