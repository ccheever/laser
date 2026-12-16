# LLP 0035 constraint-space ownership — Neon via OpenRouter (google/gemini-4-neon)

**Date:** 2026-12-12
**Method:** Independent read-only design review, one pass. The same packet went to every reviewer for this stage. Review predates the final revision.
**Input:** Laser-Spaces.3epLLs/panel/spaces.txt, SHA-256 `cebc36e92e6775cd1b1e6d66bbaa7f3c371c7ff3c10db18837c36e341d2fc750`
**Redacted:** No substantive redactions. Trailing whitespace normalized.

### Decisions
- **Production:** Keep Exact3 on Rust.
- **Compiler change (`numeric_row` in `owner.rs`):** **Keep provisionally.** Zero syntax/ABI cost, narrowly scoped to private non-paged `Arena` rows, and avoids flattening payload/metadata; harden edge-case tests.
- **Prototype & moving on:** **Do one bounded pass before moving on.** Explain the `burst` anomaly, split hot/cold arenas, and prove hot-path bounds before the reserved long run. If K still trails, archive and move on.

### Fundamental Issues (Most Serious First)

1. **96-byte copy-edit-store on every arena access (Performance/Ergonomics/Correctness).**
   `space_table.lsrk` copies the entire 96-byte `Entry` on every `find`, `locate`, `intern` hit, `edges`, and `unlink`, whereas `matched.rs` mutates fields via `&`/`&mut`. This drives much of the +39–42% loss to matched Rust and risks silent clobbering when two keys alias a bucket or predecessor.
   *Test:* Split `Entry` into hot metadata (ID/refs/links + 2 edge words) and cold 7-word payload in both languages; compare `warm`/`churn` and arm64 codegen. Add a test with `id & mask == hash & mask` and consecutive unlinks sharing a predecessor.

2. **Compromised Rust comparison: `burst` anomaly, confounded controls, and retention gap (Measurement/Controls).**
   `burst.rs` never calls `SpaceTable`, yet `burst` regresses +8.2% vs original, +9.5% vs matched, and jumps from 10.32 to 16.89 MB peak RSS—suggesting unmeasured session/allocator/layout overhead. Short-run repeat CIs span ±10–15%, masking integrated workloads. Controls confound algorithm (`HashMap`+`Pages` vs chained array), codec, inlining, and `RefCell`, lacking an `#[inline(never)]` matched control. Unlike `Pages`, `SpaceTable` never frees backing after drain; process RSS cannot isolate heap retention.
   *Test:* Verify zero `SpaceTable` calls in `burst` and profile the regression/RSS jump; add an out-of-line matched Rust control; measure post-drain retained allocator bytes after a 2,048-to-0 spike.

3. **Owner ABI forces `&mut Session`, `RefCell`, and a manual `[u64; 9]` codec (Ownership/Ergonomics).**
   Read-only queries (`lookup`, `read`, `peek`) require `&mut Session`, forcing `RefCell` (`Store` becomes `!Sync` with borrow overhead). `get()` copies and decodes instead of borrowing `&ConstraintSpace`, failing to replace the public borrowed API.
   *Test:* Compile-time `assert_sync::<Store>()` check (fails for K, passes for Rust) and benchmark `matched.rs` with vs. without codec and `RefCell`.

4. **Under-tested `numeric_row` and 36 unelided runtime checks (Correctness/Performance).**
   `owner_tests.rs` only tests depth-2 uniform `u64` records, omitting depth-3 nesting, mixed-width padding (`u8`+`u64`), DAG reuse, and mutual cycles (`A -> B -> A`). Meanwhile, 36/85 runtime checks remain emitted (`backend_guarded_checks: 0`).
   *Test:* Add those four IR shapes to `owner_tests.rs`. Guard `buckets.len == mask + 1` and verify `build.json` elides `find`/`locate` bounds checks.

### How K Can Beat Rust Without Losing Guarantees
Safe Rust cannot elide `Vec` bounds checks on `index & mask` or slot-chain traversal without `unsafe`. Combining **in-place arena field projection** (0034.005), **Lean-proved power-of-two/slot invariants**, **read-only `&Session` methods**, and **cross-language inlining** (0035.002) lets K beat safe Rust while keeping safety and `no_alloc` certification.

**Confidence:** High (85%) on architectural/measurement findings; Medium (65%) on the `burst` regression root cause without profiling.
