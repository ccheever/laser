# P43 argument reservations — xAI panel review

**Reviewer family:** xAI
**Provider / runtime:** Grok CLI; grok-4.7, xhigh, dontAsk
**Reported model:** Grok 4.7
**Date:** 2026-10-24; started 2026-10-24T14:38:43Z, finished 2026-10-24T14:41:45Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; one pass on the frozen decision packet; repository at 1157bdce9bc5b46b46273f7baf91afe85e055d99
**Input SHA-256:** `96e5b0b4c9f8142619bdb5e9dc527966e4eb896aa8117a8c2dcb18d055a1c2cc`
**Response SHA-256:** `faf42962cd8ea76741dfe5c7a424f6a31906b03479b1d2bbfe0352857d5a7a8c`

[observed] Independent review of the [decision packet](0007-p43-argument-reservations.panel-input.md). The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

**A.** Confidence: **74**. Also put a source location on the native `E_ACCESS_CONFLICT` that remains for handles and for indices the checker cannot decide. Leave P43's meaning alone.

1. A local-path conflict is inevitable, and the checker already accepts it while native code either traps at the same evaluation point or refuses the call. A guaranteed trap is a compile error. That is the failure the B-tree author paid for in runs. C keeps the checker approving programs that cannot run.

2. B adds no programs that a `let` cannot already express. It legalizes only a copyable read in a later argument, which is a snapshot, and the author already hoisted those. The price is a second reservation state, reserved but not exclusive, shared by the Lean model, Pilot, and both emitters. That state is sound only if a copyable value cannot carry a handle or any other live alias to the reserved place. This language's hard aliasing cases are handles and indexed places.

3. The rule agents can learn is one sentence: exclusivity starts when that argument is evaluated, receiver first, left to right. B opens a window in which some uses of a reserved place are legal and others trap, for ordinary calls as well as methods, including inside later arguments. Rust's two-phase borrows are a narrower patch on method desugaring, and they remain a standing source of mistakes. Agents with no Laser corpus will keep probing B's boundary.

4. A must treat every projection of a reserved local as a conflict, including a dynamic index: `inout t` overlaps `t.leaf[y]` for every `y`. The undecidable residue is handles and sibling indices that only sometimes alias, not a child versus its parent. If "decidable" excludes dynamic indices, A misses `node_alloc(t, t.leaf[y])`.

**Strongest argument against A:** an `inout` method whose argument reads the receiver is the normal call shape in a B-tree or store, and Rust legalized the copyable form because the hoist showed up constantly. If copies cannot smuggle aliases, B plus A for whatever B still forbids is the better long-term language, and A over-weights a one-`let` ceremony.
