# LLP 0049.017.009, Composition across modules — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bindcode170.txt, SHA-256 314a8f57820badfed2191e97c2192c61c2dcd3b1b48bf31a955e75c321ad8cff

### Correctness, Soundness & Missed Refusals

The proof architecture is sound for its fragment: `Consumer.lean` depends only on `Prefix.lean` (`LaserCheck.EditClient`) with standard Lean axioms, and `Binding.application` closes both providers A and B over `one` without rebuilding `Consumer.olean`.

**Blocking bugs (missed refusals):**
1. **Unchecked view aliasing in `clients.rs` (`Context::call`).** Unlike `edit_parent` (which enforces `order.contains(&slot)`), `Context::call` never rejects duplicate view slots. *Example:* an IR call `checked(src: dst, edit dst: dst)` exports without refusal, relying entirely on upstream borrow checking. *Remedy:* reject any duplicate slice `LocalId` in `Context::call` when at least one is `edit`.
2. **Weak root-module identity in `region.rs` (`project_question`).** Checking `m.name == path.file_stem()` matches by name, not loaded root identity. *Example:* a file `app.lsrk` importing another module named `app` can satisfy the check with the wrong module. *Remedy:* bind against the root module returned by `project::load` directly.

### Trust Boundaries & Limits (Non-blocking)

- **Trust boundary:** `test-region` replays only the flattened `local.lsrk`, not the linked multi-module binary. IR-to-Lean quotation, lowering, ABI, and linking remain trusted; `Binding.application` cannot catch a shared mistranslation.
- **Scope limits:** Loop-free, `u32`/`u64`/slice-only fragment; `--project-clients` forbids intra-module calls; `Falsify.lean`'s `published` theorem is a scalar surrogate, not an Ibex3 `decode_pcs` transfer.

### Tests & Simplicity

The 6 mutation controls in `check.py` and the CLI test are strong, but two gaps remain: `rebound` is only checked via leaf-digest inequality (add a negative Lean test where a pinned `image` theorem rejects `rebound`), and no test covers duplicate `edit` slots.

The implementation is small and readable. One minor hazard: `clients.rs` uses a single `self.sites.len()` counter to index both `_hooks` and `_imports`, which will misindex if a client ever mixes both. *Remedy:* maintain separate hook and import counters.

### Challenging the Rust Comparison & Improving K Performance

- **Challenge:** Comparing K's imported `last`/`split`/`checked` only against an equally segmented Rust schedule can flatter K by artificially blocking Rust's inliner and dead-check elimination. Conversely, comparing A vs. B confounds module-boundary cost with algorithm choice. Always pair: (1) local vs. imported K for each schedule, (2) matched-structure Rust, and (3) idiomatic tuned Rust free to fuse `last`+`split`+`checked` into one loop.
- **Performance without losing guarantees:**
  1. **Drop redundant guards via preconditioned entries:** `last` already proves `src.len <= dst.len` and `cut <= src.len`, yet `split` and `checked` re-check them. Exposing a verified internal entry whose precondition is discharged by `last`'s guards eliminates 2–4 branches per call.
  2. **Prefer schedule B + cross-module inlining:** B eliminates subview construction and the second call; inlining `checked` into `split` removes call/register-shuffle overhead while preserving the proved contract.
