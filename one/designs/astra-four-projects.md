# Keep Rust in production. Give S one real boundary to cross.

**1. What changes.** I’d keep S’s syntax, single owners, short loans and runtime checks. Execution and proof should still read the same typed operations, including failure exits and cleanup. I’d change what we need to know about a call. Give each separately built module an explicit interface covering layout, ownership, effects and failure. Prove callers against verified contracts. Mark foreign assumptions and leave dependent claims conditional. A missing proof never blocks an ordinary build.

**2. Compared with today’s S**

- **Two-way C and Rust calls get easier.** One type table can generate headers, Rust declarations and checked adapters for both `pub` and `extern`.
- **Runtime dispatch gets harder to prove.** Today’s named function arguments specialize to known bodies. An open method table needs a contract every implementation meets.
- **Owned closures get easier.** Captures form a record with explicit moves and drops. Escaping loans stay illegal.
- **I/O and thread waits get easier to express.** Explicit exits give cancellation a cleanup path. Today’s `wait` forbids owning lists, so suspended frames need their own ownership rules.
- **Booting without an OS gets a little easier.** Explicit effects expose allocator and thread dependencies to reject or supply. Interrupts and device memory still need machine rules.
- **Debugging gets easier.** Carry source locations and lexical slot identities through C emission so a failed guard points back to the expression.
- **Cheap rebuilds get harder to guarantee.** The slice inlines callees for proof, while today’s `stops` already reasons per function.

**3. First break at a million lines.** I’d expect a private edit to a widely used generic to invalidate proofs across many specializations and callers. Cache code by concrete body and dependencies, caller proofs by contract, and recheck the edited implementation. Measure edit latency, peak memory and invalidated functions before adding more proof rules.

**4. Migration.** First ship the binding generator on today’s compiler. Round-trip a Rust storage request through S and back to a Rust disk implementation, including a failed read, with no handwritten C. That alone removes glue even if we stop. Next compare the new operations against today’s compiler in parallel on results, stops and cleanup. Add modular proofs, then switch one module at a time behind the same interface, retaining the old build for rollback.

**5. Rust with better tools, 80% confident.** The slice built two kernels faster but ran split 5% slower and never measured Rust. I’d switch bets if a mixed server subsystem and a UI host showed fewer missed defects and cheaper changes than well-tooled Rust at comparable rebuild, runtime and memory costs.
