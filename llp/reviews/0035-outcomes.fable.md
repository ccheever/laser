# LLP 0035 closed outcomes review — Fable via Claude CLI (fable, Anthropic plan)

**Date:** 2026-12-13
**Method:** Independent read-only review. Independent packet with the proposed experiment, research, prior generated bindings, compiler sources and K and Rust controls. No reviewer saw a peer response.
**Input:** Laser-Outcomes.cUcEkh/panel/outcomes.txt, SHA-256 e0b8bed4ed56c8c3fb8db5b4d9fb7372c103b6b9dcc490872d8bab6330fa2d49
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Verdict:** the experiment is worth running, but not as drafted: findings 1 and 2 must be fixed first or the results will not be interpretable.

## Fix before the experiment

**1. The baseline boundary forms the enum before validating, and the obvious repair is wrong.**
- The generated Rust passes `*mut Outcome` (a `repr(u32)` enum) straight to C and never calls `from_tag`. It fails to compile with E0277.
- Taking rustc's hint to derive `Default` would fabricate a variant. The owner wrapper (`{raw}::default()`) and the script bridge (`{ret}::default()`) share that pattern.
- The C `switch` has no default and falls off a non-void function, so an out-of-range tag is undefined behavior.
- Specify a raw `u32` slot followed by `from_tag` in every inbound direction: the exported `state: Decision` parameter from native C, callback returns, and owner results.
- Define a third result class for an unknown tag, separate from a trap and an outcome. On a mutating owner method it must poison the session, because publication may already have happened.
- Decide whether inbound validation is compatible with `certify no_trap`.

**2. The sample cannot reproduce the motivating failure, and the Rust control is asymmetric.**
- Three variants omit the "insufficient holds" status (4 becoming 6) that the one-line change was about. Use the completion's real outcome set and split that case.
- The proposal makes `Invalid` tag 0 and the baseline makes `Live` tag 0. With zero-initialized out slots, the zero variant is safety-relevant, so fix the order deliberately.
- Run three Rust controls: an in-crate exhaustive enum, a raw integer with a wildcard, and the generated enum matched with `_`.
- Report reordering as a hazard K introduces. An in-process Rust reorder costs nothing.
- Count K's escape hatches (`==`, casts) and the arm duplication forced by having no wildcard or grouping.

**3. "Fails to link" conflicts with "preserve native C call sites".**
- Ordinary exports use unhashed symbols (`laser_classify`). Only owner wrappers hash the prefix.
- Specify a hashed symbol for generated Rust plus an unhashed C alias, and record native C as unprotected.
- For TypeScript, a same-cardinality reorder passes every numeric check, and `const enum` inlines numbers into stale scripts. Identity must therefore be verified at install time.
- The `.d.ts` reader currently reserves `enum` as unsupported.
- `Bindings` deduplicates by shape equality, which must include variant names and order. Two sums with equal counts remain indistinguishable on the wire, so record that limitation.

## Adoption gates

**4. Performance needs a pre-registered mechanism.**
- rustc already compiles a dense fieldless match optimally, so K cannot win at the match itself. Earlier boundary variants ran 25–28% slower than shipping Rust.
- The baseline pays an out-pointer store and load plus a separate status.
- Plausible ways K could win:
  - Return status and tag in one register, as the existing shared-read `u32` projection does.
  - Validate once at entry, then emit an unreachable default.
  - Let `no_trap` proofs remove checks the Rust version keeps. The `chunks_exact` control already avoids most of these.
- Require matched LTO, validation cost reported separately, and paired whole-operation runs against raw K and shipping Rust. A null result is acceptable.
- Also gate on:
  - zero silent stale callers across Rust, TypeScript and C;
  - no per-call allocation;
  - unchanged byte-loan ordering;
  - an unchanged published graph;
  - a second task outside layout.
