# Laser v0 implementation plan — Grok directional review, pass 2

**Reviewer family:** Grok
**Provider / runtime:** grok CLI 1.0.52; grok-4.7; xhigh
**Reported model:** Grok 4.7
**Date:** 2026-10-21 (Pacific); started 2026-10-21T10:59:20Z; finished 2026-10-21T11:12:28Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; pass 2 on the revised plan; read-only sandbox in the repository at 650d882d12720b124fb7ed4b71660bd661a2ac90
**Runner exit:** 0
**Launch PID:** 57642
**Input SHA-256:** `2bc90ef36439207c28e39dc77d9a4f1ea6b52cddc910834b3b8b03813523a456`
**Response SHA-256:** `c73439a04cc8c57715f9f53537afdaa200bdc650354377661a50cee9d7a6d837`

[observed] Independent second-pass review of the [frozen packet](0007-v0-implementation.panel2-input.md): LLP 0007 as revised after pass 1, with read access to the corpus and the shared crate interfaces. The seat did not see the other pass-2 responses. The response below is unabridged and advisory; it ratifies nothing.

---

I'll read the revised plan against the language spec, the toolchain spec, and the shared interfaces the lanes already build on, and report only if the direction itself is broken.Grok 4.7

## Fundamental issues

### 1. Inline task values on an OS-thread stack are roots that `unsubscribe` and the census cannot name

The subscription slice is defined by closing while a fetch is still pending: detach the task's captures, keep the operation-owned buffer and a fenced completion token, and release the listener closures at logical close (LLP 0001 §8.2, LLP 0001.002 §17.1). The revised execution model puts value-form data inline and passes the arena as the baton. An index is `Copy`, so the exchange duplicates it. The worker's copy stays in the blocked thread's environment: the client handle, the registration, and the listener closure.

The closer runs with the baton and can edit only the arena. Clearing the heap registration leaves the inline indices in place, so the suspended task still roots the application graph. On resume the program's generation check suppresses the listener call, which is why acceptance item 15 still goes green. The thread then exits, the inline roots disappear, and a post-drain census of the arena sees a broken cycle.

That is the failure §8.2 names: the operation retained the application graph merely to suppress the callback. The decision "indices cross the baton, so the census of the world is exact" does not hold, because the live roots of a suspended task are the ones left behind on the thread. Moving `World` through a channel from inside the recursive walk has the same shape: the walk's frames still own the values at the moment of the exchange.

Park each task as an arena frame holding only the locals live at `await`, on one scheduler thread, interpreting await-free blocks of the checked AST. §11 already says an `async fn` is that state machine, and `step` is "run one block." Logical close clears capture slots in the frame. The census and the closer then see the same roots the language retains. An OS thread per task adds a second continuation the milestone cannot edit; once the frame exists, the thread is spare machinery.

### 2. The retention oracle still samples the heap after those roots are gone

§8.2 asks for two measurements. While the completion is outstanding, the retained set is the operation-owned buffer, its handle, and the fenced token. After drain, that set is gone and an orphan cycle is still visible. The plan runs the census after drain and uses the root walk as the other check.

After drain, a task that held the client graph until it woke has already dropped it. The subscriber-root walk is empty because `unsubscribe` cleared the subscriber's own edge. Both a correct program and a program that pinned the graph for the whole pending window match the declared baseline. Item 16 going green does not distinguish them. A deliberately orphaned cycle that lives only in the arena can still be detected later, so the new fixture can pass while the in-flight leak the experiment is for is never observed.

Take the census at the pending point, after close and before the scripted completion, and again after drain. Count every stored index, including indices stored in objects unreachable from roots and in parked frames. Eliminate zero-count objects to a fixpoint. Anything left with no path from a root is an orphan cycle. The pending snapshot's retained set is the buffer and the token.

## Verdict

The slice shape, the `unsupported` enforcement mode, the vertical-then-feature lanes, and the Rust builtin table ahead of `std/prelude.lsr` are a coherent way to get `examples/subscription` executing with the named static and dynamic failures. Confidence that competent execution yields the running slice the plan defines as done: **64**. The happy path, the fences, and the trap/static fixtures can land; the retention result that defines this milestone stays unmeasured under the baton continuation and a post-drain census, and the written fixtures stay green when the application graph is held until the worker wakes.
