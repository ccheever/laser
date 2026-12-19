# LLP 0049.017.011, Composition by contract, round 2 — Fable

**Family:** Fable
**Provider/runtime:** Anthropic Fable via Claude CLI, claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same draft and evidence. Fable reviewed in a fresh session and also authored the RFC.
**Input:** Laser-Ibex3.M7rKdG/panel/contract195.txt, SHA-256 0c3a038623c91af5901a27d9f070d23ab760115ed3545ec6b120e28fad303d10

**Verdict:** the narrowed experiment is sound and worth running as library-only work once the first two items below are fixed. This is not ratification; I read only this packet, and `Epilogue`/`Cpu` shapes are inferred from their uses.

**Blocker: step 2 is not a third transport.**
- Spill and reload changes `caller.ops` only and reuses the reg6 carrier, so "no edit to a shared definition" passes trivially and step 4 counts nothing.
- It will probably trip anyway for an unrelated reason: `Supplies` and `bridge` fix `base+16`, `saved = none` and `b.mem = mem`.
- Use the preflighted x7 writer (copy x6 to x7, zero w6) instead; it is provider-side.
- Required matrix: on the baseline writer, cell and reg6 pass and x7 is refused; on the x7 writer, cell and x7 pass and reg6 is refused.
- Count the `badPC=28` fix in `FeedEntry.lean` as a shared edit.

**Correction: `Carrier` needs a law.**
- As sketched, `base` and `value` are bare hypotheses with nothing tying them to `exits`.
- `bridge` gets x6 from `packet` and x5 from `kept` today. A split-free `bridge` needs a field proving that exit evidence, frame and publication imply `base ∧ value`.
- Negative test (vacuous): an instance with `value := False` proves `Supplies` vacuously and must fail to yield `billed`.
- Negative test (liar): trivial `exits` with reg6's `value` must have an unprovable law on clear-reg.
- Each real instance should re-derive `billed` (27) as a non-vacuity witness.

**Row 1 is unreachable as written.** x5 is not a declared clobber, so `frame.bank` restores it, and the preflight already shows early rejection. To get the refusal at `ldr w2,[slot,#0]`, the writer must declare x5 clobbered. Also say whether altered writers are parameters or separate image builds, since that changes the rebuild count.

**Counterexample for row 5.** Empty `edges` with `used=0` (or capacity 0) returns `ok` with `pack 0 0 = 0`.
- The `x6 == 0` branch therefore holds both arms. A client treating it as `reject` returns price all-ones where portable gives 0.
- Accept only the nonzero branch, and add the zero-branch client as a refused row.
- Row 6 discriminates only on the clear-reg writer, so name it.

**Stop rules.**
- Stop if a vacuous instance yields a client theorem.
- Stop if shared code mentions `pack`, `publishedEnv` or a register number.
- Replace the final conjunctive rule with a budget fixed before running: one new file, zero edits elsewhere.

**Rust challenge.**
- **Register carrier:** no K advantage. Non-inlined Rust `feed -> u64` already returns in x0.
- **Extents:** no K advantage either. Safe Rust can return the live prefix as `&[u32]`, and `fare(&[u32])` then has no guard or bounds checks across a non-inlined call. That should be the matched comparator.
- **Where K could win with the same guarantees:**
  - Uninitialized trail storage with a verified published prefix, where Rust needs `unsafe`.
  - A private multi-exit convention: `invalid` goes straight to the reject continuation, and `ok` enters a guard-free `fare` with the count and end pointer still in w4/x9, so there is no status test or reload.
- **Claim rule:** inlined Rust gets both of those. Claim a win only against LTO-inlined Rust, or where the brief requires a replaceable provider.
