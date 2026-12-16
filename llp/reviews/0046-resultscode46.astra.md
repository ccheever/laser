# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/resultscode46.txt, SHA-256 f04e384ef650b956349ad99bf999c5deb238bdeedae1f5f0ae2d2d8b2e15d17b

## Independent correctness review

**High — Proof arity is self-reported.** `prove.py` derives `Program.arity` from `len(ids)`. Remove `opcode` consistently from `u64_fields`, `results` and `outputs`, retaining the instructions and write mask. The remaining two-field theorem can still succeed. Lean checks internal consistency, but cannot establish completeness against the original declaration. Bind the expected schema independently to the resolved source and test synchronized truncation. Keep the theorem scoped to the selected computation.

**High — Failure equivalence needs evidence.** The decoder rewrite changes `as_u8(desc>>8)` to extraction masked by `255` before narrowing. If narrowing checks overflow, descriptors with nonzero upper bits can change behavior. Establish the descriptor invariant or exercise those values against the original decoder. For views, test every short length, exact bounds and oversized inputs. Require identical failure status and unchanged sentinel output. Inject a wrong unused final field and verify differential rejection before publication.

**Medium — Benchmark mode selection loses information.** `--parts` overwrites the mode selected by `--forced`. Zero reported elisions alone cannot establish identical check coverage. Compare emitted check sites and failure behavior. `replay` selects early extraction exclusively, leaving late extraction without an equivalent differential mode. Removing four `no_alloc` certificates also requires separate ownership and allocation evidence.

**Parser and lowering.** Named-pair parsing handles `words`, and nominal validation plus field coverage looks sound. The early-clobber partition, snapshots and final publication look correct. Verify that `RecordLit.fields` is canonical declaration order before proof serialization. The six-register example ties every input. Add a mixed case combining an unchanged input-only register, changed nonresult input, separate outputs and late reads under pressure. Inspect linked instructions and captures.

## Rust comparison

The packet establishes no performance conclusion. Compare equivalent optimized Rust and shipping Rust separately, including integrated decoding and disassembly, identical workloads, validation, allocation costs, paired uncertainty and memory. Match symbol stripping for artifact comparisons.

K’s strongest opportunity is late extraction after width rejection, retaining compiler-visible range facts through portable masks and scalarized record consumption. Measure whether fixed registers and volatile assembly introduce moves or prevent optimization. Compare against equally optimized Rust with the same checks and rejection ordering.

**No ratification.**
