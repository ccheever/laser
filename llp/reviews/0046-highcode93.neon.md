# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/highcode93.txt, SHA-256 a865ec6656fad75b05861cd4ef1bd95c00de9fc6187201fd83bf50ae5e794467

### Compiler Review: Concrete Issues

1. **Shifted/dropped warning spans (`origins.rs`, `owners.rs`)**
   `rows.iter().zip(&lines)` assumes 1:1 alignment between expanded `rows` and physical `lines`. `expand_chains` splits `else if`, shifting `rows` ahead of `lines`.
   *Repro:* Place `else if x==2:` above `return x in (66,0x42)` on the last line; the warning maps to the wrong line or drops when `zip` truncates. `Expanded::borrowed()` also hardcodes `notices: vec![]`, dropping warnings if `owners` runs after `prepare_calls`.
   *Fix:* Lookup `lines.get(r.number - 1)` instead of `zip`, and preserve `notices` in `Expanded`.

2. **Unchecked nominal conversion (`positions.lsrk`)**
   LLP 0046.047.003 requires validating alignment, sentinel, and range before conversion, but `row(at:Word)->Row` does an unchecked `at.offset>>2`.
   *Repro:* `row(at:Word(offset:1))` silently yields `Row(0)`; `raw_digest`/`typed_digest` also alias a valid `u64::MAX` digest with error `ALL`.
   *Fix:* Validate inside `row`, hide `Row`'s constructor behind a checked boundary, and avoid in-band error sentinels.

3. **Block-loop edge cases (`groups.rs`, `statements.rs`, `compact/mod.rs`)**
   `offsets(t, &self.tag)` borrows `self.tag` immutably; unless `tag` varies per line, sequential `blocks` loops in one block collide on `{tag}end`/`{tag}cursor`. `offsets()` also fails to reject `id == "_"` (unlike `adjacent()`), and `rows.get(index+1)` misses a user `invariant` after a blank line if empty rows remain.
   *Fix:* Mint a per-loop tag, reject `"_"`, and skip empty rows before checking `invariant`.

### Challenging Rust Comparisons & Beating Rust

`positions.rs` is not apples-to-apples: safe Rust runs one pass using `as_chunks::<4>()`, a checked `Word::checked`, and `Option<u64>`, whereas K runs two passes (`links` + `flat`/`nominal`) with unchecked `row()` and `u64::MAX` aliasing.

K can beat shipping safe Rust with identical guarantees by amortizing `validated` proofs across multi-pass kernels (like `solve`) and combining Lean-discharged preconditions with private refined indices (`Row < values.len`), eliminating inner-loop `values`/`incoming` bounds checks and `Option` branches without `unsafe`.
