# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/results46.txt, SHA-256 92b24c7c8b15a07b8dafdf33b7ac62f5a80fca480194eee065bb1f6616a54da1

## Research

The decoder establishes a plausible use case, but no demonstrated need for three simultaneous results. Width gates two exits. Eager extraction extends live ranges and executes unnecessary instructions on invalid descriptors. The observed 0.618–0.632 ratios primarily support inlining. Inline placement against ordinary K remains inconclusive.

Try three alternatives first.

- Keep width ordinary and extract two results only after validation.
- Let ordinary K retain the descriptor and fold extraction into consumers.
- Generate a byte-aligned descriptor table and trade additional cache footprint for simpler extraction.

## Design preference

Prefer explicit named register results confined to Arm64 blocks. Keep ordinary records, calls, ownership and portable execution unchanged. Avoid implicit tuple conventions, caller-selected packing and persistent register bindings.

**Allow arbitrary binding order.** Resolve names once against the nominal record and canonicalize internally. Declaration order adds source fragility without increasing control. Reject missing, duplicate and unknown fields. Keep `outputs` contextual, delimit its grammar unambiguously from instructions and pins, and preserve existing scalar syntax.

## RFC challenges

- **Typing.** The parser currently equates parameter and result types. Separate operand width from return type. Extend validation narrowly for resolved copy records and total field expressions. Specify whether both terminal selection arms may construct records. Exclude record temporaries initially.
- **Semantics.** Results simultaneously observe final register values. Permit untouched integer inputs. Require explicit integer redefinition before returning a former view base, respecting existing provenance rules. Promise placement only at the block boundary.
- **Constraints.** Derive constraints from one register map. Snapshot every result before generated stores or calls. Test whether conservative early-clobbers cause avoidable moves or allocation failures under pressure.
- **Proof.** Independently validate field identity, register uniqueness, arity, definedness and effects. Require successful evaluation and pointwise equality under one shared input assignment. Never truncate through `zip`. Check the generated record mapping independently. Share symbolic execution across fields and measure solver growth separately from ordinary compilation.

## Decision tests

Exhaust all 65,536 descriptors, then test nonzero upper bits. For `0xab32`, require `(2,3,171)`. Swap captures, corrupt an unused final field, omit a proof result, exercise six tied outputs and test short views with sentinel output storage. Verify linked consumers, spills and failure paths.

Compare against equally optimized Rust implementing each algorithm and separately against the shipping typed decoder. Match validation, ownership, allocation, quotas, error rows and output consumption. The PC-only Rust comparison cannot establish shipping superiority. Report paired uncertainty, memory, cold and incremental build costs. Retain ordinary K wherever placement loses. Require demonstrated useful control beyond successful lowering before adoption.
