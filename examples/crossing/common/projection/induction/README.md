# Can O2 check a K loop all the way to a P proposal?

December 20, 2026. Draft evidence for [LLP 0049.017.014](../../../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts).
[Recommendation](../choice.md) · [K byte and access model](../cells/README.md) · [Earlier reader trial](../installed/README.md) · [Direct supplier](../inplace/README.md)

[observed] **One unchanged induction rule covered both installed K
loops.** We used O2's rule to derive a finite execution through every
iteration, return and refusal. The second call starts on the memory left
by the first. We used the two outputs of an Ibex3 liveness worker to
exercise all four pairings. P's settlement proof can use the same
result contract with another supplier.

[inferred] **Keep the execution rule and the publication contract.
Revise how an author supplies the local steps.** There are 1,349 new
lines of Lean, including controls, for two 19-word bodies with 17
identical words. The 142-line loop module is shared. The instruction
proofs still name physical cuts, immediates and scratch registers.
Derive straight-line steps from the linked graph and ask the author
for a relation at the cut and an argument for progress. Stop adding
another K-specific execution rule for each new loop.

## What the proof checks

[observed] [Replay](replay.py) extends the [existing build](../cells/replay.py).
The driver checks each symbol, clobbers, address and final words
against the same executable used in the native differential. The
original K proofs and the new proofs import the same word definitions.
The new execution path uses the [external Arm64 semantics](https://github.com/google-deepmind/code-verification/tree/af5086ea93b3b41e989462d01991333ff78d5553/arm64-semantics).
The ISA proofs use O2 at `843bf3dd`. Its unmodified `Core.lean`
supplies `Move` and `drive` under the module name `O2.Source`.
We used `Path`, `Edges`, `Image`, `Effects`, `Cells`, `Save` and
`Induction` unchanged. No Ibex decoder theorem or K execution
equation is a premise of the CPU proof.

| Where | Obligation |
| --- | --- |
| [Entry and exit](StageEntry.lean) | The two length arguments use only 32 bits. Odd or oversized input refuses. Empty input succeeds. Each exit writes the result to the caller's cell, clears status and returns to the original link register. |
| [Physical transfer](Chunks.lean) | A 64-bit load and store use x8. Paired 32-bit operations also borrow x9. The byte update and required permissions agree, including both halves of the pair. Only the second implementation can change x9. |
| [Loop](Cycle.lean) | The cursor tracks remaining pairs, two addresses and memory. Each back edge decreases the rank, re-establishes access permissions and preserves executable bytes. The computation has the same result for every fallback. |
| [Call](StageCall.lean) | Given the installed text and permissions, the external model supplies a nonempty path and progress through every successor. SP, unborrowed registers, outer CPU state, mappings and executable text survive. The complete memory equals the specified sequence of writes. |
| [Bytes](Represent.lean) and [two calls](StagePair.lean) | Prove agreement on every addressable byte. The second call inherits memory. The host reads the flag after each call and reads exactly `32*n` active bytes from each result after both successes. No private tail length is an input to extraction. |
| [Supplier](SupplyISA.lean) | `Policy.provide` needs permissions, loaded words, a disjoint initialized loan and both source lengths. It establishes that an outcome exists and every allowed outcome is the original pair on success or no proposal on refusal. `Policy.through` applies P's serialized decision to any such supplier under Ultra's worker, occurrence, budget and ticket assumptions. |
| [Concrete caller](PairLayout.lean), [receipt](OfferISA.lean) and [bindings](InstalledPair.lean) | Both bodies occupy their real addresses in one modeled memory. On the second function of Ultra's example, every successful proposal commits generation eight from seven. Repetition cannot advance it again. A newer issue stops the old commit. A late refusal leaves any slot unchanged. |
| [Retry](Retry.lean) | After success, refusal and a second attempt on the resulting memory, the flag reads 1, 0, 1. Both payloads and both original tails are correct. The proof uses the exact memory after refusal. It stops at readback. |

[observed] `Sent` records a physical observation. It cannot establish
that the two destination buffers are distinct. If both point at the
same writable range, both results could contain the second value.
The required `Twin.Loan` rules out that call. Use `Policy.provide` for
the value guarantee. The generic settlement theorem and the concrete
example independently use Ultra's original receipt theorem. The two
invocations share memory. Register setup, host control and readback
between them remain trusted. P supplies a model of serialized issue
and publication. The proof does not cover a running scheduler,
crash recovery, lifetime after publication or a native P implementation.
Ultra's producer runs under its own separate linked model. There is
no whole-process machine proof.

## What failed in review

[observed] [Astra](../../../../../llp/reviews/0049-loop274.astra.md)
and [Neon](../../../../../llp/reviews/0049-loop274.neon.md) challenged
the independence of publication and its length. A draft allowed asking
for two rows after copying one. It could return 51 and 35 bytes,
including private data. This was a defect in the experimental statement.
The closed one-row example and native fixture always used the right
length. We bound both register lengths, quantified over proposals,
checked the actual decision and added retry on the same memory.

[observed] [Further](../../../../../llp/reviews/0049-slot274.astra.md)
[review](../../../../../llp/reviews/0049-slot274.neon.md) exposed the
opposite mistake. A short private view could truncate a result even
when the register lengths matched. We removed private capacity from
the observation entirely. [Final](../../../../../llp/reviews/0049-extent274.astra.md)
[review](../../../../../llp/reviews/0049-extent274.neon.md) found no
blocking issue in the scoped claim. The reviewers saw the new proof
audits before the final cold run.

[observed] [Controls](Boundaries.lean) prove complete lengths, reject
the two-row mismatch and exercise refusal and empty success without
mapped payloads. Separate interpreter checks run with dirty high bits,
shift a store while retaining success, drop the refusal store after
a real first success and remove the last source, destination or reply
byte. The edited images run only in Lean. Two additional checks feed
the CPU readback to P's policy for distinct functions. They change the
occurrence and each half independently. The previous exact cache
entry misses. Partial reuse is possible. The 48-step limit applies
only to those tests.

[observed] We replaced a bit-vector tactic that introduced native
evaluation in one byte-order proof with associativity of bit-vector
concatenation. The driver checks 17 additional declarations against
the existing axiom allowlist. The guarantees are conditional on the
pinned model and trusted extraction of the loaded image. K's ordered
access trace is still a separate interpretation. Uniqueness follows
from the exact memory equations. We did not prove a general CPU
determinism theorem.

## Replay and costs

[observed] On Apple Arm64 the fresh replay of both images at
`0x100001240` and `0x100001290` passed all 17 additional audits, the
23 earlier audits and the interpreter controls. The unchanged native
harness compared the portable procedure and both K bodies in nine
ordered combinations against pinned Ibex3 Rust answers. Mini React
Runtime contributed 66 functions, 3,808 rows and 243,712 live bytes.
Sloppy React Dashboard contributed 47 functions, 3,133 rows and 200,512
live bytes. All matched after a late refusal and retry. Only the four
machine combinations have the new external execution proof.

[observed] One run took 104.76 seconds wall time, including 59.119
seconds for the worker and receipts and 45.070 seconds for K linking
and proofs. The latter includes 18.370 seconds for 20 Arm64 modules,
4.338 seconds for O2 dependencies and 13.444 seconds for induction
and the new checks. macOS `time -l` reported 1,165,230,080 bytes
maximum resident set size including build tools. These are replay
costs. They do not measure the sum of concurrent memory, edit latency
or application performance.

[inferred] Keep Rust in production. The same graph and work behind
equivalent Rust and direct construction into exclusively owned
storage are essential controls. Time retries and consumers, record
peak live storage and pair samples before drawing conclusions.
A copy can lose to a different implementation in either language.
Move the grant across a helper and test direct construction next.

Use the [K fixture instructions](../cells/README.md#reproduce) through
bundle creation. Use local repositories `O2` containing `843bf3dd` and
`MODEL` containing `af5086ea93b3b41e989462d01991333ff78d5553`. O2's
`o2/target/isa/arch` works for the latter. The driver reads committed
objects and builds in a fresh temporary directory. Run here with
the same `PATH` and `LASER_LEAN_CHECK`.

```sh
/usr/bin/time -l python3 -Bu replay.py "$KIT/laser" "$P" "$U" "$work/bundle" "$O2" "$MODEL"
```
