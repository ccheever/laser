# LLP 0049.014.003, Composed edits — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/clientrecheck137.txt, SHA-256 61947c08e3121e887c2ef7d9eb1a31e4b54689de62c5d55e4a43225548a61dae

**Overall:** No material soundness blockers remain in the client semantics, Lean proofs, or driver. The revision resolves vacuity, dummy arguments, multi-schedule link checks (`tree`/`early`/`rebound` with exact extension equality), and changed-quotation rejection.

**Minor gaps and simplifications:**
1. **`wide` is unguarded in `K.ret`:** `Client.wide` is checked in `Table.profiles` but never enforced by `K.ret`, which returns raw `Nat`. Return-width soundness relies on trusted IR typing and `clients.rs` routing `Return` by `v.ty() == U64`.
2. **Tighter top-level theorem:** `Table.through` uses `start d` and `readAt d b p` while `makerArgs`/`readerArgs` separately equate them to `Client.start`. Composing `Client.start` directly into `through` removes that indirection.
3. **Driver/CLI polish:** `changed_clients` mutates 4 of the 6 fields in `verify_parent`, omitting `source_words` and `direct_linked_words`. In `region.rs`, matching exact `args.len()` (`5 | 7`) is brittle if flags are reordered or combined, though consistent with existing `--value-input`.

**Trust boundaries (not blockers):**
`Client.start` omits `< limit`, `Fits`, and disjointness checks; ABI conformance, lexical loans, IR quotation, and `test-region` link inspection stay external as documented. Instantiating `Client.run` with `Prefix.verified.service` (rather than an arbitrary `Service`) is adequate because `Chain` witnesses `Direct.trial.agrees` at all `h-1` row calls.

**Rust & performance challenge:**
Withholding speed claims and separating K/Rust comparisons is appropriate. However, routing every row through guarded `extend` repeats already-proved length checks `h-1` times; realizing speedups later will require bypassing `extend` (or inlining/specializing `scan`) and measuring end-to-end against tuned Rust, including `query`.
