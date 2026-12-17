# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/loancheck76.txt, SHA-256 acf74f3ab9040a67e436363bfeb47e957f621417ee2d08abdba4536f62c0faac

**Verdict.** The field rule looks sound for the supplied handler under the stated premises. I see one concrete defect in the general exit checker and two important proof boundaries.

- **Exit predicate.** `.maximum` accepts `add sp, xA, #1` followed by `cbz xzr, exit`. Both destination fields encode 31, but the branch always succeeds. Reject `dst w == 31` unless `checkWord` independently excludes it. This breaks exact predicate correspondence, though it cannot admit an unsafe fallthrough.
- **Semantic premises.** `Run.check` assumes semantic validity of justified bounds and low bits, including facts obtained through `reloads`. Consequently, `completedAt` alone cannot establish the soundness of those reloads. Close this dependency by simultaneous induction over execution prefixes, or supply an independent realization of `Run.check`. If `reg` denotes full X values, W comparisons alone also require narrowing evidence. The pending W load supplies it here.
- **Initialization.** `loanOK` checks scan movement by static PC order. Establish that execution cannot reenter `init` after advancing the scan, or independently prove `Run.start`. The supplied handler has no such backedge.

**Count and exits.** Here the original even word count `n` gives `n/2` debits and an eight-byte stride, covering exactly `4n` bytes. Signed 128-bit arithmetic is adequate, provided the omitted adapter checks that identity against the original count before narrowing. The generic odd test establishes divisibility by two only. Require `clockOK` to restrict nonunit strides accordingly or prove stronger divisibility. The immediate debit-to-exhaustion rule and opposite-edge empty grant look correct under the stated clock checks.

**Faster K route.** Vectorize validation using deinterleaved index loads, accumulating unsigned maximum and OR of low bits, with a checked scalar tail and explicit empty case. Preserve complete validation before table access. Compare against optimized Rust with the same vectorization opportunity, malformed-input behavior, immutable views and validation costs. Measure integrated throughput and memory traffic across cache sizes and rejection positions. No speedup is established yet.
