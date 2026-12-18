# LLP 0049.017, Composing checked operations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/opencode148.txt, SHA-256 6d38456c6a944f4b1179943eb17a2868ba2d0076871428624c59ca2ab21517d6

## Verdict

**Hold for two verification gaps.** I found no definite unsoundness in the generated binding theorem or the supplied triples equations. The implementation looks suitable for an experimental export once the missing independent checks land.

### Blocking

1. **The tests do not establish independent site semantics.** In `context.rs`, both `score` fields bind to `fn0_1 run fuel`. Consequently, replacing the first invocation with `run.site1` preserves `binding` by `rfl`. The current substring assertions could also survive that mutation because the checked `run.site0 (BitVec.ofNat 64` belongs to `plain`. Require an independently authored Lean equation for `score` quantified over arbitrary, independently failing providers. Exercise swapped sites, duplicated sites, changed actuals, removed guards and the false equal-length substitution. Repeat with nested turns and a relay. This is the RFC’s central acceptance criterion.

2. **The newly accepted ordinary fragment lacks an independent semantic regression test.** Both traversals share `body.rs`, so identical mistakes survive substitution and dispatch transfer. Compare against Pilot on empty, unequal, nonmultiple-of-three and valid inputs, including `0xffffffff`, overflowing products and wrapped accumulation. Check short secondary slices, failed invariants and rejected changing bounds. The supplied Pilot loop charges each entered iteration, whereas `iterate` additionally needs fuel for the exit observation. Nested calls receive fresh bounds. Test these distinctions explicitly and compare successful results with sufficient fuel. Do not claim equal Pilot fuel accounting.

### Important follow-ups

- **Graph isolation and stability.** Saving `used` and separating `Live` look correct. The mutable `opening` flag nevertheless relies on every dependency already being cached. Assert that invariant during opening. Test reordered roots, unrelated private declarations, additional modules, repeated imports and simultaneous frozen/live graphs. Verify qualified theorem names and root-specific JSON mappings.
- **Existing exports.** Lazy `views32.lean` inclusion and disabling opening for frozen references preserve the intended separation. Add byte comparisons against pre-change ordinary u64 Lean exports and frozen reference IDs. Comparing opened and closed archives from the same compiler cannot detect a shared regression.
- **Narrowing.** `List (BitVec 32)`, guarded lengths, checked indexing and unsigned widening are appropriate. Arbitrary `Option Nat` providers can still return out-of-range indices. State admissibility explicitly in client laws wherever such results matter.
- **Coverage.** Add the real bitmap client, differing implementations, unreachable selected blocks and malformed option combinations. Move platform-independent emitter tests outside the macOS/Arm64 gate where practical.

The patch shows no mask or codegen changes. Its defensible result remains generated-model option equality at specified fuel.

Static review only. I ran no tools or tests.
