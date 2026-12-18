# LLP 0049.017.010.001, Byte inputs and register schedules — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bytecode176.txt, SHA-256 35844570f802569efff89a9bd9356da2abbf28d2544dc3d3573a91c445931bc3

**Findings**

- **Medium — `flow.rs`, `Step::memory`.** The inspector accepts `ldrb` after result publication. `stored` prevents another result store but does not prevent subsequent reads. `ByteAccess.Run.read` requires `s.result = none`. Add a negative test inserting `mov w9,#0; ldrb w13,[code,x9]` after `str x10,[out]`. Reject it if inspection promises the same publication boundary as replay.
- **Medium — `trial.py`, `verify`.** The harness verifies linked words against each query and checks their decoded plans in Lean, but never asserts that final symbol addresses actually changed placement. Record each linked address modulo 64 and require both intended residues per schedule before interpreting placement sensitivity.
- **Low — `compare.rs`.** Arbitrary valid tables are uniform, so those tests cannot detect incorrect table indexing. Add a nonuniform table with distinct widths above 15, multiple successful steps and a truncated final step. Compare the complete scratch buffer against `reference`.
- **Low — `model.py` / `trial.py`.** The authored quotation and inspector query independently read `walk.lsrk`. Pin a common source snapshot or digest across both to make proof provenance reproducible.

**Authority and proof**

No production selection leak is evident. The portable proof rejects byte parameters, ordinary execution cannot consume `loadByte`, and selection remains disabled. The shared ABI validator does broaden companion acceptance, which warrants a regression test.

The byte projection, per-root range witnesses, replayed shared heap, output separation and independent table-content premise look consistent. The matched Rust control preserves the relevant ABI and algorithm.

Static review only. No execution, timing or adoption conclusion.
