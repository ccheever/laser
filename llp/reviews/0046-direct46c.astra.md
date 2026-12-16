# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46c.txt, SHA-256 ac42294deb84861557a56a581ed42a5a5260e8c572f039d13d7c23cad00760ac

### Remaining blockers

- **Exported hints currently disappear.** `small_helper` rejects exported 40-byte results, and `emit_fn_sig` ignores `inline_records` for exports. Separate named selection from heuristic eligibility and attribute emission from linkage. Test both declarations and link an independent ABI caller. Explicitly permit and recheck `certify no_alloc`. Reject indirect recursion and unanalyzed tail calls.

- **The experiment changes multiple call sites.** `decode_inst` also has test callers. Document function-wide selection, enumerate affected callers and verify the timed `decode_all` edge using compiler remarks and linked disassembly. Diff generated C and build commands, holding every setting except the attribute constant. Measure linked text growth and stack use.

- **The 0.98× result leaves parity unresolved.** Run .004’s paired protocol against equally optimized safe Rust with unrestricted inlining, an ABI-matched control and shipping Rust separately. Match check masks, initialization, failure behavior and consumption. Require the interval bound on both applications and retain the independent PC-column gate. Report integrated disassembly and retained memory.

### Next performance experiment

Inspect whether inlining eliminates the temporary row and its copy. If either survives, specialize the batch loop to validate opcode and width before capacity, then construct directly into the exclusively borrowed destination. Preserve error precedence, initialized suffixes and complete earlier rows. Give optimized Rust the same opportunity. Compare linked stores, spills and integrated timings.
