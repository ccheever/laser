# Laser v0 implementation plan — Grok directional review

**Reviewer family:** Grok
**Provider / runtime:** grok CLI 1.0.52; grok-4.7; xhigh
**Reported model:** Grok 4.7
**Date:** 2026-10-21 (Pacific); started 2026-10-21T10:38:50Z; finished 2026-10-21T10:44:11Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; pass 1; read-only sandbox in the repository at 7dbb5305b65b0d33ca42ea5cf4a6a3240282ec15
**Runner exit:** 0
**Launch PID:** 42145
**Input SHA-256:** `7e3c577d2fe761a1d22c850df697c565c3c2e891e4ea9cb5c2ade74cf620ebef`
**Response SHA-256:** `988efdfb0467bc2578a90505b75b1b378039c042d7425be7bb57d1aa78e8ea53`

[observed] Independent review of the [frozen packet](0007-v0-implementation.panel-input.md): LLP 0007 as first drafted, with read access to the corpus. Three seats ran together; Muse was attempted earlier in the session and its model was unavailable, so it did not sit. No seat saw another seat's response. The orchestrator (Claude Fable 5.1, the plan's author) is not counted as a reviewer; the Fable seat is a separate headless session. The response below is unabridged and advisory; it ratifies nothing.

---

I'll review the plan against the cited specs and the repository rules, reading only the sections the plan depends on.The milestone definition and the language surface the plan commits to are the load-bearing parts. I'll read those next.Grok 4.7

## Fundamental issues

### 1. v0 is the whole portable language, and that cannot finish in the time box

The plan says v0 is M1 of LLP 0001 §8.2. M1 is a minimal parser, checker, and Pilot for the subscription slice, with dynamic enforcement labelled where a rule is not static yet. The scope and the acceptance list require something else: the portable profile of LLP 0001.002 §§2–13 and §15, including generics, traits, derives, refinements, the numeric families, the memory-model tables, the capability traits, async scopes, a formatting round-trip, a `why` page for every code, four query kinds, the session protocol, a positive and a negative fixture per numbered rule, and the systems-profile key encoder. The encoder is an M3 workload.

That path is serial. Semantics starts after the parser accepts fixtures, lowering starts after semantics, the session starts after the VM, and the examples pass only at that join. Extra lanes can write fixtures and CLI output beside the path. They do not shorten it. One 36-core machine does not turn that checker and lowering into a one-to-three-day job, so the session will end with a partial compiler and no working slice.

Build one program, `examples/subscription`, and the counterexamples LLP 0001 §8.2 and LLP 0001.002 §17.1 already name: region escape, a view captured by a task, reentrant mutation through a second handle, listener A closing B, an ended scope handle, a late completion after close, an orphan cycle, and a trap after partial mutation. Parse, check, and run only the constructs those programs use. `List`, `Map`, `Option`, `Result`, `Scope`, and the capability traits stay prelude intrinsics. User traits, derives, refinements, `HashMap`, the formatter, the per-rule corpus, and the key encoder start only after that run is green.

### 2. The acceptance list can go green without observing the M0 falsifiers

The retention oracle walks handles from a named root. That answers the unsubscribe check: objects still reachable from the subscriber. An orphan reference-counted cycle is reachable from no root, so the walk does not see it. LLP 0001.002 §8.7 and §17.1 require that case, and the plan's heap is reference-counted, so an unbroken cycle is the leak this experiment exists to catch. LLP 0001.003 §3.1 already says a root reachability report cannot establish that no retained object exists. The plan still uses that report as the oracle.

M1 also asks for the slice's lifecycle and reentry behavior, a static region-escape rejection, and a visible disagreement when behavior is wrong. The plan drops `laser diff` and never says how a seeded wrong listener or a no-op mutator is detected. Items 21–23 and 29 can pass on scripted traces while the cycle and the wrong-behavior checks were never run.

Keep the root walk for the subscriber check, and add a heap census: every managed object the VM still holds after drain, including objects no program root reaches. Fail the fixture when that set is non-empty. Make the named counterexamples, with the LLP 0001.003 §3.2 trace, the subscription acceptance test. A seeded wrong body is one more fixture whose trace must disagree. Leave incumbent and repair-turn comparisons as measurements run on that executable, and say so; a passing `examples/subscription` suite alone is not M1 evidence.

### 3. A stack bytecode VM is not required for suspension

The plan's reason for bytecode is that a tree walker cannot suspend mid-expression without a continuation machine, and that LLP 0001.003 §3 calls Pilot an IR interpreter. LLP 0001.002 §11 already fixes the continuation: an `async fn` is a state machine, and `await` is the only suspension point. Splitting each async body into blocks at `await` is that machine. Each block is an await-free expression and can be interpreted directly, with the task parked on an operation id between blocks. The scheduler, task stack, and "nothing moves between session operations" rule stay as the plan describes them.

A separate instruction set, and a lowering from `Tables` into it, is a second semantics that has to stay aligned with the checker. That join is the long pole between the semantics lane and the Pilot lane.

Lower only at `await`, into a list of blocks that still refer to the checked AST, and interpret the blocks. Add a bytecode ISA later, if a second target needs a stable lowering input.

## Decisions

| Decision | Judgment | Confidence |
|---|---|---|
| Rust, stable, edition 2024 | Keep. LLP 0005 §4 item 9, sum types, and the products' agents all point here. | 88 |
| No external crates | Keep. The style rule prices a dependency as a budget choice, and hand-written JSON and SHA-256 are small beside the checker. | 80 |
| Stack bytecode VM | Change for v0. Split at `await` and interpret the blocks. | 72 |
| Static/dynamic split | Keep. Region escape and the second-class view, move, resource, effect, and `uses`/`provide` rules are local static checks. Access reservations, iterator invalidation, `Err(Closed)`, integer traps, and retention stay dynamic and labelled. That is the M1 allowance, and region escape stays static ahead of M2. | 84 |
| Prelude of `#[intrinsic]` signatures | Keep. The slice's library should be signatures the checker reads and bodies the VM runs. | 90 |
| `Caps.fake()` as the test-only root | Keep for v0. A test `provide`s from that root. That satisfies LLP 0001.002 §9.2 and §12 without a manifest schema. | 68 |
| Cargo workspace, `crates/*`, conformance fixtures, examples, 1,500-line cap | Keep the workspace, the single executable, `tests/conformance/`, `examples/`, and the line cap. Keep the pipeline in one crate until that crate runs the slice; split when the line cap requires it. | 74 |

## Verdict

Rust, the intrinsic prelude, the static/dynamic cut, and a test-only fake root are sound v0 choices. The plan still builds the wrong artifact: a portable-profile compiler whose acceptance list can pass without the subscription experiment, on a serial path that will not finish in one to three days. Done means that experiment running under an await-split interpreter, with a heap census that can see an orphan cycle.
