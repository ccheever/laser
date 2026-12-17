# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/codeplus98.txt, SHA-256 0a64f6da6a16651b1937a7699291ea12a8ca219d236e70441d5f70d723503442

**Source/placement binding**
- `credit.rs` derives `requestedUses` and `programs` from the same untrusted `Region` AST (`chunk_by` line). Lean checks `programsOK` against `image` and `requestedUses`, not `.lsrm` `op` definitions or the listing digest; dropping or shifting a `use` onto identical words passes.
- `check_channels.py` scrapes `sideWords`/`centerWords` from `query region --json` (`i+1:i+7`), never tying them to the `RegionCredits` image or linked binary.

**Arithmetic evidence**
- `Channels.lean` defines ad-hoc `step`/`half` semantics unlinked to Pilot or ISA models, proving equivalence to mathematical `desired` rather than `stereo.lsrk`'s wrapping `u32` `mix`.
- Proof stops at the six-word `stages.lsrm` core; the scalar tail, memory ops, loop, and `transpose_tiles` remain unproved.

**Rust comparison & beating Rust**
- `#[inline(never)]` controls flatter K; shipping Rust inlines, specializes constant `mode`, and avoids FFI marshaling. Even so, K is ~2.7× slower on small tails (`n=7`), trails Rust `neon` (`vld4q`) by 1.19–1.34× on aligned tiles, and fails its own `≤1` upper-bound rule (`1.0002` at `center,480`).
- To beat shipping Rust with equal guarantees, K should exploit proof-carried contracts: fuse multi-stage loops to cut memory traffic, hoist alignment, disjointness, and mode checks across calls, inline verified kernels, and admit proven `ld4`/unrolled schedules with overlapping vector tails.
