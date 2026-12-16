# LLP 0037 writing K, first round — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0037.
**Input:** Laser-Ranges.CevLgD/panel/author.txt, SHA-256 203d38d90139bbba8408cfee56f08387a3819572a7d0cdf878bdbcb5a9ae6685

**Verdicts:** 0037 revise; 0037.000 narrow trial, low priority; 0037.001 accept and do first.

## LLP 0037 — revise
- **Unsupported figure:** "eight reused slots add about 1 ns" is not in the supplied table, which ends at `reuse 0` (+0.76 ns, +82%). Fresh 8 is +1.7 ns. Cite the row or restate as a fixed ≈1 ns boundary cost.
- **Contradicts 0036.004's gate:** `--guard-ranges` needed ≥10% over checked K in both series and got −5.3%, then +9.2%. `krange` is indistinguishable from `kappend` on roots. Withdraw that trusted, unproven recognizer rather than "keep the existing flags".
- **Weak diagnostic evidence:** `series` is a one-function module, so "find the right function" is undemonstrated. It also has an unguarded `dst[0]=88` and an overflowing `value+(j+1)`.

## 0037.000 — trial narrowly
The premise is pattern frequency, not an observed missed-increment defect. The fragile part stays untouched: the capacity reservation (`n>=offsets.len-1`) that protects the final write. Plain `dst[n]=x` remains legal, so intent stays ambiguous without a lint.

Keep `write_next(edit n, x)`. Reject `dst[n++]=x` (ordering against right-side `n`) and `put` (hides the advance). Add these tests:
- A one-line `if`/`else` where the increment must not escape the branch.
- The 0036.004 recognizer and Beam hash treat both spellings identically; source maps differ, so define "identical".
- `edit`-parameter and field cursors are rejected.
- A mutation study: delete, duplicate or reorder lines in both spellings, then count survivors of compile, Lean and tests.

## 0037.001 — accept
It adds no new trust. Revisions:
- Look names up by `fn_id`, never by position.
- A failed cutpoint forces `no_trap` and `bounds_eliminated` failures, so print the cutpoint first and mark those as derived.
- Reuse the `repair_queue` function and span that verification already emits.

## Performance against Rust
- **Shipping Rust:** K wins in both link orders (−21%, −14.5%).
- **Word-tuned Rust:** −2.4%, then +13.1%, so unresolved. K moved 1376→1597 ns while Rust baselines moved under 1%, which points to K code placement.
- **Roots:** K cannot win here: +84% at zero bodies, +12–13% fresh at 1–8, parity beyond.

To win with guarantees intact:
1. Pin hot-loop alignment in emitted code and gate on the worst of three link orders.
2. Inline the boundary via `--thin-lto` so `try_from`, `reserve`, `expect` and `assert_eq` fold.
3. Fuse `all_ascii` into the write loop; Rust also scans twice. This requires relaxing "suffix untouched" to "unpublished spare capacity is unspecified on refusal", a deliberate contract change.
4. Measure full calls with a reused buffer sized `len+1`, skipping Rust's allocation and `chars().count()` pass. Give Rust the same reuse.
