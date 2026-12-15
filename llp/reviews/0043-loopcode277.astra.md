# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode277.txt, SHA-256 145c0045c7b29436644adef8080fdc981a0c9057f8b4cc289173d06d9a02557e

**High severity**

- **Silent replacement.** `template_header` unconditionally inserts into `templates`. A second declaration with the same name replaces the first, potentially changing behavior and discarding its contracts without diagnosis. Reject duplicates across ordinary functions and templates before registration.
- **Ownership regression.** `local_call` requires explicit labeled edits only for the inner operation. At the outer call, `check_call_signature` permits omitted `InOut` modes, and lowering infers them. Require explicit edits at both edges before erasure (§007).
- **Approval ordering.** `order_functions` places instances at template declaration positions. A subsequently declared target therefore follows its instance, conflicting with the stated Lean restriction on earlier callees. Test a later-declared target with an unproved precondition against handwritten specialization.

**Additional concerns**

- The operation branch precedes the `in_contract` guard and sets `called` immediately. A contract invocation could satisfy the body-invocation requirement.
- Pair encoding is unambiguous, but generated-name reservation and rejection of source-written internal type markers remain unestablished.
- An ordinary/template name collision can send the template through `elaborate_fn` using an unrelated signature. Test mismatched arities for panic and incorrect lowering. The packet establishes no definite panic.

**Performance**

Compare equally bounded optimized Rust generics and K specializations, including standalone wrappers. Try direct-call inlining and independently proved redundant bounds-check elimination while preserving fuel, failure order and visible edits. Measure emitted size and memory alongside paired timings. No parity evidence is supplied.
