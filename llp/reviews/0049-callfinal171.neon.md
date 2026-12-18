# LLP 0049.019.007, Linked callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/callfinal171.txt, SHA-256 ebe3838da28be84be92cbec77c6939657f47cc1d31c682b689990317b1e83a44

**Verdict: No blockers.** The implementation, proofs, and tests match the revised RFC scope.

**Strengths**
- **`Run`, `scratch.kept`, `ReturnLink` (`Calls.lean`)**: Preserves `x18..x28` (including Darwin’s platform-reserved `x18`) and `v8..v15`, verifies initial `LR` alignment/range, and ties the outer return to `t.regs.r 30 = s.regs.r 30` with `t.sp = s.sp` and `t.saved = none`.
- **Caller inspection (`link.rs`, `caller.rs`, `caller.lean`)**: Restricts caller ops to 9 typed forms, enforces exact clobber equality, checks PC-relative signed 26-bit `bl`/`b` targets against `LinkedEntry.origin`, and verifies frame/spill balance in Lean (`decide +kernel`).
- **Second proof (`Other.lean`, `linked_caller_other_pair`)**: Independently proves `clamp`→`parity` across two register assignments (`x9`, `x13`) with zero inspector or library edits.
- **Testing (`tests.rs`, `compare.c`, `abi.S`)**: Covers 6 placement/schedule combinations, negative relocation/frame/clobber controls, dirty W-register high halves, and nonvolatile bank checks across 8233 differential cases. Workload-specific Lean stays under the RFC’s 400-line cap.

**Residual Limits & Rust Challenge**
- **Model boundaries**: `Saved` is a disjoint abstract bank rather than byte-addressed stack memory; soundness relies on `Separated`, trusted Mach-O extraction/parsing, and leaf models having no SP access.
- **Coverage**: Line proofs still cover only the four fixed producer cases (quantified over all `u32` queries), not arbitrary inputs.
- **Rust (`rust.rs`)**: `rustneon_fit`/`rustneon_hit` rely on unproved `unsafe` NEON intrinsics, raw pointer arithmetic, and `unreachable_unchecked()`, backed only by differential testing—and `compare.c` invokes them separately rather than as a fused Rust caller.
- **Build duplication**: `query` compiles the generated Lean certificate and tests recompile it as `Image.lean`.
