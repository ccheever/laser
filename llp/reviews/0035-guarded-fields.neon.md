# LLP 0035 guarded record reads — Neon via OpenRouter (google/gemini-4-neon)

**Date:** 2026-12-12
**Method:** Independent read-only design review, one pass. The same packet went to every reviewer for this stage. Review predates the final revision.
**Input:** Laser-Field-Proofs.8iGyFi/panel/fields.txt, SHA-256 `a7b5b3608b18f3a3e24da492d20b9383c3c675f34cf2a40df85f28b3f8b6d92f`
**Redacted:** No substantive redactions. Trailing whitespace normalized.

### Fundamental Issues with Proposal B

1. **TCB expansion and miscompilation risk:** Adding a custom alias, kill, and join-point CSE pass to shared `TypedIR` turns a Lean-lowering limitation into a trusted transformation affecting C codegen, the interpreter, and caching. Because `TypedIR` lowering is trusted, any missed mutation path—across `edit` parameters, nested field writes, short-circuiting, or unfamiliar effects—causes silent stale reads across every backend.
2. **Brittle, non-local certification UX:** Snapshotting only unconditional `if`-guard reads creates an opaque rule. Minor, semantically equivalent edits (reordering an `and`/`or` guard, factoring into a helper, or using a different branch form) will abruptly flip arithmetic approvals from 3/3 to 0/3.
3. **Wrong architectural fix:** `TypedIR` should not absorb ad-hoc verifier workarounds. Note that Alternative C (CheckIr-only tracking) still places the same alias/kill analysis inside the verification TCB—where a bug falsely certifies `no_trap`—while letting C codegen and the verifier disagree on load count.

### Challenging the Rust Comparison

LLP 0035’s only clear wins over shipping Rust (−8% on burst) came from an algorithmic change (single directory lookup), which improved Rust even more (−9.7%). Against matched checked Rust with one lookup, K achieved no reliable win. Worse, near-parity relied on non-default cross-language ThinLTO, forced inlining, and Armv8-A target overrides; default K native archives remain slower. Large benchmark jitter (Rust self-comparisons spanning ±7% on Large) further undermines parity claims. Proposal B will not narrow this gap because LLVM already CSEs Rust’s field loads.

### Outperforming Optimized Rust Without Weakening Guarantees

- **Proof-backed codegen:** Feed Lean-verified facts (`no_trap`, value ranges, and refined state invariants excluding invalid states like `(0, queued)`) into LLVM via unchecked ops and `__builtin_unreachable` assumptions, eliminating branches and bounds checks that safe Rust cannot elide without `unsafe`.
- **Whole-subsystem compilation:** Keep hot state machines and container lookups in one K compilation unit to eliminate cross-ABI struct copies, call barriers, and redundant lookups that Rust’s borrow checker or FFI boundary impose.

### Choice and Confidence

**Choice: Alternative A** (keep explicit `let` snapshots and add targeted diagnostics pointing uncertified field arithmetic to a local binding). It adds zero TCB risk and keeps certification predictable until K invests in general, sound field-state modeling rather than an `if`-guard hack in `TypedIR`.

**Confidence: High (85%).**
