# LLP 0049.014.003, Composed edits — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/clientcode137.txt, SHA-256 338f9fb1320eb9385a7244286c29ad075b13c8280bfb9f5c9ac3ba7913b68897

**Verdict:** The composition is convincing for final-state correctness. I would narrow the call-count claim and strengthen the verification controls before accepting the RFC.

1. **High — `Chain` does not establish the exact invocation count.** `Chain.next` records one successful loop iteration and an independent `trial.agrees` fact. It does not record how many calls occurred within that iteration. A duplicated scan over identical views could produce the same final heap. `Reached` also existentially chooses its starting state without requiring reachability from initialization. The current quoted body visibly contains one call, but the theorem does not capture that property. Either qualify the claim or add a structural single-call lemma and connect the chain’s starting state to the actual first-row execution.

2. **Medium — Mutation controls can pass for incidental proof failures.** `changed_clients` accepts virtually any first error within the expected theorem, including tactic exhaustion or simplifier failure. Add executable counterexamples against changed quotations before checking proof rejection. The mixed image’s rectangle `⟨0,0,1,1,0⟩` should return 1 originally and 3 under the first-store mutation. The existing interior red sample cancels first-row errors through inclusion-exclusion.

3. **Medium — Schedule coverage can silently shrink.** `run` accepts an empty replacement list or duplicate schedules while advertising three independently checked links. Assert the expected schedule identities and distinct linked-body hashes.

4. **Low — Client profile filtering is inconsistent.** Unlike `profile`, `client_value_input` omits `f.validated` and an explicit return-type whitelist. Reject unsupported profiles directly, particularly if validation introduces obligations absent from the quoted commands.

**Trust boundaries:** `Connected.service` is a sound simplification. Successful invocation carries evidence for the actual heap and forwarded views, and `build` establishes completion. The separate `Filled`/`retains` consumer contract is particularly strong. The executable samples evaluate the supplied expectation function. Machine correspondence comes from the imported theorem. Ownership, quotation, and ABI assumptions remain appropriately separate.

**Performance:** No runtime improvement follows from this extension. Benchmark hoisting redundant row guards and specializing the first row against equally optimized Rust, including integrated construction, query throughput, memory traffic, and narrow/tail-heavy images. Keep shipping Rust until paired measurements establish parity.

Static review only, as requested.
