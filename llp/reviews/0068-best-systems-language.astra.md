# LLP 0068 panel review on what is missing: Astra 6.3

**Reviewer:** Astra 6.3 (`gpt-6.3-astra` through `codex exec`, read-only), maximum reasoning effort
**Date:** 2026-12-23, 08:49 to 08:53 local time
**Method:** One pass on a question of direction: what keeps Laser S from being the best systems language by its seven goals. All three seats got the same message and saw no other seat's answer. They could read the repository at eb3625e724 and nothing newer.
**Outcome:** Keep building S (85). An incremental compiler first (99), then one meaning for the compiler and the prover (98). Never drop a check on the word of `stops` alone. Rewriting the compiler in S comes later. This review does not accept any Draft.
**Redactions:** Headings have another level here, and links to files are relative. The message named the owner and folders on their machine, which earlier rounds had replaced. That should not have happened.
**SHA-256 of the answer:** `b034be158872705061e757d042d85349acb7135bd9795bf975d42e950e563561`
**SHA-256 of the message:** `a8d1c154747fb9078d8b41716878b9b9d2fa5aea58f35393d63effbfe69b2fea`

The numbers for 5,000 functions and for 1,000 in Zig that the message gives for other compilers were measured on a busy machine, once each.

## The answer

**My recommendation is to keep building S as a language. Confidence 85/100.** Its strongest advantage is that an agent can write an ordinary program, state what it should do, and independently improve its implementation. Make that cycle exceptionally cheap.

### A. Five gaps, ranked

**1. Compilation at scale — 99/100**

Build an incremental compiler around checked functions, with explicit dependencies on types, constants, signatures and inlined bodies. Keep the front end warm. Compile stable groups of functions in parallel through Clang. Give development builds a separate, inexpensive path.

**Gate:** On the 55,000-line program, under 150 ms at p95 from a one-function edit to running the affected test, and under 30 seconds for a cold optimized build. Bound the disk cache and measure peak temporary space over 1,000 edits.

**2. The compiler and prover have too many independent interpretations of the program — 98/100**

Introduce one small, typed, executable intermediate representation per function. Make evaluation order, ownership changes, memory accesses, checks and failure paths explicit. Generate ordinary C, proof obligations and optimized blocks from it.

This is also the foundation for incremental compilation.

**Gate:** Every executable check has a unique corresponding operation in the proof representation. All twelve historical unsound answers are rejected or reported unresolved. Deliberately corrupting an operation, its operands or its proof prevents the optimization from shipping.

**3. Proofs don't compose cheaply enough — 96/100**

Make laws ordinary functions that the existing induction machinery can analyze. Prove callees once, reuse their contracts, preserve knowledge of untouched memory, and infer loop facts from the desired result. Add prefix sums and explicit witnesses for existential claims when needed.

**Gate:** Prove a real database insertion-and-lookup law for every length, including preservation on failure, with at most three additional handwritten facts beyond the function contracts. Require all ten existing content examples to finish within five seconds each on a controlled machine.

**4. Reusable data structures and memory control — 94/100**

Build an ordered map with borrowed text keys, a pool with generation-checked identifiers, and control over allocation and capacity. Start with typed specialization of modules. The existing `use … as … with` machinery is a useful starting point. Traits can wait.

The [first JSON race](one/json/race/first/times.txt) deserves more attention than another instruction benchmark. I calculate 2.56× Rust's time for edits and [2.00× its peak memory](one/json/race/first/memory.txt) for numbers. Those are initial results, before subsequent tuning.

**Gate:** Fresh agents implement and change the JSON reader and mutable tree. Require 25% fewer total agent tokens than Rust, all five designated JSON checks established, and at most 1.10× Rust's time and peak memory on each primary workload.

**5. Ordinary code leaves too much performance behind — 90/100**

Connect the proved automatic block transformation to `build`. Then prioritize cheap range reasoning and elimination of redundant checks. The [twelve plain programs](one/plain/README.md) are particularly informative. Five lost by over 5%, and none benefited from `--many-turns`.

**Gate:** Recover at least 90% of the eligible loops and their speed from the experimental transformation, preserve exact stopping behavior, and bring each plain workload within 10% of equivalent optimized Rust across repeated code layouts.

### B. The lowest floor

**Choose a restricted form of (ii) — 88/100.** Allow authored machine instructions, physical registers and scheduling inside a bounded block first, extending to leaf functions later.

Validate the actual emitted instructions against the plain semantics. Include memory footprints, register preservation, termination, failure behavior and the calling convention. An unanswered proof ships the plain implementation. Testing alone earns no exception.

The [earlier experiment](llp/0067.000-one-source-tested.research.md) established instruction correspondence for 1,015 of 1,080 instructions. Closing the remaining boundary is a credible research direction.

Build typed x86 instructions first. Eight successful Arm kernels give little reason to build a general optimizer today.

For shared memory, preserve deterministic `at once`. Add commutative reductions there and explicitly shared atomic words with a separate concurrency model outside it. A systems language eventually needs queues and synchronization.

### C. Compile strategy

**Cached C first — 98/100.** Cache at function granularity and batch compilation to amortize Clang startup. Offer `-O0` immediately. Build a native development backend only if measured code generation still prevents the incremental target.

Self-hosting ranks third. It could accelerate the front end while leaving the largest measured problem intact.

### D. Trusting `stops`

**Never trust its verdict directly — 99/100.** Let it discover proofs. A small independently verified checker must reconstruct the obligation from the executable representation and verify the certificate, including every contract and invariant it relies on.

Start with arithmetic ranges and array bounds. Require a measurable database improvement before expanding the machinery.

The cheapest route to all-length laws is compositional induction using the existing `each`, `count` and `same_items` abstractions. Avoid general quantified theorem proving initially.

### E. Change this now

**Stop requiring every record invariant to hold after every individual write — 93/100.** The [JSON author's account](one/json/s/LOG.md) shows this forcing duplicate construction and unnecessary copies.

Allow an exclusive construction scope in which specified invariants are temporarily unavailable. Restore them before observation, escape or return. Keep ordinary memory checks throughout.

Finally, retain JavaScript interoperability, but favor typed arrays for portable performance. The [Node measurements](one/js/README.md) show object-list conversion costing roughly 170× the JavaScript loop.

The decisive metric should remain **total agent tokens and elapsed time through a correct, proved, performant change**, including a subsequent unfamiliar modification. Source length alone misses most of the competition.
