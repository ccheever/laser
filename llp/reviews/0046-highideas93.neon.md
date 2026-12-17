# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/highideas93.txt, SHA-256 b2f32628353ef19fa7bce7bf62e4f5dd0e41b17424f191c056c6f462731d5acf

**Research corrections & Rust challenge**
Two packet gaps need correction: (1) `statement` lowers `while` with reads into `while true` *only* when `!contracted`, so adding an `invariant` silently changes short-circuit lowering; (2) `decode_all`/`cache_use` use dummy `for i in 0..<code.len` loops because `while pc<code.len` lacks termination sugar, which `for _` only hides.

The Rust comparison is skewed. Direct K beats Original Rust by 18–21%, yet trails Matched (3.4–5.8%) and Specialized Rust (14.1–19.1%) while paying unelided indirect bounds checks (`validated` does not guarantee removal), mandatory widening, and manual 4-lane scalarization (`m0..m3`). Safe Rust cannot exploit cross-slice invariants (`valid(graph,edges)`) without `unsafe`. K can beat safe shipping Rust with identical guarantees by turning `validated` facts into guaranteed bounds-check elision on `incoming[a]`/`edges[k]` and emitting vectorizable fixed-width lanes. No ratification.

**Proposals**

1. **Stepped & reverse `for` (everyday authoring)**
*Syntax:* `for i in lo..<hi step k:` and `hi..>lo step k:` (const `k>0`).
*Lowering:* Desugars to `while hi-i>=k` / `while i-lo>=k` with auto-emitted `invariant lo<=i and i<=hi`, preserving trap order. Replaces manual loops in `valid`/`solve`/`thin`.
*Reject:* `step 0`, non-const `k`, mutating `i`.
*Withdraw:* Auto-invariants fail Beam proofs or regress codegen.

2. **Proof-carrying `Strided[T,K]` and `Idx[s,K]` (general tractable design)**
*Syntax:* `Strided[T,K]` (`len%K==0`) and `Idx[s,K]` (`<s.len`, `%K==0`), built via `validated` facts; `.row()` maps stride `K` to `1`.
*Lowering:* Erases to `Slice[T]`/`u32` (zero ABI cost); verified indexing elides bounds checks. Binds graph units once, preventing `wide`/`compact` mismatches.
*Reject:* Cross-stride indexing without `.row()`, unvalidated construction, resizing slice under live `Idx`.
*Withdraw:* Backend fails to elide indirect checks or proof time doubles.

3. **Fixed-width `Lane[T,N]`**
*Syntax:* `Lane[u64,N]` with `load`/`store`, elementwise `| & ^ ~`, `.any_nonzero()`.
*Lowering:* Single `off+N<=len` check; lowers to `N` SSA scalars or `<N x T>` vectors (`N=1` matches `thin`), unifying `solve` and `thin`.
*Reject:* Non-power-of-two `N`, mismatched widths.
*Withdraw:* Worse register pressure than Specialized Rust.

4. **Typed-AST predicate & guard lowering**
*Syntax:* Unchanged (`in (..)`, `a<=x<b`, `if ...: return expr`, `while`).
*Lowering:* Replace token `expand`/`statement` hacks: bind impure receivers once, allow multi-token `return` exits, unify `while` short-circuiting regardless of `invariant`.
*Reject:* Impure expressions in invariants, duplicate `in` literals.
*Withdraw:* Breaks existing Beam short-circuit proofs.
