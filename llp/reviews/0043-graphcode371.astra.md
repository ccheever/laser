# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode371.txt, SHA-256 02ff464ceaabafb3f46e150885e26ece4afcf7fc84e0d422b01270c7867ada7d

**Correctness defect.** Native publication is only atomic per file. `host_cmd.rs` replaces the archive before renaming the C and Rust bindings. A later rename failure leaves mixed generations despite a failed build. Test a forced final rename failure and preserve the previous complete set.

**Coverage gap.** `Trace::publish` records arguments only on success. Incorrect `arrived` or `begins` values on refusal or host failure escape transcript comparison. Record attempted arguments separately from committed publication.

**Rust comparison.** The supplied untagged Wasm Rust control still accepts tagged successes (`65536`, `65537`) while its JS provider returns `0` or `1`. Those sources cannot reproduce the reported legacy matches. Rebuild and identify each measured artifact. The native integrated routing interval also crosses zero, leaving parity unresolved.

**Optimization.** Trial cross-language LTO specializing immutable native method tables to devirtualize callbacks. Preserve the per-invocation borrow guard, panic containment and checked failure paths. Give Rust equivalent LTO opportunities and measure both integrated decisions.
