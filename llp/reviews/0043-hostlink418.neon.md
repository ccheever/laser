# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostlink418.txt, SHA-256 1a817a7cbbad8c945f3ec197adbd9b36c4c10197b64ce760f601d9b49385430f

**Verdict:** A narrow, unratified prototype of **.000–.002** is justified solely to test sibling-record sharing under the withdrawal gates; **.003**’s polling driver does not justify compiler changes.

**Objections:**
- **.000:** Clearing `extern` tokens before `SourceMap` creation risks shifted diagnostics; unify `has_host` with parser dispatch so non-host routes refuse consistently.
- **.001:** Threading target width through `elaborate_sources` without perturbing ordinary/owner parallel waves is underspecified; `read_source` hardcodes owner errors, and `$host`/sibling collision checks must precede unused accounting.
- **.002:** Raw native/Wasm instruction comparisons across relocation can fail from symbol-length noise; import-order sensitivity still churns binding keys.
- **.003:** `local.lsrk` rebuilds/copies `TypesetParagraph` per call and poll, duplicates Rust’s `self.state`, and drops `read` on `reply>2`.

**Rust comparison & K speedups:** The opaque no-LTO C-ABI Rust control flatters per-poll crossings, while shipping Rust inlines `job.next`. Preserving guarantees, K could cut overhead via in-place `edit` state mutation, batched slice replies, or LTO-inlined native host shims.

**Decisive follow-up:** Prototype flat-vs-sibling on `typeset` plus `environment.lsrk`, verifying zero IR/diagnostic/instruction drift and benchmarking against shipping inlined Rust before publication.
