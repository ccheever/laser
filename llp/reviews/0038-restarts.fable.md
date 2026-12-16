# LLP 0038, Checkpoint selection during classification — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Restarts.95kna1/panel/restarts.txt, SHA-256 2277d8b2f8771bbdde99cf33289e856a0a89d63dbb8514f55f64d5843b4fcf08

**Verdict.** Port: **revise**, keep as an experiment, shipping Rust stays. Research section: **keep with the corrections below**. By reading alone (nothing was run), I found no reachable output or charge difference, but parity fails on time and storage.

**Reachable differences from shipping**
- **Bracket suppression, UTF-8, budgets, cancellation:** equivalent. `left_bracket`/`left_close` reproduce the depth-63 rule and `rposition`/`truncate`. No window splits a scalar inside its budget. The yielding charge lands on the same scalar. Scratch arrays and loans stay in synchronous functions.
- **Storage:** the first flag reserves `text.len()/64` entries. That is 16,400 bytes for `late` and `sparse`, and 65,536 for `wide`, four times its scalar need; the research omits `wide`.
- **Mixed fallback:** recording stops, but `plan` stays allocated until `read` returns, including through ASCII widening. No peak trial covers this, since all three mixed trials end in א and are non-ASCII.
- **Overflow:** +67% to +75% against shipping. After depth 64 every L takes the `#[cold]` `hide` call and `expand` tests a mask per scalar, where shipping does nothing.
- **Speculative work:** pass one now does bracket searches that shipping skips on input that ends mixed. The 63-slot bound is unchanged, but the charge probe cannot see it.
- **Failure mode:** K refusals become adapter panics (`expect`, `assert!`, `CLASSES[..]`). They are unreachable with the pinned table, but shipping has none.

**Rust comparison**
- **Matched Rust is not optimized Rust.** It re-validates each scalar with `from_utf8` on an existing `&str` and inherits the scratch-and-remap design, so it tests codegen only.
- **Where that handicap is absent, Rust wins.** On ASCII compact it beats K by 6% to 24%, with intervals excluding zero on five rows.
- **K's wins are portable.** The compact gain over shipping (−73% to −81%) is the SWAR predicate, and the cjk and emoji section gains are the merged class-and-bracket table.
- **Missing arm:** add idiomatic Rust using the same exception log over `chars()`.
- **Survey noise:** the duplicate-K control excludes zero on five rows and reaches about ±15%.

**Beating it, guarantees intact**
1. At depth 64, record one cutoff index and switch to the plain classifier; `expand` then only charges.
2. Return exclusions out of band as depth intervals held in `work::Parts`. This removes the worst-case reservation and makes dense cases cheap.
3. Remap classes through a 256-entry table, with no branch, bounds check or panic.
4. In compact, OR-reduce the whole window before branching, and use larger windows when work is unscheduled.
5. In `left_bytes` and `left_letters`, replace per-byte refusals with one ASCII precheck and a masked index.

**Ergonomics and syntax**
- Types distribute across grouped parameters but `edit` does not, and the error named a read-only output. Record it as a diagnostic fix, not a language change.
- Certifier-only guards (`i>=rows.len`, `size>4`, sentinel 65) cost a branch per scalar and cannot be tested.
- Magic numbers 31, 65, 137 and 4352 deserve names.

**Test gaps**
- `peak.sh` compares only fields 1–4, so peaks and call counts are ungated.
- The 12 memory inputs have no bracketed late-mixed case.
- Cut traces stop at about 1.3 KiB and 128 polls, with no ASCII bracketed late-mixed drop.
- The all-scalar block compare is always mixed, so nothing tests U+2329 closed by U+3009 on the pure path.
- No timing case covers dense unmatched closes followed by mixed input.

**Research corrections**
- "Discards the masks" should say it stops recording and retains the allocation.
- Add the `wide` result.
- "Follows a 64th opener" should say an opener at depth 63.
- Label the timings as a single-link, five-pair survey.
