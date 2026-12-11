# Panel Review — LLP 0016 (Pass 1): Grok (`grok-4.7`, `xhigh`)

- **Family:** xAI (Grok)
- **Provider / Runtime:** `grok -p ... -m grok-4.7 --effort xhigh`
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 1 panel review over frozen [panel-input](0016-phase-3-target-b-edge-router-and-dst.pass1.panel-input.md); zero visibility into other panel seats.

---

The exit bar needs several warm VMs running in parallel. The design puts a coroutine compiler, a per-request VM reset, and a heap-identity determinism claim on that path, and those will not survive contact with the bakeoff numbers you already published.

## 1. One event loop cannot pass Gate 3.3

The hybrid you are racing is 8 blocking workers at 175k req/s. Gate 3.3 asks for at least 0.95× that (about 166k) and at least 1.3× Go (about 138k). Target A’s CPU ratios sit between about 0.73× and 1.0× Rust. HMAC, JSON, and `evalPolicy` are CPU work, and 8 keep-alive connections can run it on 8 cores. One thread’s ceiling is about one hybrid worker’s share, roughly 22k req/s. That misses both bars.

N threads are required. `SO_REUSEPORT` is not, and neither is a shared atomic rate-limit fabric inside the “same scheduler” claim. At 8 connections the accept path is not the limit. Cross-worker counters and fd distribution do not run in the single-threaded sim loop, so DST will not find their races.

**Do this:** OS mode is N copies of one single-threaded reactor, N = min(8, cores). One accept thread hands fds over a pipe. Sim runs that same reactor once. Keep global rate limits in the small audited helper and test that helper with a direct parallel test. State in the report that DST does not cover it.

**Decision 3:** N shared-nothing reactors with fd handoff. Confidence **84**.

## 2. A ~33µs `reset_from_template` does not fit the hot path

At 175k req/s across 8 workers the per-thread budget is about 46µs. A 33µs reset is most of that budget. The hybrid’s observed shape is one long-lived `Vm` per worker. This RFC makes reset-from-template the reuse mechanism.

If Laser resets on every keep-alive request and the hybrid does not, the 0.95× bar is gone before HTTP or HMAC quality matters. One shell per worker also cannot hold two connections in `IBEX_STEP_PARKED_IO` at once, and Gate 3.0 requires that park.

**Do this:** Warm VM on the keep-alive path. Reset on abandon, OOM, and template change. Before Gate 3.3, measure the hybrid’s per-request VM time and budget Laser to that number. Represent the parked turn as a linear token so a second connection cannot enter the same shell.

**Hot-path choice:** warm reuse. Confidence **78** that a per-request reset misses the bar if the hybrid does not pay it.

## 3. Flat `machine`/`yield` is the explicit state machine you already named

Phase 3 allows `yield` only directly in the `machine fn` body. Helpers stay synchronous. That transform is an enum of resume points plus a state-indexed `cancel`. It is also the riskiest new compiler work, and Gate 3.0 stacks it in front of the embed, DST, and bakeoff questions.

The 1,500-LOC stop rule already treats the enum as equivalent. Building the sugar before the router’s yield points are known from a working slice inverts the risk.

**Do this:** For Phase 3, an explicit state record and `@cancel`. Law 3 is two type rules: a state record cannot contain a second-class view, and every `LinearProtocol` field has a cancellation consumer. Add yield sugar later only if that enum hurts after Gate 3.2.

**Decision 2:** explicit state machine. Confidence **81**.

## 4. Determinism cannot be fixed in `ibex-embed-c`, and heap identity is the wrong bar

The maps you named (`VmRoots.template_cache`, `RealmTemplate`, `ShapeTable`, other `ibex-vm` maps) live inside ibex, not in the embed crate. A downstream staticlib cannot replace their hashers. Clock, RNG, and fuel hooks are real and useful. They do not reach those maps or GC trigger policy.

Bit-identical heap layouts across processes add allocator order and address identity. The check you actually want is already written in the gate: transcript, response bytes, fuel, and GC count. Chasing heap images will turn Phase 3 into an ibex-vm rewrite.

**Do this:** A small ibex-side patch: deterministic hasher, GC driven by a nursery-bytes or fuel counter, clock and RNG injected from the host. Gate on the trace hash from 50 cross-process runs. If that audit fails, shrink the claim to trace identity. Do not widen it to heap images.

**Decision 4:** that contract. Confidence **82**.

## 5. One numeric bar cannot cover both interp and AOT

`step_call` / `PAUSED_FUEL` / `fuel_slice` is a fuel-sliced interpreter API. Decision 5 defers AOT and JIT. Gate 3.3 still runs the hybrid in `--mode interp` and `--mode aot` and then applies a single 0.95× / 1.05× bar. If the hybrid’s best number is AOT, the phase fails a test it explicitly is not building.

Chunked transfer encoding and `Expect: 100-continue` stay out unless `SPEC.md` requires them. The RFC already says the spec is the contract.

**Do this:** The gating bakeoff is `--mode interp` under the same fuel model. Report `--mode aot` beside it and do not let it fail the gate.

**Decision 5:** interp is the gate. Confidence **76**. Leaving chunked encoding and `100-continue` out. Confidence **74**.

## Decision 1

Keep the opaque 8-function C ABI and the 1-day pivot. **Option A** (pure Laser `main`) is the right goal. Confidence **60**. The CRT/allocator escape to a ≤40 LOC Rust `main` is the right safety valve. It does not need to be the planned architecture.

Change the payload shape. Pass caller-pinned byte buffers in and out, and return a status code. Leave `TypedSlab` and `FrameBuffer` on the ibex side of the ABI. Confidence **70** that this is the right seam, and that an `int32` array plus an `int32` result is too small once `evalPolicy` has to see a body and return more than a code.
