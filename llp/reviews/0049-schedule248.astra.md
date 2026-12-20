# LLP 0049.017.013, Checking callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/schedule248.txt, SHA-256 ad24ccff6a4dc4e1bad9daec9d9b662f7cdb0e69f7470e3ad837ccf703237c99

## Blockers

1. **The checked counter needs an explicit invariant.** With R words remaining at loop entry, `w1 = R−8`. After `subs`, carry means R≥16. Prove wraparound recovery, pointer advances, termination and fuel together. Replacing `b.hs` with `b.hi` can leave eight scalar iterations and still produce correct outputs. Assert vector trip counts and a tail below eight.

2. **Root preservation alone cannot justify delayed stores.** Track the committed prefix, pending updated words and untouched suffix. Prove each aligned store preserves unread inputs, the final flush rewrites identical values, and both editable views and the result slot satisfy explicit disjointness assumptions.

3. **The comparison cannot attribute the gap yet.** Dense aligned 4,096 exercises neither overlapping tails nor bulk slides. Isolate ordinary-loop instruction order, counter, alignment and placement independently. Exact reproduction establishes encoding fidelity only.

## General solution

Define reusable snapshot semantics for destructive lane operations and a memory invariant supporting overlapping reads, repeated identical writes and delayed publication. Extend the low-word projection theorem to multiplication. Independently validate the shared evaluator against architectural execution to catch common modeling errors.

## Tests

Cross all sixteen pairs of word-aligned offsets modulo 16 with lengths around 8, 64 and 32,768, covering every remainder. Include dirty upper halves, overflowing products, aliased MLA operands, insufficient scratch, surplus scratch sentinels and guard pages. Mutate shift immediates, flag producers, writeback distances and flush addresses.

## Beating Rust

Try software-pipelining next-block loads through current-block MLAs, guarded by a proved remaining-length condition. Explore interleaving independent half-scans and specializing aligned entries. Give optimized Rust equivalent scheduling, target features, alias guarantees and tuning budgets. Freeze candidates before fresh paired trials, report integrated caller costs and retain every primary workload’s uncertainty and memory measurements.

Shipping Flowline Rust is absent. Product-level superiority remains untested. Keep Rust in place.
