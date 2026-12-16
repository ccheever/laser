# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrycode61.txt, SHA-256 9bd1e96e6e1b55c19ab14594e02369a31291d2a19116e24c3a78637b23029e47

**High — `laser-emit-c/src/machine.rs`, `register_block`.** The new execution tests exercise one input vector per block. None exercises the actual carry configuration of two tied vectors, two fresh vector outputs, two vector clobbers and two guarded bases. The supplied carry test only checks rejection of overlapping loans. Compile and run the linked `run` export against an independent scalar oracle at O0/O2/O3. Include asymmetric lanes, equal initial vectors, at least two iterations, overlapping immutable views, empty inputs and invalid lengths with unchanged destinations. Check all eight words per row. Lean cannot detect C register-binding or snapshot errors.

**Medium — `laser-syntax/src/compact/mod.rs`.** Removing the public `MachineOutput` export and changing `input_registers()` from `&[usize]` breaks downstream Rust callers, including scalar-only consumers. Retain a compatibility alias for `MachineOutput` and explicitly account for the accessor migration.

**Medium — `prove.py`, `MachineResult.lean`.** The numeric encoding now gives 16–31 valid lane meanings. Verify that `reg(s,"x")` rejects X16–31 before encoding. Canonical spelling alone cannot prevent an out-of-bank X pair from becoming a valid vector pair. Add standalone malformed-packet tests using `save` with X19/X18. Also test unused orphan and duplicate lanes so instruction failure cannot mask missing admission checks. The supplied symbolic offset calculation appears consistent for reversed and interleaved pairs.

**Compiler cost.** Moving lemmas preserves standalone concatenation costs. Measure generated script size, elaboration time, peak RSS and retained compiler bytes for scalar-only, paired-only and mixed batches against cae9942e. Build the imported Lean modules independently as well.

**.039 / Rust comparison.** `run` omits old-after reads and four difference chains. Its throughput cannot establish solver parity. Give optimized safe Rust the same compact layout, reverse schedule, validation, carry and independent accumulators. Measure shipping Rust separately, including preparation and conversion costs. Match target features, optimization and linked call boundaries.

K’s strongest opportunity is proving whole-run bounds once, retaining both vectors across iterations and combining paired stores with independent difference chains. Preserve preflight, exclusivity, fuel and failure behavior. Inspect linked backedges and merge paths, then measure real run-length distributions and integrated workloads before claiming a win.

Packet-only review. No execution or ratification.
