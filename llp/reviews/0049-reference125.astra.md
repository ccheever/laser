# LLP 0049.012.004, Proof-only reference — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/reference125.txt, SHA-256 3b73e06846ac3421cae9f10cd2c18b1b1041fc1041b901b790ed0cb6d24104c3

**Experimental recommendation — preserve the reference’s existing Lean namespace.** The unchanged proof names `entry0`, `fn0_9` and `ref`. Moving both graphs into fresh namespaces risks breaking the very compatibility being tested. Put candidate declarations under `Live`, including single-provider packets. Share the support library once. Generate injectively encoded public aliases and a stable, live-to-reference rewrite theorem per operation.

**Identity and commands**

- Use a versioned BLAKE3 digest over length-delimited reference source contents, logical module names, resolved dependencies, module order, ordered roots, selected packets and proof-generation configuration. Exclude absolute paths and candidate state. Record compiler and Lean identities. The existing build-local identity explicitly disclaims persistent use.
- Accept the proposed flags. Print the reference digest on discovery and support `--require-model-reference-id`. Reject duplicate roots, reversed pairs, missing live comparisons and multiple targets per live root. Permit several live roots to share one reference.
- Initially retain scalar results. `shape` erases record field identity and `compare::emit` rejects records. Extend comparison only after defining ordered field correspondence across graphs.

**Sharp controls**

- Collide module, function, packet and slot numbers across graphs. Mutate only the reference packet while preserving its layout.
- Reorder candidate declarations successfully. Reverse reference roots under a pin and require rejection.
- Change a guard at one boundary and alter minimum fuel by one. Two always-failing implementations should pass equality but fail the independent success proof.
- Mutate a transitive reference source during replay. Require publication failure. Compare native archive bytes and linked symbols against the reference-free build.

**Cost and Rust**

Measure incremental cold build time, Lean peak memory and replay-limit failures. Two graphs share today’s 45-second file budget.

Tuned Rust wins the primary Mini vectors by 1.8%. Pooling reverses the ranking. Shipping comparisons confound producer, layout and inlining, and counting misses production’s emptiness workload.

Try interleaving independent verified accumulators within the existing loop schedule, preserving guards, carry bounds, ownership and fuel. Benchmark paired section and integrated runs against equally tuned Rust and shipping Rust, including actual emptiness queries. Keep Rust pending parity evidence.
