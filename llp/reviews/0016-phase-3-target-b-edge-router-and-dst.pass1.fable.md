# Panel Review — LLP 0016 (Pass 1): Fable (`claude-fable-5-1`, `xhigh`)

- **Family:** Anthropic Claude (Fable)
- **Provider / Runtime:** `claude -p --model claude-fable-5-1 --effort xhigh --tools ""`
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 1 panel review over frozen [panel-input](0016-phase-3-target-b-edge-router-and-dst.pass1.panel-input.md); zero visibility into other panel seats.

---

Four fundamental concerns, most serious first. The choice of Target B and the FoundationDB-style simulation approach are sound and I have no concern with either.

## Fundamental issues

**1. The embed boundary is specified against a VM contract the observed facts do not establish.**
Gate 3.0 and ABI functions 4 and 5 require a JS turn to park mid-execution on host I/O, and to resume an in-place fuel-paused turn. The observed section lists fuel stepping, clocks, and RNG, but not host promises or resumable turns. The hybrid's sixty lines of VM driving make a synchronous call with a fuel budget and convert the result, and never resume anything. The webhook policy is a pure function of request data, so the benchmark never needs a mid-turn park. AOT mode almost certainly cannot pause at arbitrary points, so the pause story would diverge between the two modes you must benchmark. Separately, integer-only argument and return slots cannot carry the request fields and decision object that the hybrid passes as JS values.
Why fundamental: this is the hardest item in Phase 3, it likely requires changes inside ibex-vm rather than an additive crate, and the bakeoff does not exercise it. If the capability does not exist, Gate 3.0 cannot pass regardless of Laser's quality.
Instead: transliterate the hybrid's actual VM driving into C. Keep template, new, reset, abandon, and free. Replace the step and resume pair with one synchronous call taking input bytes and returning output bytes plus a status of done, fuel exhausted, out of memory, or error. Fuel exhaustion and OOM end the turn and map to an error response plus reset, exactly as the hybrid does. Mid-turn park moves to Phase 4, contingent on ibex3 exposing a turn model that supports it.

**2. Phase 3 bundles roughly ten new mechanisms, and Gate 3.0 as written requires most of them at once.**
The new items are: coroutine lowering with cancel generation, fixed arrays, owned byte buffers, SHA-256 and HMAC, JSON, HTTP/1.1, two platform runtimes, capability attenuation, the embed crate with determinism work inside ibex3, a multi-worker runtime, and the bakeoff harness. Phase 2 passed because each milestone added one mechanism behind one gate. Gate 3.0 instead requires the compiler pass, the embed crate with park and resume, lease pinning, both platforms, sanitizers, and cross-process replay in a single step. When it fails, the failure will not localize.
Why fundamental: the gate structure is the control mechanism for this project, and a slice that needs most of the project is not a slice.
Instead: four milestones, one mechanism each, mirroring A0 to A3. First, sim platform only, hand-written connection state machine, synchronous VM call, and cancellation at every state under ASan and replay. Second, the sans-I/O kernels as written in Gate 3.1. Third, the full router on sim with the DST swarm. Fourth, the OS platform, workers, and bakeoff. Cut capability attenuation from Phase 3 and account tenant bytes with plain counters at allocation sites. Defer compiler lowering per item 3.

**3. Decision 2: the compiler coroutine pass should not be the default.**
The RFC treats the explicit state enum as a fallback. It should be the primary design for Target B.
Why fundamental: the property Law 3 protects across suspension already holds when suspended state lives in struct fields, because struct and pool fields cannot hold second-class views today. Target B has exactly one machine type, so a general pass would be validated by a single instance while adding a new soundness surface of up to fifteen hundred lines on the critical path. The RFC's own stop rule already accepts the enum as adequate, so inverting the default costs nothing at the gates.
Instead: write the connection state enum, step function, and cancel function by hand. When a second or third machine type appears, build the lowering with the hand-written machine as its golden output.

**4. Decision 3: workers are needed, but the default distribution does not balance eight connections, and a thread-local VM shell undermines DST.**
Little's law on the hybrid's numbers gives a mean cycle near forty-six microseconds per connection. A single loop would need under six microseconds per request including the VM call to match, which is unlikely in interp mode, so workers are required. But kernel hashing of eight connections over eight listeners leaves about three workers idle in expectation and stacks three connections on one worker in the common case. Whether that costs throughput depends on service time, which you do not yet know. A thread-local VM shell also means the sim cannot instantiate several workers in one thread, so cross-worker rate-limit interleavings, the only shared state in the system, would never be simulated.
Why fundamental: these choices decide whether Gate 3.3 can pass and whether DST covers the shared state at all.
Instead: make the worker a plain value holding its reactor, pool, and VM shell, with no globals or thread-locals. The OS platform spawns N of them on threads and the sim runs N of them interleaved in one thread. Default to one acceptor handing sockets round-robin to workers, which you already list as an alternative, and keep port sharing as an experiment.

## Directional decisions

| Question | Choice | Confidence |
|---|---|---|
| 1, host entry | Option A, pure Laser main linking the staticlib | 75 |
| 1, ABI shape | Synchronous bytes-in, bytes-out; no park or resume | 80 |
| 2, lowering | Explicit enum plus cancel hook first; compiler pass later | 75 |
| 3, concurrency | N workers as values, acceptor handoff, sim runs N in one thread | 75 |
| 4, determinism | Approach is right; narrow the oracle | 70 |
| 5, fairness | Nothing missing in protocol features; pin VM reuse policy | 70 |

Notes on the last three rows:

- **Option A caveat.** Every export must abort on panic or catch it and return the error status. Unwinding across the C boundary is undefined behavior and would not surface until a VM bug occurs in production.
- **Determinism oracle.** Define it as transcript, response bytes, fuel spent, and GC count. Heap layout cannot be bit-identical across processes under address randomization. Allocation is already deterministic once clock, RNG, and fuel are fixed, so GC timing is probably deterministic today. Let the fifty-run audit decide before touching ibex-heap.
- **Fairness.** Match the hybrid's SPEC byte for byte, including whatever it does with chunked encoding and Expect headers. The real risk is VM reuse: resetting per request at thirty-three microseconds would consume most of the cycle budget. Reset only on fault, as the hybrid does, and benchmark interp against interp and AOT against AOT.
