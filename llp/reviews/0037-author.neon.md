# LLP 0037 writing K, first round — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0037.
**Input:** Laser-Ranges.CevLgD/panel/author.txt, SHA-256 203d38d90139bbba8408cfee56f08387a3819572a7d0cdf878bdbcb5a9ae6685

**Verdicts**
- **LLP 0037:** Revise (keep as research, tighten claims).
- **LLP 0037.000 (`write_next`):** Defer.
- **LLP 0037.001 (Lean diagnostics):** Approve with revisions.

**LLP 0037 — Premise, Claims & Performance**
The two-function sample overstates cursor-increment repetition: `roots` only needs `var n` for the `--prefix-output` pattern; natively `dst[j]=as_u64(j)` and `return dst.len` eliminate `n`. `boundaries` has six pairs, but one author across two kernels is weak evidence for new syntax.

Host-boundary costs dominate small inputs (`roots`: +82–84% at 0 bodies, +12–13% at 1–8) from FFI, `clear`/`reserve`, `u32` checks, and count validation. On `ascii offsets`, link order flips K vs `word` Rust (−2.4% to +13.1%), and returning `0` conflates empty success with refusal. Identical-IR sugar cannot close this.

To beat Rust while retaining guarantees:
1. Inline K and its checked prefix wrapper into Rust via `--thin-lto`, or coarsen the FFI boundary beyond `0..n`.
2. Keep verified/guarded range loops so LLVM vectorizes without per-element checks or fuel; stabilize code layout (alignment/PGO) against link-order flips.
3. Separate ABI status from count instead of overloading `0`.

**LLP 0037.000 — Defer**
Adding statement sugar after closed outcomes and single-field edits risks syntax bloat before testing a bounded-writer abstraction. `dst.write_next(edit n, x)` is verbose, hides `dst` mutation relative to `edit n`, and obscures pre/post-increment.

Hazards if trialed later:
- One-line `if`s emitting two statements must wrap in a block, not split the branch.
- `simple()`'s slice pattern needs paren-depth comma splitting for nested calls (`as_u64(j)`).
- Test `n == u32::MAX` overflow order and rejected value side effects.

Defer until a third client with recoverable capacity failure and a K-to-K call site inform a proper writer type.

**LLP 0037.001 — Approve with Revisions**
High value, low risk: `owner_cmd.rs` drops `strict_certification_errors` behind a boolean. Revisions:
1. Look up `fm.fn_id` by `f.id.0` (never slice-index) so mismatched masks cannot panic.
2. Properly JSON-escape paths/names in error output (avoid raw `format!` framing).
3. Test unmapped `fn_id`, generated owner helpers, multi-failure ordering, and unchanged `SunfishCache` keys.
