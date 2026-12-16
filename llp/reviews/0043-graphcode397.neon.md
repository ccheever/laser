# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode397.txt, SHA-256 4d83cc0b185c0c30635b127f74d115b529428f1f6153546180f28dd59a61c2e8

**Durable Blockers (No Ratification)**
1. **Untested overflow guards**: `View::new`'s `Trap(2)` (`len > u32::MAX`) lacks automated coverage in `host_views.rs` (manual run only), and 32-bit `isize::MAX` rejection in `View::borrow` is unrun on 64-bit CI.
2. **Test gaps**: `host_views.rs` replaces all `-> u64` simultaneously, masking `pub fn` slice-return rejection behind `extern fn`; record-nested `FixedArray` slices and post-call mutation after shared loans are untested.

**Challenges to Rust Comparisons**
- **Filters**: `batch` (157.67ns vs inline 154.79ns) only times Rust's `iter().any` via a K trampoline; actual K (`known`, 253.71ns) is +63% slower and `per-id` (966.37ns) is +524% slower.
- **Tree**: K beating `shipping` (-5% to -9% at cap 32/1024) is a packed-layout artifact; `countedRust` beats `shipping` by 34–36%, leaving K 39–48% slower than `countedRust`. Short-circuiting and `few`/`none` are untimed; `drive::<true>` adds a gratuitous Rust→K→Rust `group` hop.
- **Brotli**: 3.6–8.5ms compression buries ABI/copy costs in ±2% noise; `parallel` has ±15% CI.

**Safe K Speedups**
- Drop `force_all_checks` where induction/stride proofs hold (`0..<ids.len`, single `at+10` node check) to enable auto-vectorization.
- Emit C `restrict` on read-only `Slice` parameters when no writable alias exists (Law 1).
- Replace `Frame`'s `RefCell` with `active`-guarded `UnsafeCell`, hoist `Methods` to `const`, and elide `catch_unwind` under `panic=abort`.
