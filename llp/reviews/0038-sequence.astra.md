# LLP 0038, Isolating run sequences — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the port, LLP 0038 addition, draft 0038.006 and first paired comparison. LLP 0038 records the subsequent revisions and rerun.
**Input:** Laser-Sequence.hRdBA3/panel/sequence.txt, SHA-256 f6e4f9261bf2b85058a353fb375a21367265e0d3c6d80e81a256503185543c2c

## LLP 0038 addition — Revise

Keep the experiment. Distinguish equal cumulative credit and poll counts from identical suspension states. Rust charges each pair before scanning preceding cells. K reverses that order. The current tests establish aggregate agreement, not equivalence at every suspension.

Document the trusted input invariants, packed representation and cancellation contract. Report the 376-byte larger future and worst observed 12,992-byte section heap increase.

## Sequence resolver — Keep experimental

I found no demonstrated reachable Unicode or charge-count divergence on valid inputs. Three gaps deserve targeted tests.

- **Bracket overflow.** The test helper overrides every eleventh class, so 63/64 consecutive openers do not reliably exercise the boundary. Disable overrides. Start with `א(א)a` at level zero, then append 62, 63 and 64 openers. Verify that overflow cancels previously matched pairs, stops charging the bracket scan immediately and preserves subsequent neutral resolution. Include canonical equivalents, unmatched nesting and NSMs following both endpoints.
- **Invalid edges.** `apply` filters `initial` but accepts arbitrary `eos`. A trailing neutral with neutral `eos` can remain undecided and inherit an incorrect output class or panic. Establish that callers guarantee L/R or extend fallback. Test malformed cursors, links, budgets and classes separately. `no_trap` does not establish semantic validation, transactional failure or Rust wrapper safety.
- **Suspension and ownership.** Sweep all 256 starting credits across phase boundaries, long runs and output scattering. Drop at every pending poll and inject host failures. Verify paragraph disposal and absence of published prefixes. The current cancellation test checks unchanged arrays only through poll three. Its immutable-character assertion establishes little.

## Performance — Defer replacement

K loses all 12 sections against aligned Rust and 11 against ABI Rust. Shipping wins conflate algorithm changes and earlier ports. All full comparisons against prior remain unresolved. Equivalent Rust omits defensive checks and avoids some redundant stores. Add a check-matched control and verify identical outputs, checkpoints and credits across timed arms.

Profile dispatch, unconditional separator writes and packed memory traffic. Trial paragraph scratch reuse, certified phase batching and compact bracket-free storage. Retain ownership, bounds and scheduling guarantees. Continue experimentation after correctness and baseline measurements. Require demonstrated parity across every primary workload before replacement.

## RFC 0038.006 — Revise

Specify recursive desugaring, physical sibling attachment, final-`else` closure, inline simple statements and synthetic depth accounting before guard lowering. The illustrative standalone calls are unsupported by `simple`. Replace them with valid assignments.

## Candidate rewrite — Defer

The six changes appear structurally faithful and improve readability. Before adoption, require nesting and malformed-attachment tests, guarded indexed reads, scope and loan equivalence, original diagnostic locations and formatter round trips across imports and owners. Generated temporary names depend on line numbers and output offsets. Compare alpha-normalized Beam where necessary, then require identical verified sites, forced-check behavior and native code.
