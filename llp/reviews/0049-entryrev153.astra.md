# LLP 0049.019.001, Public machine procedures — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/entryrev153.txt, SHA-256 21fb33cd7ce57f13b5d115e44287d0cf2417ec716adf1d673763478a8a26c2aa

**Conditional approval for experimental opt-in.** The restricted instruction set, independent Lean decoding, checked ANF interpretation, guarded accesses and exact trace equality form a credible proof boundary. The upper-bit projection addresses the earlier width concern.

**Blocking discrepancy:** The supplied artifact reports `linked: null` and `runtime_binding_verified: false`. It establishes static selection only. The rewritten `deposit` and `mix` listings demonstrate expressibility, but their successful replay and execution remain unsubstantiated. The execution acceptance criterion is still open.

One additional qualification concerns alias rejection. The symbol scan checks section-defined symbols but skips Mach-O `N_INDR` aliases. Narrow the claim or resolve indirect aliases explicitly.

**Next step:** Run the independently rewritten entry and `mix` through a linked-client acceptance test. Retain replay results, in-process byte comparisons, guard cases, complete storage comparisons and rejection of a late-word mutation.

**Rust challenge:** A matched pointer-result ABI isolates code generation but can conceal the cost relative to shipping, inlined Rust. Measure both with paired trials and realistic branch distributions. Try nonempty fallthrough, overlapping independent loads and earlier status materialization while preserving ordered memory effects. Keep production Rust until integrated parity is established.
