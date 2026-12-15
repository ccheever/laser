# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode307.txt, SHA-256 52bf81723fe8f3ed31bf1df3ac245101a8ef62654db541fb7e0b2546f5e77239

### Bugs & Blockers (Prioritized Repros)

1. **Shift grouping misses common K forms (`compact/mod.rs`)**
   - **Repros:** `let ok: bool = x >> 2 == y`, `ok = x >> 2 == y`, `elif x >> 2 == y:`, `if x >> 2 == y: return true`.
   - `shift_grouping` only matches untyped `let`/`var`, `return`, and `:`-terminated `if`/`while`, dropping the suggestion on typed bindings, assignments, `elif`, and single-line `if`.
   - `parse(&candidate).errors.is_empty()` also suppresses a valid suggestion whenever any other line in the file has a parse error.

2. **Reordered records: 0-arg routing & alphabetical missing-field error (`constructors.rs`)**
   - **Repro:** `Pair()` on `record Pair: z: u32, a: u32`.
   - `args.iter().all(|a| a.label.is_some())` is vacuously true for 0 arguments, routing `Pair()` into `labelled_record`. There, `BTreeMap::first_key_value()` reports `missing constructor field 'a'` (alphabetical) instead of declaration order (`z`) or the arity diagnostic.

3. **Alias lock-root fragility & control-flow coverage (`loan_ends.rs`, `elaborate_stmt.rs`)**
   - **Repro pattern:** `let a = buf.as_slice(); let b = a; let c = b.tail(1)`.
   - `c`'s lock has `root: b`, not `a`, so `release`'s guard `locks.iter().any(|l| l.root == a)` cannot see `c`. Soundness relies entirely on `last[a] >= last[b] >= last[c]`; any unmodeled borrow of `b` would let `a` release prematurely.
   - `lower_scoped_body` is wired for `lower_block`, `ForCounted`, and `Match`; verify `SwitchInt`/`WithLock` don't bypass it and silently stay lexical.

4. **Test coverage gaps (`port_code.rs`)**
   - **Lifetimes:** Missing proof-only demands (`invariant`/`decreases` reading `v` with no runtime use in body), unused view (`let w = a.as_slice(); a[0] = 1`), `break`/early `return`, positive release inside `if`/`for`/`match`, Beam/`with_lock` staying lexical, and owner move.
   - **Records:** Missing non-Copy/`move`/`edit` rejection (`LSR0109`), Beam rejection, and reversed dual-trap control (`Pair(left: 0-1, right: 4/0)`).
   - **Shift grouping:** Only tests `return`; missing `let`/`if`/`while`, comments, and Beam.

### Rust Comparisons & Faster K

- **Challenging Rust comparisons:** Straight-line comparisons overstate parity. Rust NLL is CFG/branch-sensitive and allows sub-statement two-phase borrows, whereas K intentionally stays whole-statement and declaring-block scoped. Rust also reorders non-Copy moves directly into slots without forced temporaries.
- **Ways K could be faster while preserving guarantees:**
  1. Skip `capture_bound` for pure literals (`Int`/`Bool`/`Float`/`Byte`) in `labelled_record`—they cannot trap or observe edits, cutting IR temporaries and proof slots.
  2. Replace `BTreeMap`/`BTreeSet` in `loan_ends::schedule` with `LocalId`-indexed dense `Vec`s to avoid tree overhead during Tier-0 checking.
