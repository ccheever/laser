# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostlink415.txt, SHA-256 dc86b4ace2f6a621b450d105dc0a684993033c217e0d75ecc811f3e5eed0e9da

**Ranked Approaches**
1. **Root-only `$host` with records-only siblings (least intrusive):** Reuse `load_k_owner`’s `discover` pipeline (`records_only=true`). Relax `lower_host` to allow `from` imports (still rejecting `owner`), inject the `$host` `ModuleInterface` exclusively into the root in `elaborate_one`, and thread `target.width()` through `elaborate_sources` so Wasm32 and native layouts match `HostUnit`. Keep single-unit emission, `effects()`, and `defining_mod` in the binding hash.
2. **Executable siblings:** Admit pure K helpers (e.g., `part_walk`) by hiding `$host` from children, propagating `may_gc` and `fuel` effects across the graph, and linking or inlining into the root. Defer: high compiler and verification cost for 8/23 surveyed files.
3. **Manual join / record-passing ABI:** Status quo duplicates declarations; record-passing addresses wire ABI, not composition.

**Invalid Cases**
Reject `extern fn` in siblings, executable or bundled dependencies (Rank 1), cycles, private/missing/unused imports (`LSR0202`/`LSR0203`), `$host` shadowed by imported records, `no_gc`/`fuel`/`certify`/`ensures`/fail-sums reaching `$host`, and `@export_abi` record signatures.

**Challenging Rust Comparisons & K Speedups**
Comparing a single-call, scripted-provider K driver against shipping Rust `EngineLines::next_line` conflates driver architecture with language cost. Run two independent comparisons: (a) identical K bodies, single-file vs. sibling-imported; (b) equivalent in-loop polling drivers in K vs. Rust. K can beat the Rust port adapter while preserving guarantees by keeping `TypesetParagraph` local across `poll` loops—avoiding per-reply struct marshaling—and exploiting closed-call, read-only-slice rules to scalar-replace state into registers without dynamic dispatch.

**Keep / Withdraw Gate**
Keep if identical bodies emit identical instructions (modulo binding hash) with bounded compile-time cost; withdraw if target-width mismatches or stale origin/field pairs link, hygiene/effect checks regress, or K’s polling loop fails to beat adapter-boundary overhead.
