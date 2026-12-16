# LLP 0035 guarded record reads — Fable via Claude CLI (fable, Anthropic plan)

**Date:** 2026-12-12
**Method:** Independent read-only design review, one pass. The same packet went to every reviewer for this stage. Review predates the final revision.
**Input:** Laser-Field-Proofs.8iGyFi/panel/fields.txt, SHA-256 `a7b5b3608b18f3a3e24da492d20b9383c3c675f34cf2a40df85f28b3f8b6d92f`
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Choice: C, reshaped, plus A's diagnostic. Not B as the default. Confidence about 65%.**

**Why not B**

1. **The fix sits two layers from the defect.** The defect is the translator treating every projection as a fresh opaque value. B instead rewrites executable IR for every backend, certified or not. A missed kill becomes a silent stale read that the interpreter, the C backend and Lean all agree on, so cross-backend comparison cannot see it. Option C confines that mistake to certified sites.
2. **B rebuilds what Lean's IR already has: assignments.** Model each scalar field of a non-escaping Copy record as a variable: a field write assigns, replacement assigns every field, a may-mutate boundary havocs. Checked semantics then handle branches and joins. Trusted lowering gains no dominance or join logic, and TypedIR stays untouched.
3. **The guard trigger creates approval cliffs.** `if deferred and refs.count==0` reads conditionally, so nothing is snapshotted and 0/N returns silently. A's diagnostic is needed under any option.

**What flips me to B**

The purity premise covers direct locals, but `edit refs` is caller storage behind an exported ABI. How is a scalar `edit n: u32` modelled today?

- **As an assignable variable:** host exclusivity is already load-bearing, and C adds no axiom.
- **As an opaque value per read:** C makes `no_trap` depend on exclusivity. B does not, because the code really reads once. Then B is right, scoped to by-reference receivers.

If B proceeds, differentially run pre- and post-pass TypedIR in the interpreter on generated programs. The oracle covers only three functions.

**Rust comparison**

- **Approvals are not speed.** Release Rust has overflow checks off by default, and LLVM folds explicit checks behind these guards. Clang probably folds K's unapproved checks too. Add the 0/3 direct spelling as a third machine-code arm. If the text is identical, as I expect, B is performance-neutral.
- **Aliasing:** Rust's `&mut` already carries noalias, so forwarding recovers at most what Rust has.
- **Prior evidence:** cutting the finish wrapper from 31 to 20 instructions was unmeasurable, so this cannot resolve the checked-Rust intervals.

**Beating Rust**

I see no route through this proposal. The credible route is facts safe Rust cannot state: Lean-proven postconditions, such as `remove` implying `next.count==0`, emitted as assumptions in generated bindings. They delete host branches even without LTO; Rust needs `unsafe` to say the same. That needs postcondition proofs and a separate RFC.
