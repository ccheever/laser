# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/produce84.txt, SHA-256 70736fdbbb6d5eed3782e41a9a7e1c75a74e0a46e417b504f50bcd1d56361e5a

## Recommendation — Revise, retain the experiment

The direction is promising. The strongest general solution is **one verified validation state machine with two drivers**. Derive initialization, record transitions and final acceptance from typed K. The reader feeds existing records. The writer feeds candidate records and commits successful transitions alongside stores. Keep the original scan as an independent reference during development.

### Soundness risks

- **The example already crosses the proposed independence boundary.** The edge loop uses `end` computed by the row loop. Normalize it to `edges.len` under the preceding equality, or require that form explicitly. Reject other dependencies until justified.
- Establish a simulation invariant after every successful append. Each column’s state must equal scanning its committed prefix. Prove interleaving preserves acceptance, including empty inputs and deferred failures.
- Specify equivalence for fuel exhaustion, traps and observable failure ordering. Removing `next > edges.len` preserves Boolean acceptance but can increase work on malformed inputs.
- Check representable word lengths before conversion, including growth. Preserve sentinel distinctions, fresh scratch checks and `defs`/`uses` extent checks. The displayed K predicate alone does not establish everything Rust’s `Graph::valid` checks.

### Make construction cheaper

Generate an optional **constructive API** from simple equalities and ranges. Here, derive `start` from the previous end and `next` from the committed edge cursor. Accept target indices and derive checked word offsets once. Avoid constructing redundant fields only to compare them again. Retain the general record API and require both paths to establish identical acceptance guarantees.

Inline transitions into Rust stores. Inspect optimized assembly for duplicate overflow checks, capacity branches, record copies and spilled state. Test whether explicit growth adds branches relative to ordinary `Vec::push`.

### Challenge the baselines

Optimized safe Rust should receive the same constructive API, private fields, allocation strategy and ability to exploit producer facts without rescanning. Measure shipping Rust unchanged separately. Its rebuild disadvantage cannot establish a K advantage.

Cross producer and solver variants to isolate construction, bridge and solver costs. Record paired intervals across placements, peak memory, allocations and work on malformed inputs. The reported 0.3–0.5% integrated reuse saving gives little evidence that construction alone can erase the 4% hinted deficit. Profile solver specialization and invariant hoisting independently while retaining checked indexing.

Keep experimentally only after differential and ownership tests, an unrelated stateful predicate and a reproducible integrated gain. Require demonstrated parity against optimized Rust on each primary workload before adoption. Keep shipping Rust in place.
