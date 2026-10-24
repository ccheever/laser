# P43 argument reservations — Claude panel review

**Reviewer family:** Claude
**Provider / runtime:** Claude Code CLI; claude-fable-5-1, xhigh, plan mode, packet on stdin
**Reported model:** Claude Fable 5.1
**Date:** 2026-10-24; started 2026-10-24T14:38:43Z, finished 2026-10-24T14:41:45Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; one pass on the frozen decision packet; repository at 1157bdce9bc5b46b46273f7baf91afe85e055d99
**Input SHA-256:** `96e5b0b4c9f8142619bdb5e9dc527966e4eb896aa8117a8c2dcb18d055a1c2cc`
**Response SHA-256:** `aa645059efef00a5bee5ca9b60a3f304f30c7c0f2ea2b3eb151743bc6b52238b`

[observed] Independent review of the [decision packet](0007-p43-argument-reservations.panel-input.md). The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

**Choice: B, with A applied to what B still forbids. Confidence: 0.8.**

1. **Why not A or C.** C leaves a statically decidable error to be found by running, and the native lowering already proves the decision is cheap, since it makes it today. A moves the error earlier but keeps it, and the error is a false positive: `ys.push(ys.len())` is safe under any reasonable reading, because the read finishes before any mutation can start. A also helps only where the checker can decide. The same shape with an object handle, `node.put(node.get(k))`, stays a run-time trap, so authors learn the hoist from the local case and must remember to apply it where the compiler is silent. B gives one rule for both halves, because Pilot's dynamic reservation can hold a Reserved state for handles just as the checker can for locals.

2. **B is a strict relaxation, which is what makes a four-artifact semantics change acceptable.** No program that ran under P43 behaves differently under B. Only traps turn into successes. The soundness argument is one sentence: between reservation and activation nothing writes the place, because the callee has not started and writes through other paths still conflict, so every read in the window sees the value the callee will receive. The Lean model gains one state, Reserved, that permits reads and forbids writes, and transitions to Exclusive at call begin. Tree Borrows shows this state simplifies rather than complicates an aliasing model.

3. **B must be specified as a check at activation, not a check during evaluation.** The option text says "non-copyable lends still conflict," but `ys.len()` lends `ys` read-only to compute a copyable result. Read literally, that lend conflicts and B fails its own headline example. The correct rule is Rust's: during the Reserved window, writes to an overlapping place trap immediately, transient lends are fine, and at call begin any reservation still live on an overlapping place conflicts. The checker refuses the decidable residue, which is overlapping `inout`/`inout`, a lend that is still live at the call, and a write in a later argument, with a fix-it. Pilot traps the rest.

4. **Close the target divergence at the same time.** Today the native emitter refuses a call whose overlap depends on run-time indices, while Pilot runs it and traps only if the indices collide. A program accepted by the checker must mean the same thing on every target, so the checker is the only place that refuses and emitters emit the dynamic index comparison. B shrinks this residue to the `inout`/`inout` and live-lend cases, since a copyable read from `xs[j]` no longer raises the question at all.

5. **Strongest argument against my choice.** This changes core semantics across the Lean model, Pilot, and both emitters in the middle of an improvement loop that is measuring the language against Rust, for a convenience that A's fix-it makes nearly free for an AI author, who applies a one-line hoist without a run. Two-phase borrows are also the one feature of Rust's aliasing model that resisted clean formalization for years, and a language selling a simpler model than Rust spends some of that claim by importing them. I still prefer B because the authors write Rust-shaped code, Rust accepts this pattern, and being stricter than the baseline on a pattern the baseline deliberately fixed is a regression in exactly the comparison that matters.
