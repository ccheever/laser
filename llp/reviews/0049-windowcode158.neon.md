# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/windowcode158.txt, SHA-256 2c48ab63640d3aa2a4a2082bd48362be540cd1cdac9f94db37094de1270f3e75

**ARM Model & 135 Instructions:**
The partial AArch64 model is clean and accurate for the covered subset: bitmasks, signed/scaled offsets (`adr`, `ldur`, `ldp`), 32-bit `csinc`/`csneg`/`clz`/`lsrv`, `cmhi`/`cmhs`, and `addv` match AArch64 encodings and semantics, including unspecified upper 32 bits on entry. `Runs` is an inductive finite-step relation, so `linkedHit` genuinely proves termination and exact PC/control-flow replay against `words`.

**Preconditions, Overclaims & Issues to Fix:**
Preconditions are well-scoped: `¬i.ok` requires neither sortedness nor initialization, and comments honestly disclaim ISA/ABI/live-memory proofs. Three issues to fix before landing:
1. **Unstated callee-saved preservation:** `decode` restricts writes to `d < 18` and caller-saved vectors, so proving `t.r r = s.r r` for callee-saved registers in `correct` is trivial and closes an ABI gap.
2. **Dead premise (`Input.apart`):** Disjointness is structurally baked into `Env` (separate `read` and `result`), leaving `apart` unused; either drop it or document it as an external correspondence obligation.
3. **Model trust:** Validate `decode`/`exec` against hardware or QEMU on the 135 words plus single-bit mutation probes.

**Usefulness:**
High. One parameterized `halve` proof covering `far`/`near`/`early` schedules without path enumeration is genuinely reusable for out-of-order load experiments.

**Rust Comparison & Speed-Preserving Guarantees:**
Comparing against safe Rust conflates bounds-check overhead with proof value; `unsafe` Rust has the same unverified-precondition gap. To preserve speed with guarantees, enforce `Valid` at write time via an opaque prefix-line type (using `append`/`rollback` from `Prefix.lean`) so `hit` stays unchecked, and retain only the O(1) `cap`/`used` guard at FFI boundaries.
