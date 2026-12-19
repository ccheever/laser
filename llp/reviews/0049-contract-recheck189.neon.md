# LLP 0049.010.000, Check a guarantee through a K call — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/recheck189.txt, SHA-256 a59929f5f0cc890cae45b3dc42d6aa839938473d7bb2ac51a70e4308eef0bc72

**Decision: Agree to keep.**

The revised implementation resolves the prior design and code-review blockers:
- **Budgeting & rollback:** Unlike the initial module-wide `Plan`, each demanded import now gets an independent 64-definition / 4096-node / depth-96 budget, charging shared prefixes while reusing already-interned definitions. Borrowing IR during traversal avoids unbounded pre-cloning, and failed closures roll back cleanly.
- **Soundness & linkage:** `imported()` now checks `on_err_drops.is_empty()`, `portable()` enforces `closed_calls` (ensuring `positions()` topologically orders appended clones), and `resolve_contract_calls()` is wired into `SunfishCache` entry points as well as CLI paths.
- **Diagnostics & tests:** `KReplay` restores K line numbers on both original-provider and supplemental-clone `ensures` failures; tests now cover declaration-order independence, warm unreferenced-provider rejection, cycles, oversize bodies, and distinct diamond branches.

**Minor non-blocking note:** `emit_fn_sig` still relies on `static_internal: true` to give private clones `static` linkage; emitting `"static "` unconditionally when `!f.export_abi && !f.is_pub` would prevent future link-collision regressions.

**Rust comparison:** Appropriately scoped down to keeping production Rust. The 216/236-byte codegen parity and 5744→6424-byte archive growth are the right metrics; drop the 0.90–0.93x Rust ratio, which lacks a resolution-on/off split delta.
