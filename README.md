<a id="fire"></a>

# Laser

Laser takes its name from both the focused beam of light and the sailing
dinghy. The tools use sailing vocabulary (`laser`, **Pilot**, **Sunfish**,
**Chandler**); source files use `.lsr`. The [naming decision](llp/0000.001-language-name.decision.md)
records the rename from Fire and the tool names.

**Status (2026-12-11): Laser v2 clean-slate restart.** Laser v0 was archived at
git tag `archive/v0-2026-12-11` and cleared from the working tree (its LLPs stay
in `llp/` as historical evidence). Laser v2 is specified in
[LLP 0011](llp/0011-laser-v2-ibex3-systems-partner.rfc.md) after a two-pass
blind multi-family panel review.

Laser v2 is an **agent-native, cheaply verifiable systems language built to pair
with `ibex3`** — replacing Rust as the native lower half of our stack (`exact3`,
`snapback6`, `ibex3` itself, and `Exposé`), while `ibex3` owns dynamic
TypeScript/JavaScript, GC application logic, npm packages, and OTA modules:

- **High runtime performance with verified safety:** Tier-1 FDAVS kernels beat
  idiomatic Rust via DBM/Farkas proof-deleted bounds and overflow checks, sound
  `restrict` non-aliasing, SIMD, and SoA/slab layouts; Tier-2 systems code
  targets Rust parity with lexical field-path exclusivity and generational
  pools.
- **Zero-glue `ibex3` data sharing & VM hosting:** Native `SharedBytes`,
  `TypedSlab` (`IBSL v1`), linear `FrameBuffer`, linear `HostArenaLease`,
  `no_gc`-scoped `Ptr32<T, Cage>`, and LLVM-IR-verified `tailcall` /
  `preserve_none` dispatch.
- **Fast compilation & tiny disk footprint:** No lifetime solver, no
  proc-macros, acyclic modules, two-regime generics (monomorphized Tier-1,
  layout-passed Tier-2), and a single machine-wide bounded-LRU content-addressed
  **Sunfish** cache across all git worktrees.
- **Cheap, boundary-honest formal verification:** Built-in Tier-1 relational
  abstract interpretation (`< 20 ms`), Pilot checked oracle, modular SMT,
  executable lockstep seam models, and hash-bound Lean 4 witness replay.
- **Designed for agents to write:** Strict local reasoning boundaries,
  compiler-as-an-oracle JSON queries, `--spec-lock`, and unified non-blocking
  deterministic simulation testing (DST). Humans review specs, contracts,
  capability/TCB manifests, tests, and audit reports.

## Planned toolchain

| Name | Role |
|---|---|
| `laser` / `laserc` | Compiler, CLI, structured `--json` diagnostics, semantic queries, `--spec-lock`, and `laser audit` |
| **Pilot** | Checked reference interpreter and PBT falsification oracle |
| **Sunfish** | Machine-wide deduplicated, bounded-LRU content-addressed build and proof cache |
| **Chandler** | Future discovery, docs, and audits |

## Start here

- [LLP 0011: Laser v2 — An Agent-Native, Verifiable Systems Language Built to Pair with `ibex3`](llp/0011-laser-v2-ibex3-systems-partner.rfc.md) (active v2 RFC, Pass 1 & Pass 2 panel-reviewed)
- [LLP 0011.000: Laser v2 Core Language, Canonical Syntax (Beam), & `TypedIR` Spec](llp/0011.000-laser-v2-core-spec.spec.md) (Phase 0 syntax trial winner + Phase 1 implementation spec)
- [LLP 0012: Prior Art Synthesis for Laser v2](llp/0012-laser-v2-prior-art-synthesis.research.md) (10 focused language studies: Go, Zig/TigerBeetle, Erlang/BEAM/Gleam, Blood, Austral, Hylo, SPARK/Ada, Midori/Singularity, Pony, Odin/Roc)
- [LLP 0013: Foundational Papers Synthesis & Engineering Guide for Laser v2](llp/0013-laser-v2-foundational-papers-guide.research.md) (8 thematic literature clusters covering 22+ primary academic & industry papers)
- [LLP 0000: Project overview and design status](llp/0000-fire.explainer.md)
- [LLP 0000.000: The Five Goals of Laser](llp/0000.000-fire-goals.principles.md)
- [LLP 0003: Prior-art research synthesis](llp/0003-prior-art-lessons.research.md) (historical archive)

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
Project-local LLP, style, panel, and orchestration skills are installed for Codex
and Claude Code. See [AGENTS.md](AGENTS.md) for the working conventions.

Upstream pins and file hashes are recorded in
[the cdcstack receipt](.cdcstack/receipt.json) and
[the LLP skills receipt](.llp/skills-receipt.json).
<!-- END CDCSTACK MANAGED BLOCK -->

## License

MIT. See [LICENSE](LICENSE).
