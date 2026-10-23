<a id="fire"></a>

# Laser

Laser takes its name from both the focused beam of light and the sailing
dinghy. The tools use sailing vocabulary. Source files use `.lsr`; the
proposed compiler command is `laser`. The [naming decision](llp/0000.001-language-name.decision.md)
records the rename from Fire and the tool names.

An agent-native language with concrete targets: **replace Rust and TypeScript
in exact2 and snapback4, and build Exposé-owned operating-system software**.
Broader use across our software is a later ambition.
**v0 exists** (2026-10-21, three iterations in one day): a checker and the
Pilot interpreter for the first product slice, the 2026-10-21 amendments
(record forms, explicit discards, accountable outcomes, capabilities, JSON and
`Schema`), and the composition improvements of
[LLP 0001.019](llp/0001.019-six-composition-improvements.rfc.md) (`read`
mode, `@p` view results, projections and patches, interface summaries, child
instances), with over 130 conformance fixtures and five example packages; see
[LLP 0007](llp/0007-v0-implementation.plan.md) for what is in and out.

Laser aims to make everyday application code easy to write and change while
preserving the control needed for runtimes, storage engines, and hot paths:

- **Agent native:** a small, inspectable language, useful diagnostics, checked
  examples, and a short edit-to-correct-result loop. Source is written and read
  by agents and tools; humans review specs, tests, manifests, and audits, not
  Laser code.
- **Safe and verifiable:** checked ownership and effects, explicit capabilities,
  deterministic simulation, executable contracts, and optional deeper proofs.
- **Fast where it matters:** native execution, layout control, predictable
  allocation, selectable memory policies with checked boundaries, and an
  optional bounded systems profile.
- **Fast to develop:** responsive checking and execution before expensive
  optimization; compilation and caching measured on real projects.
- **Useful throughout an application:** native, browser JavaScript, and Wasm
  are intended destinations. Rust/C and TypeScript/JavaScript interop allow
  incremental adoption while Laser takes over application and systems logic.

These are outcomes to demonstrate, not shipped features. TypeScript is an
interop and migration surface, rather than Laser's permanent scripting tier.
Contract and Quarry can remain the domain interfaces of their products while
Laser replaces the Rust and TypeScript that implement and surround them.

The [finish line](llp/0001-fire-language-design.rfc.md#84-definition-of-success)
covers the three products' application and systems code, preserved behavior and
performance budgets, and a measurably better development loop. Useful ports
are milestones toward that goal; existing libraries and platform SDKs can
remain dependencies.

[Exposé](https://github.com/ccheever/expose) adds native system services,
capability and IPC boundaries, mobile lifecycle, and hardware-facing code to
the design workloads. Its Linux kernel and vendor dependencies can remain;
this target does not require rewriting them or assign an OS port now.

## Proposed toolchain

| Name | Role |
|---|---|
| `laser` | compiler, CLI, diagnostics, and semantic queries (v0: check, run, test, fmt, why, query; `build` and `test --target native` through C or Rust) |
| **Pilot** | checked interpreter and development session (v0: evaluator, deterministic scheduler, fakes, trace, retention census, `laser pilot --session`) |
| **Sunfish** | build and cache facilities, added as measurements justify them |
| **Chandler** | future discovery, docs, and audits over npm distribution |

The first useful slice does not require four separate products. npm is the
planned distribution channel; resolving a package does not make its code
portable to every Laser target.

## Start here

- [A user's guide to Laser v0](docs/laser-guide.md): the subset the toolchain accepts today, from a first user's lookups
- [Project overview and design status](llp/0000-fire.explainer.md)
- [Goals and what replacing Rust and TypeScript means](llp/0000.000-fire-goals.principles.md)
- [Language design and workload-led implementation plan](llp/0001-fire-language-design.rfc.md#part-8-a-pragmatic-path)
- [Research synthesis and the review of all 21 prior-art studies](llp/0003-prior-art-lessons.research.md)
- [Data schemas](llp/0001.000-types-as-schemas.rfc.md),
  [verification](llp/0002-lean-verification.rfc.md) and
  [its full-verification direction](llp/0002.000-full-verification-and-cheap-proofs.rfc.md), and
  [performance experiments](llp/0004-holy-grails.research.md)
- First-draft specs, unassigned and non-binding: the
  [language](llp/0001.002-fire-language.spec.md), the
  [toolchain](llp/0001.003-fire-toolchain.spec.md), and
  [targets, interop, and migration](llp/0001.004-fire-targets-interop-and-migration.spec.md)
- [Laser v0: what the first implementation builds, every open decision fixed, and the M1/M2 sequence](llp/0001.018-laser-v0-implementation.spec.md)
- [The two-product inventory and what it changes in the plan](llp/0005-two-product-inventory-and-plan-assessment.research.md)
- [Consumer applications: TypeScript convenience and Rust control, using Interview](llp/0001.011-consumer-apps-and-interview.research.md)
- [Portable execution, OTA and reload: completed experiment and design consequences](llp/0001.007-portable-execution-and-reload.rfc.md#62-what-the-results-change-in-the-design)
- [AOT TypeScript compilers and runtimes: guest heaps, native interop, and proposed experiments](llp/0001.012-aot-typescript-runtime.rfc.md)
- [Novel ideas for correctness, performance, and faster authoring](llp/0006-novel-ideas.research.md)

<!-- BEGIN CDCSTACK MANAGED BLOCK -->
<a id="working-on-fire"></a>

## Working on Laser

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
The compiler is a Rust workspace with no external crates:

```sh
cargo build --workspace            # builds ./target/debug/laser
cargo test --workspace             # unit, integration, and conformance tests
./target/debug/laser check examples/key_encoder
./target/debug/laser test examples/key_encoder
./target/debug/laser run tests/conformance/items/first_program.lsr --human
./target/debug/laser why E_REGION_ESCAPE
```

`laser` emits JSON lines by default; add `--human` for prose.
Project-local LLP, style, panel, and orchestration skills are installed for Codex
and Claude Code. See [AGENTS.md](AGENTS.md) for the working conventions.

Upstream pins and file hashes are recorded in
[the cdcstack receipt](.cdcstack/receipt.json) and
[the LLP skills receipt](.llp/skills-receipt.json).
<!-- END CDCSTACK MANAGED BLOCK -->

## License

MIT. See [LICENSE](LICENSE).
