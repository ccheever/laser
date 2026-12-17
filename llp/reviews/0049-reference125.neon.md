# LLP 0049.012.004, Proof-only reference — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/reference125.txt, SHA-256 3b73e06846ac3421cae9f10cd2c18b1b1041fc1041b901b790ed0cb6d24104c3

**Design Review (No Ratification)**

**Correctness, Usability, Cost**
- **Correctness**: Source-derived Lean names break `caller.rs`'s closed-name invariant—flat concatenation collides (`a_b.c` vs `a.b_c`), and `ref.mod.fn` breaks `split_once('.')` or collides with a module named `ref`. `compare.rs` checks `a.ret_ty == b.ret_ty`, which is unsound cross-graph for graph-local `RecordId`s (and rejects records). `build()` rechecks live sources *after* writing `selection.json`; reference sources lack pre-publish rechecks. `Option`-equality still passes if both sides return `none`.
- **Usability**: Existing proofs (`paired_result`) hardcode `entry0`/`fn0_9`; stable public names won't preserve them unless reference numbering stays intact inside its own namespace. Repeating roots in `--emit-caller` and `--require-model-eq` is brittle.
- **Cost**: Rebuilding/re-proving the reference every build doubles work and risks blowing `replay`'s shared 45s / 65KB / 1.1M-heartbeat cap. Skip reference codegen and archiving.

**Experimental Semantics**
- **Identity**: `ref_id = BLAKE3(ref_graph || ordered_ref_roots || ref_bindings)`. Keep live `graph_blake3` and `archive_blake3` invariant to `--model-reference`. Add `--require-model-ref-id <hex>`.
- **Namespaces**: Separate `Laser.Machine.Ref` (preserving `entry{i}`, `fn{i}_{id}`) from `Laser.Machine.Live`; expose nested aliases `Ref.<mod>.<fn>`, `Live.<mod>.<fn>` (`[a-z][a-z0-9_]*`, keyword-banned) and `Live.eq.<mod>.<fn>`.
- **Commands**: Separate `--model-reference <path>` and `--ref-caller <roots>` from `--emit-caller <live_roots>`; require `--require-model-eq live_mod.fn=ref_mod.fn` covering all live roots.

**Smallest Changes & Sharp Negative Controls**
- **Changes**: (1) Stop reference after IR + packet proof (no C/obj); (2) namespace-wrap ref/live models and compare structural `shape()`, not `RecordId`; (3) recheck both source trees *before* publishing.
- **Controls**: Bit-identical `archive_blake3` with/without reference; zero reference symbols via `nm`; live module `ref`; `a_b.c` vs `a.b_c`; mid-build ref edit; wrong `ref_id`; altered guard/fuel; uncompared live root.

**Rust Comparisons & Beating Rust**
- **Challenge**: `ship` (0.53x vectors, 0.82x fresh) is apples-to-oranges—different producer, layout, and inlining (scratch narrows fresh to 0.91x), and production tests *emptiness*, not *sum*. `split` reverses (1.018→0.98) when pooling moves outside timing, exposing harness/cache effects rather than compute gaps.
- **Beating Rust**: Match `ship`'s layout, inline proved blocks into callers to cut ABI overhead, and prove wider unrolled/NEON packets plus an early-exit emptiness kernel matching production's predicate.
