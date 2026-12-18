# LLP 0049.017.010.003, Following values across register choices — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/valuecode179.txt, SHA-256 4713fb6d2b5263b50e6201959a4a8745cfb8f5d0b77dacca06c53f33547797e0

**Progress (`Values.lean`)**
In `wp`, target-only `.pure` steps reset `progress` to `false` (`wp l r cut n false i s k u`). If the source already stepped (`progress = true`) and the target then executes a pure instruction to reach a cut, `progress` is clobbered and the cut falsely fails.
*Fix:* Thread `progress` (`wp l r cut n progress i s k u`). `expose` still starts at `false`, so source progress before any cut remains sound.

**Frame & Publication (`ValueEdit.lean`, `Reorder.lean`)**
`replace` and `Willow.Correct` accept any `allowed : Frame` with `allowed.check r = true`, without checking that `allowed` stays within the C ABI caller-saved set (`x0..x18`, `v0..v7`). A proof could certify a routine that clobbers callee-saved registers (`x19`, `v8`) while still passing `Correct`.
*Fix:* Require `allowed.subset abiCallerSaved` in `replace`, `Correct`, and `Linked`.

**Semantics (`Values.lean`, `ByteAccess.lean`)**
`both` requires `a = u` on `.read`, preventing base-register reassignment because `Permission` is keyed by physical register index. Also, `Certifies` proves only existential forward simulation; target determinism is unproved.
*Fix:* Key `Permission` by logical view/provenance (or carry a base-register map in `Cuts`) to allow base-register moves without weakening permission checks.

**Rust Comparison (`recovered.rs`, `cursor.py`)**
`recovered.rs` is compiled without `-Ctarget-cpu=native` (unlike Willow), and `recover_u32`/`recover_usize` share `recovered.o`, coupling their 64-byte placement. `recover_u32` also mixes a `usize` loop index with `u32` `pc` (`code[pc as usize]`), risking extra bounds checks. With `recover_walk`/`recover_u32` medians spanning 0.990–1.024, this comparison is unresolved.
*Fix:* Compile each Rust control into a separate `.o` with matching `-Ctarget-cpu` and independent 64-byte placement.

**Speed (Unchanged Guarantees)**
In `recover_walk`, maintain `remain` inductively (`subs remain, remain, width`) instead of recomputing `sub remain, len, pc` and `cmp pc, len` every iteration. This removes one loop instruction while preserving exact access order, bounds, and exits.
