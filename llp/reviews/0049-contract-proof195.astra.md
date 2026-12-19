# LLP 0049.017.011, Composition by contract, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/proof195.txt, SHA-256 8a8ccd5b7e373e95a0738a0240e888088c3b6bc61022465b2d1906e008ae8e4e

**Blockers**

1. **`Guards.lean` proves the wrong guard width.** `arms` equates `reg` with the low cell on success, but the RFC’s `x6 != 0` tests the full register. A successful `pack 2 0` has nonzero x6 and zero live count. Conversely, low-word zero alone cannot exclude a reject with nonzero upper bits. Model the full register, compare `W reg` with the cell for forwarding, and require full-register zero evidence for rejection. Add a consumed-but-empty success witness.

2. **The constant-carrier refusal is incomplete.** `Ground.constantFails` establishes a reachable failed test, but never attempts or refutes construction of the checked exit certificate. Prove `¬ ∃ ep : Epilogue, ep.test = seven.test` using a reachable exit and the relevant execution uniqueness result, or add an isolated negative certificate build with a positive control.

3. **Negative replay can pass for unrelated proof failures.** `replay.sh` accepts `sorryAx` on the expected declaration after any elaboration failure. For lost-slot cases it does not independently require clean `delivery`. Separate the obligations, verify successful predecessors and expected diagnostics, and check the exact axiom sets for `guardEdges`, `zeroIsAmbiguous`, `nonzeroReject` and `changedHigh`.

**Soundness and extensibility**

The central construction looks sound within the supplied model. `Handoff.checked` ties delivery to the projection, `Supplies` quantifies independently over returned banks and memory, and unconditional base preservation prevents carrier-induced vacuity. `bridge` uses no transport split. The reported freeze and `billed` witnesses support the narrow extensibility claim.

For reproducibility, retain frozen-file hashes, exact per-transport proof-line counts, generated fixture diffs, toolchain identities and individual warm-rebuild samples. The packet cannot independently establish the freeze chronology or reproduce the reported timings.

**Rust comparison**

The cited portable Trail and shipping Ibex3 figures establish neither a matched Trail handoff comparison nor a speed opportunity attributable to this library. Compare optimized LTO Rust with a validated prefix and separately measure shipping Rust on identical integrated workloads.

A promising K experiment is maintaining the fare incrementally on append and pop, initializing from the existing live prefix. Preserve ordered writes, capacity stops, rejection and receipt semantics. Give Rust the identical optimization and measure paired runtime, uncertainty and memory costs independently of proof rebuilds.

The draft experiment remains incomplete against its stated refusal and guard requirements.
