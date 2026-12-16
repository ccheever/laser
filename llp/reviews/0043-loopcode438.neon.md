# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode438.txt, SHA-256 b166eaa8bcd0c94ceafe652438f5043d4360325ae7ab3be62e950936a049b274

### Regressions & Blockers
- **`object_work.rs`:** `try_slot`'s 32 ms grace only triggers on `NotFound`. Once a persistent slot holds a prior `.key` file, a waiter for a new key reads `Ok(old_key)`, breaks immediately, and duplicates Clang work before the new owner publishes. Uncontended misses also pay a staging write + `rename` for `.key`.
- **`effects.rs`:** `visited.insert((&m.name, i))` and `dep_maps.get(&m.name)` collide if `root.name` matches a dependency. Ambiguous `__modcall_` matches collapse into `"unresolved_import"` instead of surfacing ambiguity. Traversal trusts caller `a.certify.no_alloc` without verifying `dep.functions[k].certify.no_alloc`.
- **`elaborate.rs` / `laws.rs`:** `f.header_span.start < end` misclassifies synthetic Beam functions with span `0` as K; `k_imports` gating risks Beam hints on import-free K modules.
- **`resources.rs`:** `payload` rejects disjoint-scope shadowed locals.

### Targeted Tests
- **`object_work`:** Slot reuse with stale `ab.key` and delayed writer; multi-threaded `replayed_object` race counting Clang invocations.
- **`effects`:** Ambiguous `__modcall_` imports, `root.name == dep.name`, mismatched caller/provider `no_alloc`, and cycles with multiple sites.
- **`laws` / `resources`:** Span-0 Beam helper in a K module; shadowed `FixedArray` locals.

### Rust Comparisons & Faster K
Single-toolchain local comparisons against Rust conflate K's C11 emission + `clang` spawn overhead with language/proof cost, and Law 1a's `(start, len)` workaround adds re-slicing checks unless elided. Preserving all guarantees and cache trust:
1. Use in-process singleflight per `trace_key` before filesystem locks.
2. Propagate `(start, len)` postconditions into the check mask to elide `tail/take` bounds checks.
3. Lower `__modcall_` imports to resolved IDs instead of linear string scans.
