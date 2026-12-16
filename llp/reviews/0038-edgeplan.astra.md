# LLP 0038, Paired inline edges — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Edges.15kU5a/panel/edgeplan.txt, SHA-256 a520936c044a31f0c6c695f8e31b26ff5e6b576a1b78eec07f38e6db7b3848a1

## Recommendation — Revise

Keep the experimental port and revise the LLP before final measurement. The implementation looks correct for Rust-generated inputs. Performance remains unresolved, with substantial integrated regressions that deserve more prominence in the draft. Retain shipping Rust until every primary workload establishes parity.

### Correctness and ergonomics

K’s counted loop, explicit mutable slice and guarded increments express the algorithm clearly. The packed representation is harder to audit. Name the masks and sentinel, and document the distinction between one-based edge positions, one-based box IDs and zero-based Rust indices. No language change is warranted.

The stack discipline looks sound. Each opener remembers its predecessor, each matched closer restores the parent, and unmatched closers preserve their own split flag without inventing an owner. Unclosed boxes retain their extent through paragraph end. Growing contexts before changing ownership preserves coincident-edge ordering and empty boxes.

Split propagation correctly counts a newly marked opener once, including across windows. Testing individual decoration components preserves splits despite cancelling widths. Rust retains absolute `usize` byte offsets, duplicate offsets, floating-point width calculation and saturated typed decoration.

**The exported function assumes a trusted processed prefix.** For example, rows `[0, 1]` with `begin=1`, `top=1`, `boxes=0`, `splits=0` accept a fabricated opener and mark both rows split. Document this precondition and mandatory discard after partial refusal. Lean safety checks establish neither prefix authenticity nor semantic pairing.

### Scheduling and ownership

Charging the first source item before inspecting the batch and consuming at most `uninterrupted()` additional charges preserves checkpoint placement, including ignored items. The synchronous exclusive loan ends before suspension. Rust retains ownership throughout cancellation.

Strengthen tests with randomized multiple cuts, ignored-only windows between matched edges, nonzero absolute offsets beyond `u32`, malformed backward chains and forced fallback immediately around a reduced limit. Compare progress at each suspension as well as final poll counts and residual budget. Verify allocation balance after every cancellation, including during context growth and gathering.

### Performance and Rust controls

The five-pair survey warrants caution. Public itemization medians rose **61.3% on nested boxes and 52.0% on paint-only spans against prior**, despite scheduled improvements. Similar results across aligned, direct and fused controls suggest investigating shared integration changes, generated future layout and inlining before attributing costs to K.

The future saves 88 bytes against prior but costs 136 against ship. Section peak heap exceeds fused Rust by up to 2,768 bytes.

Use the known box count for contiguous construction while preserving gather charges. Release packed rows before gathering. Explore eliminating dependent parent loads through a revised encoding while retaining owner validation. Give optimized Rust the same opportunities.

Run the planned 18 reversed pairs per link order, preserve duplicate-process uncertainty and report unresolved comparisons individually. Define affirmative parity criteria separately from the existing directional improvement test.
