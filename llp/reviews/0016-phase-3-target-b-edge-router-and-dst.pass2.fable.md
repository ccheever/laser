# Panel Review — LLP 0016 (Pass 2): Fable (`claude-fable-5-1`, `xhigh`)

- **Family:** Anthropic Claude (Fable)
- **Provider / Runtime:** `claude -p --model claude-fable-5-1 --effort xhigh --tools ""`
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 2 panel review over frozen [pass2.panel-input](0016-phase-3-target-b-edge-router-and-dst.pass2.panel-input.md); zero visibility into other panel seats.

---

Reviewing the revised LLP 0016 text as one Pass 2 seat. The Pass 1 directional changes hold up. Five issues remain, in order of seriousness.

1. **The Go exit bar may not be Laser's to win, and Gate 3.3 has no stop rule.** Laser and Hybrid run the same `ibex3` interpreter for every webhook request, so Hybrid parity is the only comparison that isolates the host layer this RFC is actually building. The document never records what the Go variant does for policy evaluation or the observed Go and Hybrid baselines on the target host. If Go evaluates the policy natively, the 1.3x throughput and 0.7x p99 bars ask Laser's HTTP, HMAC, and JSON code to recover an interpreter cost it does not control, and the phase can fail for reasons unrelated to Laser. Instead, record the observed baselines in the RFC, gate on Hybrid interp parity, and use `GET /health` as the Go comparison since it runs no VM and compares host layers directly. Add a stop or pivot rule for 3.3 as 3.0 has.

2. **VM fault and reset still live in the connection state machine, which contradicts the synchronous per-worker VM.** Decision 1 makes the VM worker-owned and every call run to completion. Yet Gate 3.0 lists `VmFaultReset` as a connection phase to cancel at, and Decision 2 orders cancellation around "active VM state or foreign references" that no longer exist once a synchronous call returns. If reset is a connection phase and that connection is cancelled, the worker's shared VM stays faulted for the next connection, which breaks the fault isolation story the design rests on. Move call, fault, reset, and recreate into `WorkerState` as a single synchronous step with a dirty flag. Connection phases become pure I/O phases, and cancellation reduces to closing the socket and then freeing buffers. Fold the panic policy in here too. The text pairs `catch_unwind` with `panic=abort`, which cannot both apply. Pick unwind plus catch, and after a caught panic free and recreate the VM rather than trusting `reset_from_template` on a possibly broken instance.

3. **The determinism gate couples Laser's DST to `ibex3` internals, with the fallback budget closed after Gate 3.0.** The boundary hash includes fuel spent and GC cycle count, both properties of an external crate. The 3.0 spike is one fixed trace, one worker, fifty runs. Gate 3.2 adds OOM faults, mid-call fuel exhaustion, forced GC, and eight VMs in one process across a thousand seeds. Divergence that first appears there would block Laser's own DST gate on an upstream patch with no budget. Split the oracle. Make the Laser-observable hash the hard gate: events, worker IDs, statuses, response bytes, and call status. Report fuel and GC count as a compared ledger that routes to the `det-hash` patch path, and keep that budget open through 3.2.

4. **The opaque-bytes call ABI conflicts with the "identical `evalPolicy`" premise.** Hybrid calls `evalPolicy` with three JS numbers through `call_value`. The ABI as written passes raw bytes, so either the Rust shim marshals, in which case the ABI should say so and drop "arbitrary byte/JSON payloads" from Phase 3, or the bundle gains a JS decoding entry point, in which case the spike and the bakeoff no longer run Hybrid's `evalPolicy`. Specify a small tagged value frame in and out, converted by the shim exactly as Hybrid does.

5. **`Own[ByteBuf]` is probably unnecessary surface for this phase.** A growable heap buffer adds a realloc path, an allocation-during-OOM path, and verifier work that the RFC's own "strictly minimal" rule argues against. If SPEC bounds request size, fixed per-slot `FixedArray[u8, N]` buffers in the pool cover rx, tx, and scratch, and make zero-allocation cancellation true by construction. Keep the growable type for a later phase unless SPEC forces it.

None of these change the settled direction. Items 2 through 4 are text and model corrections. Item 1 needs observed numbers before the gate is credible.

**Verdict:** Ready with minor fixes.
**Confidence:** 72
