# Laser v0 implementation plan — Claude directional review, pass 2

**Reviewer family:** Claude
**Provider / runtime:** Claude Code CLI; claude-fable-5-1; xhigh
**Reported model:** Claude Fable 5.1
**Date:** 2026-10-21 (Pacific); started 2026-10-21T10:59:20Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; pass 2 on the revised plan; read-only sandbox in the repository at 650d882d12720b124fb7ed4b71660bd661a2ac90
**Runner exit:** 0
**Launch PID:** 57640
**Input SHA-256:** `2bc90ef36439207c28e39dc77d9a4f1ea6b52cddc910834b3b8b03813523a456`
**Response SHA-256:** `048c37b00542921190c69b90d45857bc4782476560876139e8dc6603ffa35e5d`

[observed] Independent second-pass review of the [frozen packet](0007-v0-implementation.panel2-input.md): LLP 0007 as revised after pass 1, with read access to the corpus and the shared crate interfaces. The seat did not see the other pass-2 responses. The response below is unabridged and advisory; it ratifies nothing.

---

I have what I need: the plan, the spec sections it leans on, the shared crate interfaces, the prelude, and the three first-pass reviews. Writing the review now.

Claude Fable 5.1 (model id `claude-fable-5-1`), one seat on the second pass, read-only.

## Fundamental issues

**1. The census is exact only if the world holds every root, and the thread-baton model puts the most important roots on parked Rust stacks by default.**

The heap decision says values are plain data holding indices "so they cross the baton" and this "makes the census exact." That holds for values stored in the arena. It does not hold for the references a task itself holds: its locals, its `own` arguments, the captures of its async block, and the temporaries of a partly evaluated expression. A tree walker's natural shape is `eval(world, env, expr)` with the environment and temporaries in Rust frames. Under the baton model those frames belong to a parked OS thread, and the census, running on whichever thread holds the world, cannot see them. The spawned subscription task is exactly such a task: parked at `await net.fetch`, holding `client` and the generation counter, during the moments the fixtures care about (after `unsubscribe` with I/O pending, and while a late completion is delivered). A census that skips parked tasks reports a false baseline; one that counts their references as absent reports false orphans. The same gap recurs in-thread: `await` is a prefix expression, so `Client { state: s, rows: await fetch() }` holds `s` in a Rust temporary across the exchange. Finished tasks matter too: an arena that never frees must release a finished task's captured environment at task end, or "after drain the slice returns to its baseline" fails on every run.

This is fundamental because it is the one place where the two new decisions (baton threads, trial-deletion census) touch, and the plan asserts exactness without stating the condition it depends on. It is cheap now and a restructure later, and the pilot lane is already writing the evaluator.

What I would do: write into the pilot interface, before the evaluator's shape hardens, that every Laser binding lives in a per-task frame stack inside the world, that a task's Rust stack holds no `Value` across a baton exchange, and that finished tasks drop their frames and captures. Either keep an explicit per-task operand stack in the world for evaluated-but-unconsumed temporaries, or have sema normalize `await` to statement position (the right-hand side of a `let`, an expression statement, or the direct operand of `?` there) so nothing is in flight at an exchange. Make the fake `Net`'s pending-operation records a named root set distinct from task frames, so the "pending operations retain only their buffers and a fenced token" fixture is a reachability question the oracle can actually ask.

I found no second or third issue that rises to this level. The rest of what I checked is below.

## Verdict

The revised direction is sound. The tree-walking evaluator with baton-passed task threads is the right simple design: with one thread running at a time, `await` as a channel exchange is a coroutine without a continuation machine, determinism follows from the scheduler alone, and the Rust mechanics work (the task takes the world out of an `Option` at the exchange, the AST and tables are shared immutably, no arena borrow can outlive an `eval` call). The nested-loop alternative that avoids threads is unsound when a task awaited inside another's frame completes after the outer one must resume, so threads are the correct trade. The trial-deletion census is exact for a never-freeing arena once roots are complete, and it is simpler than real reference counting in the evaluator. The `unsupported` mode is honest and keeps the subset tied to the program. Phase A by stage behind fixed interfaces, then Phase B by feature, is the right cut.

Details I verified that are not directional, listed so the lanes do not trip on them:

- **The prelude's `Task` contract forces a decision the slice must make.** `Task<T>` is an exactly-once resource whose only close is `! {async}`, while the spec sketches `Subscription.close(own self) ! {io}`. `observe` must either store the task and make `Subscription.close` async (then `using sub` relies on async close at block end, which `using scope` already needs), or the prelude gives `Task` a synchronous close that detaches the join handle and leaves the scope accountable. Either works. Pick one before the fixtures lane writes `observe`, and say what `task.close` does.
- **Spawned threads on macOS default to a 512 KB stack.** A tree walker over a large `Value` enum will overflow it on modest Laser recursion. Set the stack size explicitly.
- **Nothing iterated may be a Rust `HashMap`.** Item 18 (byte-identical traces) will catch the leak, but the evaluator's reservation table, arena walk, and census should be ordered structures from the start.
- **Containment rules apply to declarations and stores, not expression types.** `decode` returns `Result<Message @r, DecodeError>`, which the §8.5 table would reject if applied to transient types. `promote` must strip the region from its argument's type rather than unify through it.

Confidence that the plan, executed competently, yields the subscription slice it defines as done: **65**. The number is capped by breadth rather than design: sema needs inference variables, effect rows, region substitution at calls, and four static ownership checks; Pilot needs reservations, fakes, fencing, the census, and the session. The vertical slice (items 1 to 8) I would put above 85. Fixing issue 1 now moves the retention and lifecycle items from "likely rework" to "likely first try" and is what the 65 assumes.
