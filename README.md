<a id="fire"></a>

# Laser

Laser takes its name from both the focused beam of light and the sailing
dinghy. The tools use sailing vocabulary (`laser`, **Pilot**, **Sunfish**,
**Chandler**); source files use `.lsr`. The [naming decision](llp/0000.001-language-name.decision.md)
records the rename from Fire and the tool names.

**Status (2026-12-12): Laser v2 complete across Phases 0–19.** Laser v0 was
archived at git tag `archive/v0-2026-12-11` and cleared from the working tree
(its LLPs stay in `llp/` as historical evidence). Laser v2 is specified in
[LLP 0011](llp/0011-laser-v2-ibex3-systems-partner.rfc.md) and
[LLP 0011.000](llp/0011.000-laser-v2-core-spec.spec.md), and implemented in
zero-external-crate `crates/laser-*` (`37k` LOC across 7 crates) plus a frozen,
mechanized Lean 4 soundness checker (`lean/LaserCheck`).

Laser v2 is an **agent-native, cheaply verifiable systems language built to pair
with `ibex3`** — replacing Rust as the native lower half of our stack (`exact3`,
`snapback6`, `ibex3` itself, and `Exposé`), while `ibex3` owns dynamic
TypeScript/JavaScript, GC application logic, npm packages, and OTA modules:

- **High runtime performance with verified safety:** Tier-1 kernels and Tier-2
  `Arena`/`Pool` systems code beat or match idiomatic Rust and C via Octagon +
  Farkas proof-deleted bounds/overflow checks, portable `v128` + Two-TU AVX2
  `v256` SIMD, compositional aggregate ownership (`AffineRaii` /
  `LinearProtocol` recursive RAII drop), and zero-copy `IBSL v1` slab layouts.
- **100.0% Lean 4 certification across the repository:** Every single `.lsr`
  module (`23/23` files across `examples/`, `std/`, and Targets `A0–A4`, `B`,
  `C`, and `D` — `1,779/1,779` proof sites, `0` residual runtime checks emitted)
  is mechanically certified by `lean/LaserCheck` (`BigStepSoundness.lean` +
  4-arm `--eval-trace` differential oracle, fail-closed SiteId mask).
- **Production `expo/ibex` graduation & portable targets:** **16 merged PRs**
  into `expo/ibex` (all CI green; `0` handwritten SIMD intrinsics remaining
  across `ibex-seam`, `ibex-bc`, and `ibex-vm`), Target B multi-worker
  deterministic simulation (`1,000` seeds, `56,094` requests, `11/11` fault
  coverage) + `epoll` OS runtime, freestanding zero-import `--target=wasm32`
  (Target C Caltrain drawer: `74/74` Lean, `1,273 B` Brotli), and Target D
  (`bddicken/languages` Levenshtein benchmark: **`35.48 ms` strict classic WF**
  — `2.25×` faster than C / `1.53×` faster than Rust — and **`1.785 ms` Two-TU
  AVX2 bit-parallel Myers WF** — `44.7×` faster than C / `30.5×` faster than
  Rust, `282/282` Lean; see [LLP 0033](llp/0033-target-d-levenshtein-benchmark-and-simd-movemask.research.md)).
- **Unconditional default-Lean verification (`laser build` / `verify` / `audit`):**
  Every build, verify, and audit enforces mechanized Lean 4 witness checking by
  default (including transitive dependency modules on multi-file programs, fail-closed
  if `laser-lean-check` is absent). Pass `--tier1-only` to opt out explicitly
  (stamped `UNVERIFIED --tier1-only` into generated provenance banners).
- **Fast compilation & tiny disk footprint:** Zero external Cargo dependencies
  in `laserc`, acyclic explicit-import modules, and a machine-wide bounded-LRU
  BLAKE3 **Sunfish** cache delivering `137 ms` dev / `188 ms` release 1-line
  incremental rebuilds on Target B (`254/254` fresh Lean replay on every run).
- **Designed for agents to write:** Strict local reasoning boundaries, lossless
  CST self-verifying comment-preserving `laser fmt`, `--json` oracle queries
  (`query facts|layout|checks`), `--spec-lock`, and fail-closed `verify`/`audit`.

## Quickstart

```sh
cargo build --release --bin laser
cargo test --workspace

./target/release/laser test examples/http_head.lsr
./target/release/laser verify examples/http_head.lsr
./target/release/laser build targets/target_b_edge_router/laser --std-dir std --release
./target/release/laser fmt examples/http_head.lsr --stdout
bash targets/target_d_levenshtein/bench.sh
```

## Toolchain

| Name | Role |
|---|---|
| `laser` / `laserc` | Zero-dep compiler & CLI (`check`, `verify`, `build`, `test`, `fmt`, `query`, `spec-lock`, `audit`) |
| **Pilot** | Checked reference `TypedIR` interpreter, PBT falsifier, and 3-arm / 4-arm parity oracle |
| **Sunfish** | Machine-wide BLAKE3 content-addressed build cache with `.lsri` early cutoff & fresh Lean replay |
| `lean/LaserCheck` | Mechanized Lean 4 big-step soundness, cutpoint, Farkas, and `--eval-trace` witness checker |
| **Chandler** | Deferred package index/discovery over npm (`rules/NOT-DOING.md`) |

## Start here

- [Beam Quickstart Card](docs/beam-quickstart.md) — compact syntax, ownership, SIMD, `std/`, and CLI guide
- [LLP 0011: Laser v2 — An Agent-Native, Verifiable Systems Language Built to Pair with `ibex3`](llp/0011-laser-v2-ibex3-systems-partner.rfc.md) (Active core RFC)
- [LLP 0011.000: Laser v2 Core Language, Canonical Syntax (Beam), & `TypedIR` Spec](llp/0011.000-laser-v2-core-spec.spec.md) (Active language & IR spec)
- [LLP 0032.001: Phase 18 Closure — Stateless Build Verdict & `LLP 0011.000` Conformance Matrix](llp/0032.001-phase-18-conformance-build-verdict-and-docs.research.md)
- [LLP 0012: Prior Art Synthesis for Laser v2](llp/0012-laser-v2-prior-art-synthesis.research.md) & [LLP 0013: Foundational Papers Guide](llp/0013-laser-v2-foundational-papers-guide.research.md)
- [LLP 0000: Project overview and design status](llp/0000-fire.explainer.md) & [LLP 0000.000: The Five Goals of Laser](llp/0000.000-fire-goals.principles.md)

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
