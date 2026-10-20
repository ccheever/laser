# Fire

An agent-native language intended to replace Rust and TypeScript across our
software, starting with exact2 and snapback4. **Design phase: no compiler exists.**

Fire aims to make everyday application code easy to write and change while
preserving the control needed for runtimes, storage engines, and hot paths:

- **Agent native:** a small, inspectable language, useful diagnostics, checked
  examples, and a short edit-to-correct-result loop.
- **Safe and verifiable:** checked ownership and effects, explicit capabilities,
  deterministic simulation, executable contracts, and optional deeper proofs.
- **Fast where it matters:** native execution, layout control, predictable
  allocation, and an optional bounded systems profile.
- **Fast to develop:** responsive checking and execution before expensive
  optimization; compilation and caching measured on real projects.
- **Useful throughout an application:** native, browser JavaScript, and Wasm
  are intended destinations. Rust/C and TypeScript/JavaScript interop allow
  incremental adoption while Fire takes over application and systems logic.

These are outcomes to demonstrate, not shipped features. TypeScript is an
interop and migration surface, rather than Fire's permanent scripting tier.
Contract and Quarry can remain the domain interfaces of their products while
Fire replaces the Rust and TypeScript that implement and surround them.

## Proposed toolchain

| Name | Role |
|---|---|
| `fire` | compiler, CLI, diagnostics, and semantic queries |
| **pilot** | checked interpreter and development session |
| **kiln** | build and cache facilities, added as measurements justify them |
| **forge** | future discovery, docs, and audits over npm distribution |

The first useful slice does not require four separate products. npm is the
planned distribution channel; resolving a package does not make its code
portable to every Fire target.

## Start here

- [Project overview and design status](llp/0000-fire.explainer.md)
- [Goals and what replacing Rust and TypeScript means](llp/0000.000-fire-goals.principles.md)
- [Language design and workload-led implementation plan](llp/0001-fire-language-design.rfc.md#part-8-a-pragmatic-path)
- [Research synthesis and the review of all 21 prior-art studies](llp/0003-prior-art-lessons.research.md)
- [Data schemas](llp/0001.000-types-as-schemas.rfc.md),
  [verification](llp/0002-lean-verification.rfc.md), and
  [performance experiments](llp/0004-holy-grails.research.md)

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
