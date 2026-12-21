# Could P carry K’s machine procedures?

December 20, 2026. Draft update to [LLP 0049.017.014](../../../../llp/0049.017.014-machine-control-across-languages.research.md#decision-to-test).
[Initial replay](README.md) · [SIMD follow-up](mixed.md) · [Earlier O survey](../directions.md) · [Independent CPU model](installed/README.md) · [Linked loops](induction/README.md) · [Direct reader](inplace/README.md) · [Producer to reader](handoff/README.md) · [Acquisition to pin](banks/README.md)

[confirmed] Charlie Cheever asked on December 20 to evaluate a shift
toward 45% machine control, 30% executable verification and 25% transfer.
K, O and P can all supply parts of the eventual language. Keep Rust
in production.

[inferred] **Try P as the place to state what a client needs. Keep the
machine semantics independent.** P can accept a replacement that manages
its own addresses, registers and instructions. A final answer alone
loses information a caller needs. The supplier can return the right
number, corrupt a live register, touch a forbidden location or omit a
required write. We reproduced each distinction in the packet model.

For the next cycle use **35% control, 40% verification, 25% transfer**.
This is a judgment about the next obstacle. No experiment measured
an optimal allocation. K already expressed the fast counting algorithm.
The initial caller proof stopped before the first large validation loop.
Even the short path required 814 lines of additional Lean across three
files, counting tests and comments. Matched Rust runs the algorithm
behind the same P entry. Spending more on finding another fast loop
would leave this question unanswered.

| Effort | What to produce | What would change the choice |
| --- | --- | --- |
| 35% | Keep K’s register, layout, instruction and call control. Let an author supply block preconditions, effects, a back-edge invariant and rank, return continuations and alternative schedules. Check edge implications over the linked graph. | Move toward 45% if an independent author can replace a loop and extract a helper under two register assignments using the same caller proof, and the remaining blocker is expressing a schedule or representation. |
| 40% | Check an uninterrupted run across arbitrary back edges and calls. The mixed replay covers wide validation. Extend the update contract to uniform and narrow-spread successes. Account for branch facts, preserved state, initialized ranges, grants, completion and cost separately. Refuse missing evidence. | Stop expanding K-specific coverage if another checker can consume these procedures and preserve the client guarantees more cheaply. |
| 25% | Translate the same observations to a second, stateful client. Let P’s discovery and O2 schedules propose witnesses. Try Ultra’s independent answer checker and Astra’s linked checker wherever they cover the claim. | Move the procedure checker to the architecture that survives this transfer with fewer proof edits and comparable costs. Keep K as a frozen comparison. |

[inferred] Stop treating syntactic conveniences, new optimization
patterns, standalone tooling and wins over a weaker algorithm as
evidence about the foundation. Retain K correctness fixes, executable
counterexamples, author-controlled machine code and the ability to
check a supplier from another language. A source search, layout choice
or compiler cache can propose an implementation. Independent evidence
must justify its use.

## Evidence that changes the decision

[observed] Read the coordinating LLP 0057.000 working report through
its 02:41 Pacific update (Git blob `32b812b532b111a094203317d0a12f2320c25152`),
and P’s LLP 0062 at `f2c61cb9` (blob
`62caeb4d0dd66e8c39e08941c92d0b840777401f`). Use `git show REV:PATH`
in the named sibling for commits. For working reports, `git hash-object PATH`
identifies the observed contents and does not promise they are archived.
The table reports sibling results. Only the [private replay](README.md)
was rerun here. No unfinished author submission was used as a template
or supplied to another team.

| Source | What survived a stronger comparison |
| --- | --- |
| 0062, “What has survived” and the checkpoint regressions | A P liveness supplier got every incoming bit right but 5,214 live-across bits wrong across 113 functions. Ultra refused both Ibex3 modules. Fresh checks took 9.25 and 7.04 ms versus 7.79 and 5.75 µs for exact reuse. This validates those answers, with no universal theorem about that worker. |
| laser-o-ultra `dfc10070`, `ultra/ibex/wire/observe/README.md` | Its linked graph builder reaches all rows, four output words and whole memory on the nonempty path. Retain the separation between that execution proof, host preparation and the solver. |
| laser-o-astra `e646fb44`, `examples/o-astra/LOCATIONS.md` | Linked UTF-16 evidence is useful even where timing reverses. Lookup took 0.743/0.736× shipping Rust but 1.122/1.132× inlined Rust. No suite compile win followed. |
| laser-o2 `eaeb1689`, `o2/evidence/relax-small/README.md` and `identities.txt` | Eight objects reused one proof identity. Post-export selection took 11.44 ms, strict replay with rebuild 643 ms and proof storage 61.7 MB. Against expert Rust one large skewed case won, short calls lost and four cases remained open. Their follow-up `12d7aa12` withdrew the combined schedule. Kernel allocation was zero but the integrated caller needed 2 MiB extra. |
| laser-o3 working blob `1d56cd6c080274869516b33f1bd215115cc972ca`, `o3/pair/lastuse/results.md` | Estimated frame accesses fell 19–22%. All nine comparisons with the previous allocator remained open. All six isolated sections lost to matched Rust. |
| laser-o-fable `llp/0056.000-laser-o-fable-implementation.research.md` blob `5bc545a7d51197872fb7996657feaa73057a366c` and laser-o-neon `75e546be` | Fable’s updated census reports 72 of 209 release functions versus 158 pinned, including 73 with loops and 20 with calls. The local proofs check stack and register return. Composition across stretches and calls remains a paper argument. Try connecting these local obligations with K’s call rule. Neon removed a vacuous interprocedural proof. Count reachable verified calls in the selected executable. |
| laser-o4 `b9289d3b`, laser-o5 `70242642`, `llp/0061.001-residual-evidence.rfc.md` and 0062 | A naive scanner mapping disagreed on 44,800 of 65,536 two-byte strings. Equality from reset misses a live handoff. P’s inferred one-register conversion passed 83 histories and 2,425 other cuts at each link. No general state translator follows. |
| 0057.000, “What must survive a replacement?” and 0062 | A checked moved prefix can become quadratic. On 128 one-byte arrivals followed by LF the guard compared 8,256 byte pairs and copied 8,256 bytes. Authority to rely on unchanged data can matter more than the loop schedule. |
| 0057.000, stateful author pilot and Rattle, plus 0062 writer and decision trials | Three paired stateful tasks took median 73.99 s in P and 45.31 s in safe Rust with different guarantees. With the decision checker corrected the apparent lead became 20.09 versus 19.98 s. Derivation took 26.3 versus 44.8 s for two existing writer rules. Proof obligations and prior setup differ. Keep Rust with Rattle checks on supported targets as an alternative. |
| 0057.000, P–Bun catalog, and laser-p `761d198d`, `p/once/inline-notes.md` | A delimiter scan won against a TS loop yet took 4.53/5.08× the built-in at 8 KiB. The Rust transactional control inlined a generated decision and kept publication after success in its inspected builds. Neither gives a proof of a new native caller. |
| laser-p `c8c3f88e`, `p/once/PLAN.md` and `summary.csv` | On revision A, P won the mixed batch against Rust with the shared helper in both placements, yet lost both to inlined Rust. On revision B P took 1.22–1.24× inlined Rust on mixed and lost the retry to both Rust versions. Keep both baselines. |
| laser-p `4c163b78`, `p/once/replay.txt` and `shape-notes.md` | The edge checks refused early publication, stale budget and wrong advancement. The separate source matcher still depends on a specific Python idiom. Keep the transition witnesses independent of that matcher. |

## What changed during the mixed replay

[observed] The strongest linked application evidence in this comparison
now comes from **O Ultra**. At `ae612494`,
`ultra/ibex/wire/observe/loop/README.md` reports a proof from the
nonempty Ibex3 graph builder through conditional solver calls to
the caller's success check. It relates both arrays to the independently
accepted bytes. The replay covers 551 words and 132 blocks. Rescheduling
11 blocks in the model reused the other 121 transfer proofs and the
semantic proof. Native and modeled answers agreed on 444,224 bytes.
The revised instructions ran only in the model. Fixed cut addresses,
layout and host entry premises remain. The effort reports 7,208 lines
of Lean before generated proofs.

[observed] Three more sibling reports constrain the comparison.

* O2 `ea9d34b7`, `o2/evidence/consensus/README.md`. A check spanning
  749 linked instructions coexists with a short-call loss against all
  three optimized rivals and five open primary comparisons. The source
  law and instruction check still trust the projection between them.
* Astra `029f3982`, `examples/o-astra/rattle/WHOLE.md`. Two x86-64
  implementations share a specification. Rechecking loaded bytes on
  three folds gave whole-process ratios of 0.781–0.920 to Rattle.
  Startup contributes to these results.
* O3 `9a6b3a4c`, `o3/reader/live/README.md`. Median warm opens took
  1.11 ms through an imported client and 32.13 ms through a fresh CLI
  on an exact hit. A different document took 216.40 ms. Measure actual
  edits separately from exact hits and include resident memory.

[inferred] **Keep testing Ultra's block transfer rule before investing in a
new K proof generator.** The [first shared replay](exchange.md) checks a
reschedule of the K loop edge and stops at the address calculation.
Keep P's customer relation outside that rule.
On an unchanged client, change a temporary inside one block, then a
live register across a cut, then the storage layout. Record which
proofs actually survive. The [mixed K replay](mixed.md) adds a
second workload with a scalar-to-SIMD handoff. Prefer the checker
that admits both workloads with less repeated proof work. None of
these sibling measurements was rerun as part of the packet replay.

[observed] P's subsequent `5045b8e5`, LLP 0062 and `p/blocks/README.md`,
strengthens that recommendation. A wrong price changed approval with
five credits. With two credits, final bytes and integer registers
matched but the wrong price still reached the decision. Checking the
input at its use caught both, including after inlining. Changing just
one incoming guard repeated one of 23 path proofs. This uses a new
trusted checker and a manual connection to the transaction. Its
0.273 ms median resident signature change starts with a structured
edit and a fixed outer contract. Full replay took 285.47 ms.

[inferred] For the first shared memory check, use that same distinction.
Preserve a load's address, initialized range, permission and the value
it supplies at the point of use. Test by changing a producer store and
restoring it after consumption, with the final answer held fixed.
P has already built the edit experiment. K should supply a checked
link between the actual producer and consumer, including the proof of
their common observation, before adding more edit machinery.

## What a common interface would have to say

[inferred] Try a relation between the client’s old view, a permitted
event history, a return or refusal, and the next view. Project a
particular register file and physical memory onto it only at the
boundary. Keep separate predicates for resource prices and who can
replace or publish a result. For a moved buffer, transport a fact
only with an explicit correspondence for the observed bytes and a
live permission. A checksum of final contents cannot justify an access
or a continuation that already ran.

P’s current split between its prefix and ordinary verifiers makes this
expensive. Its observation idea does not prescribe an ISA or forbid
loops, custom conventions or a different algorithm. We found no
fundamental incompatibility in this example. We also have no evidence
that P can infer this relation generally or lower the whole program
with one shared meaning. An observation vocabulary confined to final
values would be fundamentally insufficient. Making every client
import the instruction proof would lose the benefit of P.

## What survived a second caller

[observed] The [private signature replay](hand/README.md) uses P
`5045b8e5` after the initial author trials. The K call theorem reached
the next batch instruction in all four linked layouts. Ultra confirmed
the inputs to the decision. K’s two-credit example restores the original
price after using a wrong one. Ultra’s comparison stops before that
restoration. The two memory models disagree on overlapping writes. This is a concrete
reason to state where machine observations are valid.

[observed] Rechecked LLP 0057.000 (working blob `9e86f2a547a3b143480cc20073a7b467353a29e6`), LLP 0062 through
`abd978b1` and Ultra `d5279335`, `ultra/ibex/wire/observe/reuse/README.md`.
Ultra reports both pinned Ibex3 answers passed on 18 of 20 Arm64
images. The linked worker theorem covered the original plus eleven
rebuilds. Its proof can relate changed live register roles and ignore
dead ones. P’s `61f198f2` found that acquiring a checked pair twice
could still mix generations. The follow-up shows that identical final
files can hide which of two clients won. Those are sibling results,
separate from our replay.

[observed] Ultra’s follow-up `3fd90684` in the same directory links
both final arrays and a pass count to a publication decision on twelve
images. The process exit is a separate input. An abstract slot changes
both arrays together. Atomic replacement and reader lifetime in the
host remain assumptions. P’s LLP 0062 at `7e8188a2` records a caller
whose extra live read prevented close in 15 of 15 trials. Ending that
read before submission worked when the writer rechecked eligibility.

[inferred] On Ibex3 I would now use Ultra’s linked worker and publication
law as the reference. Try transferring K’s local access proofs into it.
Use P to specify which observations require a retained generation and
which can end before the next call. An adapter must still connect real
host storage and lifetime to the abstract slot.

[inferred] Keep the 35/40/25 allocation for the next pass. P is a
credible place to define observations and propose proofs. Its lead as
a language foundation is unproven. K’s proof still needs a handwritten
bridge, and P’s independent load-order test already tolerates more
schedules. Reuse Ultra’s live-state mapping strategy before designing
a K-only calling convention language. Treat private access rights,
the consumer’s live inputs and the identity of the published result as
distinct obligations. Check the first two at the call and the third
where the application actually consumes the result. Keep the smallest
host that supports all three at competitive cost, including Rust.

## What survives a move to another address?

[observed] The [live-set transfer](cells/README.md) started from
LLP 0057.000 working blob `9e86f2a5` and P’s LLP 0062
at `7e8188a2`. Ultra `74a37aa2` now composes P’s actual serialized
settlement rule with the linked worker. We withdrew a parallel K
adapter and used that proof directly. Its caller must still supply
the staged bytes. Two frozen K implementations fill that gap under
explicit storage premises. The proof works on all four pairings,
including a relocated example in which the second transfer can fail.
The native replay matched Rust on 113 functions. The host boundary
and final swap are still trusted.

[inferred] Keep P as a candidate for the client contract. Both K
schedules and a direct handoff of the same bytes would give the
checker the identical proposal. A direct handoff needs a lifetime
proof before we can remove the copy. Ultra already has a stronger
link from the application to instructions on this workload. The
shared contract should admit that proof without requiring a second
machine model. Neither result decides which language should host it.

[inferred] I would still shift ten points from new machine features to
executable verification. The two small K procedures needed no compiler
changes. The replay took 943 lines in seven new Lean modules, including
a closed instance, before the driver and controls. Repetition in that
proof is a better target for P’s discovery machinery than the choice
of instructions. Try deriving a block transition and a frame rule for
a changed transfer width. Demand the same refusal and ownership
evidence. Keep the explicit proof as a control and record repairs,
cold and incremental costs. A proof that merely compares returned
bytes would miss an extra read or a write through the reply pointer.

## Evidence after the freeze

[observed] At handoff I checked the newer working LLP 0057.000
(`2cab0156408dc628216406102d14644686bbe463`, “What connects a lease
to its bytes?”) and LLP 0062 (`08b56e7616d5c3d3c052c133b9d02b78260950a9`,
“Can ordinary P keep the acquired bytes alive?”). These are reports
from parallel work. None of the unfinished implementations or private
test cases entered the replay.

* P reports 15,625 histories and both Ibex3 captures through replacement
  or close. Removing the current bank from the reader interface ruled
  out one wrong implementation. A constant bank still compiled and
  failed an example. The model assumes faithful storage and copying.
* The coordinator’s native comparison reports 12,460 serialized
  schedules. Acquiring a second time mixed generations in 7,962.
  Requiring a separate draft would have prevented safe reuse of
  an unpinned bank in 2,722 cases. P's RAM append remained slower
  than Rust after prefill. The lifecycle result was unresolved.
* O Astra `b3317be7`, `examples/o-astra/INDEX.md`, now carries a
  capacity refusal through a retry into lookup on replacement memory.
  Allocation success remains external. O2 `a9a35bb9`, LLP 0058.001,
  proposes checking the installed decoder with independent Arm64
  semantics. That stronger reachability result is still a proposal.

[inferred] A positive reference count can establish that storage
still exists. It cannot tell a released handle from a second valid
acquisition. Make K prove that a load through the second acquisition
uses its own bank and offset after replacement. Include release of a
copy of the first handle. Give the client both evidence of the chosen
bytes and permission for that particular read. Allow direct reuse of
an unpinned bank only if refusal or interruption cannot make partial
data visible. Try O2’s independent instruction model before expanding
K's decoder to cover this. These findings strengthen the case for
P as the client-facing layer and leave its claim to the core open.

## Can a client keep an acquisition across a replacement?

[observed] The [retained reader experiment](retained/README.md)
kept the frozen K compiler and P's settlement semantics. It used
Ultra `e31e75f6` to publish the storage the producer filled. Three K
implementations, including ordinary K lowered via Clang, discharged
one caller contract from their actual linked instructions. The reader
preserved a specific acquisition through arbitrary modeled operations
that did not retire it. On both Ibex3 workloads the same address
supplied both halves across replacement and shutdown. Another reader's
retired number failed even though the payload was still live.

[observed] Ultra's own measurements at that commit
(`ultra/ibex/wire/observe/reuse/owned/README.md`, 32 paired batches)
put direct publication at 0.903 and 0.864 times the cost of an extra
allocation and copy. Its direct path removed 66 and 47 allocation
requests and 243,712 and 200,512 copied bytes per warm module. Both
intervals against matched Rust still crossed one. These measurements
exclude the new K readers. They support allowing direct placement.
They cannot establish a K speedup.

[observed] O2 `ef7747f7` has since written `Request.installed`
(`o2/lean/isa/Call.lean`). Given a valid request and loaded decoder,
it states both a path and `StepReaches` through return, with the
decoded result and frame. O Neon's `0e134f6f`
(`lean/LaserOCheck/LaserOCheck/Arm64VerifyE2EInterproc.lean`)
addresses faults under interprocedural stack and register premises.
These are distinct claims. I inspected both sources and did not
replay their proofs in this run.

[inferred] **Prefer P for expressing observations provisionally.
Leave the foundation open.** The acquisition relation, procedure
contract and storage discipline transferred. The connection between
host construction, register arguments and accessible storage still
requires trust. Even this small experiment took 839 lines of Lean
including controls and the template. Try O2's existing independent
Arm64 semantics on a K reader before adding any instruction semantics.
Require the same permission and reply theorem. Let P propose which
acquisition and offset survive an edit. Count the proof edits and
compare with supplying those witnesses explicitly in the Rust host.
Keep the near-term 35/40/25 split while that bridge remains manual.

## What changes with an independent CPU model?

[observed] We [rechecked all three linked K readers](installed/README.md)
using O2's existing Arm64 route. In the same experiment we kept K's
access trace, Ultra's ownership model and P's settlement relation.
We proved that reading the right word twice passes the external return
contract and fails K's access contract. A writable reply can also
corrupt a retained allocation on refusal. Proving separation at the
caller establishes preservation for every resident allocation.

[observed] Three parallel findings matter here.

* O2 `16d9946a`, `o2/evidence/isa/README.md`, adds a feasibility
  construction for every admitted decoder stream. It reports six
  replays with shared dependencies. We checked that the six proof
  modules and the build helper we imported from `ef7747f7` are
  unchanged. We did not repeat its decoder measurements.
  A later change, `843bf3dd`, separates logical progress and the
  physical path between loop entries (`o2/lean/isa/Induction.lean`).
  Try its rank, memory stability and result preservation rule on
  the [K transfer loops](cells/README.md). They already vary register
  assignment and access widths. This reader replay keeps its earlier
  pin and makes no claim about O2's later loop theorem.
* P's working LLP 0062 (`e0c2970420cab49ccddcfec06ff48e546d094e51`,
  “Durable work queue”) reports a source edit that passed the written
  requirements but lost a cancellation. An earlier executable rule
  caught it. Rechecking exactly the observed rows took 37.37 ms
  against 305.70 ms fresh over 513 proposals. The smaller packed leaf
  took 1.042 ns per valid event against 0.709 ns dense. This is evidence
  for retaining the reference and discovering witnesses independently
  of how a candidate is chosen. No unfinished P implementation was used.
* O Astra `d0992d5d`, `examples/o-astra/rattle/NATURAL.md`, reports
  68.2 ms median to a correct result across warm decimal-limit edits
  on EPYC. Both systems reused the client proofs. Independent file
  replays were outside the timer. Give interactive reuse and independent
  replay separate budgets when comparing a proof service with K.

[inferred] **Transfer architectural execution to O2's approach.**
Use K to state which registers, storage rights and memory events matter.
Keep the alternative interpreter as a control until the external step
theorem can also account for ordered access. Ask P to infer the smallest
such obligation for a client edit. Test it on the duplicate load,
an unobserved store and a changed register assignment. A client that
only cares about the answer can allow either read schedule. A client
that demands one load must be able to rule out the extra one.
This makes the 40% verification share particularly valuable. It leaves
P's candidacy open. The cost of constructing proofs by hand is still
too high for the result to settle the language choice.

## Can the same rule check K's two loops?

[observed] [Yes](induction/README.md). O2's unchanged induction rule
at `843bf3dd` covers both linked K transfer loops, through the actual
back edges, stores and returns. The second call consumes the first call's
memory. Both access widths support the same value guarantee under a
valid loan. A supplier can substitute a different algorithm if it
justifies the same pre-judgment outcome and its separate access and
ownership obligations. We tested two copying implementations. Direct
construction remains an open test of that separation.

[observed] Review exposed a useful distinction. Agreement on a final
slot could mask two different errors. A requested row count could
admit private tail bytes, or a supplied capacity could truncate the
answer. The final rule makes neither capacity an input to publication.
The supplier must justify both active lengths and access to exactly
those prefixes. P can judge any resulting proposal. The caller still
has to prove the right to keep or replace the storage.

[observed] The coordinating LLP 0057.000 working report
(`900e3876aa9bf742a0d8bcf2f1494e4bc6607b53`) asks whether O2's
separation survives a change of implementation. LLP 0062's working
report remains at `e0c2970420cab49ccddcfec06ff48e546d094e51`. Three
additional public experiments sharpen the question.

* O2 at `9510a316`, `o2/evidence/isa/README.md`, relates three
  installed decoders of 344, 340 and 324 bytes. The last requires
  no stack loan. Layout-specific proof generation remains substantial.
  At `1117cc54`, LLP 0058.002 describes a separate direct-call effort
  with stack arguments and saved registers. Its timing plan is
  prospective. Neither extends this K replay's proof to native callers.
* O Astra at `5061753b`, `examples/o-astra/RECORDS.md`, invalidates
  callers when an imported layout predicate changes. The source
  examples have Lean evidence and native differential tests.
  Both are useful for tracking a grant through a change of layout.
* O5 at `70242642`, LLP 0061.001, gives P two suspended observations
  with identical old control and offsets. The new states need different
  parity. Matching completed runs from reset leaves the live transfer
  unanswered. A migration can need a previously private value.

[inferred] **Keep P as a candidate for expressing observations.
Put O2's rule underneath them.** A minimal result sufficient for
settlement can be insufficient for transfer or cancellation. Require
the caller to specify which continuations it supports. Ask discovery
to infer the evidence each needs, including private state on suspension.
Use K to test a new implementation or convention on a fixed checker.
Keep the 35/40/25 split for now. Writing over a thousand lines of
proof and controls for two closely related loops still leaves too much
work with the verifier's author. These results give us a reason to
share execution semantics now. They do not select a source language.

## Can the caller change storage without changing settlement?

[observed] [Yes for the retained Ibex3 reader](inplace/README.md).
One source of proposals executes two K copy loops. Another exposes
the worker's initialized regions directly. Both satisfy `Provides`
without changing P's decision. A K caller assigns two slices and an
index to registers and branches to either of two existing K readers.
We used the same helper proofs, two real relocations and an unchanged
compiler. The linked check now distinguishes a missing branch from a
valid tail transfer even where falling through gives the right result.

[observed] This is a small implementation and an expensive proof.
The caller has eight instructions. The new evidence takes 910 lines
of Lean including controls, memory layout, the connection to ownership
history and the worker example. The earlier proofs and checkers are
additional dependencies. A complete formal instance covers one row.
Native tests cover 113 functions. The host still has to identify each
allocation and make the correspondence to the worker's memory true.

[observed] Three results changed the transfer priorities during this run.

* The working LLP 0057.000 at `2c537a5c8fd1e179c18549e0bb209923689d4472`,
  “Can a replacement keep the state and lose the receipt?”, records a
  journal edit that swapped request ID bytes. Readers agreed on job
  states while giving a receipt to different jobs. They violated a file
  compatibility assumption. A live handoff needs a rule about how the
  next implementation interprets old bytes.
* The working LLP 0062 at `6e4fcca74ba333ca9bae3fa6caa7836ca8be72b6`,
  “Rechecking source edits”, reports 1.238 seconds across 256 edits
  against 8.084 for fresh evaluation, excluding startup. One selected
  change gained on shuffled inputs, lost on valid events and left full
  inspection unresolved. The path lemma assumes a faithful translation.
  P's earlier bounded reader still copies on publication and projection.
  The direct reader here tests an alternative physical interface.
* O2 at `f14be3aa`, `o2/evidence/units/README.md`, reused six machine
  judgments across 660 edited builds, rechecking all bindings. Three
  p95 times through native answers were 4.884–7.167 ms. Some individual
  edits exceeded 30 ms. These are different units of work from P's
  edits and our cold proof replay. At `8caad1e2`, LLP 0058.003 and
  `o2/GUIDE.md` report an implementation of opening a source helper
  along one path while retaining a call on another. Two checked laws
  supplied 25 steps in an eleven-instruction sum. The compiler still
  checks instantiation and composition. The guide limits open calls
  to 16 levels and 64 inner advances per path. These are small
  examples. Our replay keeps its earlier O2 pin.

[inferred] **Share the representation of a checked call first.** Let P
search for a reusable source path. Carry the logical owner, generation,
initialized ranges and interpretation of retained bytes into a machine
obligation. Import a procedure proof only after checking its input
registers, effects, every target and the caller's continuation on the
new installation. A source path can suggest a witness for those checks.
A new layout can invalidate them even when the returned lists agree.

[inferred] We found one fundamental limit on the choice of observation.
If a client can later distinguish two owners, a proof that identifies
them by their current contents cannot justify that continuation. A
richer P observation can distinguish them. Nothing here requires a
particular source language. The cost of finding that observation,
transporting it to installed code and rechecking only what changed
remains an open engineering question.

[inferred] Keep the provisional 35/40/25 allocation. Give the next
author the same specification with a new split point and a relocated
helper. Count the new proof work and rebindings. Favor P as the front
end if its own checker can find the needed facts at competitive cost.
Favor O2 or a shared core if they carry the same choices with less
translation. Keep K's procedures and controls available to either.

## Can a register contract follow a changed call?

[observed] [The next trial](routing/README.md) kept K and the external
checkers frozen. One hand-written demand checked all four linked
callers. Their three schedules use different registers, selects and
branches. A second demand covered a caller that takes the allocations
in reverse order. A single Arm64 path now runs through two tail calls,
including the conditional memory access, reply write and return to the
original caller. The procedure bodies moved when the outer caller
joined the image. The proof reused the reader, byte interpretation
and retained publication rules. The second convention took 171
lines of Lean including the general transfer lemmas, refusal proofs
and a concrete retained example. This is one author's follow-up.

[observed] The December 20 O and P synthesis in LLP 0057.000 had
working blob `e1911b9c4fa118f45709babcd2209a05ac5d47bf`. Its “What connects a lease
to its bytes?” reports 98,952 serialized two-reader histories in P.
The host still supplies owner freshness and prevents entry during
destruction. LLP 0062's “Rechecking source edits” remains at the
revision above. Its source path test suggests how to propose a
register observation. No such derivation ran in this trial.

[observed] P's linked transfer trial at `7e8188a2`, `p/blocks/README.md`
and LLP 0062.003.005, explains why the observation belongs at the
consumer. A store changed a price from three to eight. With two
credits both paths refused, all inspected final bytes and integer
registers agreed, yet the wrong price reached the decision. The same
input check caught it before and after inlining. In our linked K
trial, weakening one pointer to 32 bits likewise passed on low
addresses and selected the other slice when the first started above 4 GiB.

[inferred] **P could be the foundation if it can describe observations
at those intermediate points.** The K check suggests one concrete
division of work. Start from the reader's contract. Project the required
registers at the call, close over the addresses they designate and
record which lease permits each access. A search may propose a cheaper
way to establish these facts. A decision to ignore high bits must
follow from the consumer and survive a move to new addresses. This is
feasible for a known reader. General inference from arbitrary client
code remains untested. If it forces clients to describe the private
schedule, prefer a separate procedure contract with O2 checking the
execution and P checking only the service policy.

[observed] Three O results bear on that decision. Read the
reports in the respective repositories by revision. The replay uses
the older pins, so these results are independent of its proof.

* Ultra `1a66f798c`, `ultra/ibex/wire/observe/reuse/owned/linked/README.md`,
  checks 625 words across the optimized producer, sweep, call sites
  and settlement. Its compiled Lean replay accepted both real modules.
  Its reusable static proof leaves `Native.Builder` open. The host
  still transfers the allocation and pass count to a ticket and
  supplies the predicates for commitment. The model uses whole cells
  and omits faults.
* O2 `1d52fef66`, LLP 0058.003, checks two mixed scalar and SIMD
  providers over 2,306 graphs each. Individual column effects matter
  even though one vector returns both answers. Building the column
  events and matching them to scalar results still depends on the
  compiler. In `53257aa79` O2 then proved a general rule for
  substituting components of a product, and separately derived
  equal counts and final stores across complete solver sweeps
  starting from arbitrary boundary rows. This source result leaves
  event generation, instruction semantics and physical binding open.
* O5 `702426429`, LLP 0061.001, gives P two implementations with
  matching reset tests and different live state. A conversion may
  need a relation between internal representations. The draft
  reports no live migration.

[observed] **Ultra closed the builder obligation during landing.**
At `8b24fe5db` the same linked directory contains `NativeBuilder.lean`,
`Guaranteed.lean` and `mac/static.txt`. Under the source admission
check, `Trial.guaranteed` establishes a return with the count and both
arrays without assuming that replay succeeded. `Trial.agrees` proves
that an accepted replay under those premises gives the same count
and modeled memory. The recorded audit names both theorems and reports
that the source check accepted all 66 Mini and 47 Dashboard functions.
I checked the statements and audit. I did not rerun that new producer
or use its theorem for the executable in `e4ceaa173`.

[observed] This proof requires a nonempty, well-formed program,
descriptor conditions and storage bounds. Its model still omits
faults and pointer provenance. Rust carries the output to the ticket
and constructs the settlement inputs. Rebinding the producer to our
image and connecting its output allocation to the reader remain open.

[inferred] **Keep 35/40/25 for now.** We removed an instruction by
observing only the bits a consumer reads. We rejected an answer that
lost a saved register. Both outcomes depend on choosing the observation.
P remains a plausible place to express it. The hard part is connecting
the physical grant and live continuation to that observation. The
successful replay has no automatic way to find that connection.

[inferred] Reuse Ultra's optimized producer proof. At its return,
relate the count and both output ranges to bytes in the independent
Arm64 model. Require a live grant for those exact ranges and their
owner. Exercise two names, release one, replace the root and read
through the other. Reject a retired name and a same-content substitution
of the allocation unless the host establishes a valid transfer. Let O2's per-component events and P's path search
propose which bits and effects to preserve. Check the proposals in a
small library against decoded instructions. Drop K-specific integration
work if an O or P client reuses the same grants and procedures more
cheaply at equal coverage. Avoid a second producer proof or a new
instruction pattern just to improve a single timing.

## Does a first owner survive the real producer's return?

[observed] [The next build](handoff/README.md) rechecked Ultra
`8b24fe5db` at the actual locations in the executable with K readers.
Adding a dropped acknowledgement and an identical retry moved both
caller sites and all three producer regions. We regenerated the
proofs at each layout. The worker supplies a pass count and both
byte ranges for one function in an accepted module. Under the host
conditions a surviving reader can read, refuse a released name and
read again. Both producers passed the full native reread after
replacement and close on all 113 functions.

[observed] This closes the rebinding question above. The instruction
proof reaches a Rust move and a settlement branch. The K proof
follows two tail transfers. What connects those regions is a
conditional preservation proof and an executable test. We do not
derive the pointer grant, predicates and continuation from the
intervening machine instructions. The source checks and the byte
view still assume different machine models. We did not run P's
discovery on these obligations.

[observed] I rechecked the working reports for LLP 0057.000
(`e1911b9c`) and LLP 0062 (`ab448f3d`). These are Git blob IDs.
P's “What survives a moved helper?” reports that moving a classifier
required new target checks. The local machine proofs survived.
Using `x9` or 16 bytes of stack invalidated both caller checks while
preserving all three source definitions. All 45 triples agreed with
fresh files and first answers. The local checks trust instruction
templates. A leaf check alone missed bad caller arithmetic. In
“Blind authoring repeat” P and Rust had similar completion times in
two groups of three pairs. Optimized P took 1.44–1.45 times Rust's
median native time on three long inputs. That small trial gives
no reason to prefer P for productivity or speed today.

[observed] The revised LLP 0057.000 (`8b99ee1c`, “Provisional
architecture for Laser” and “What connects a lease to its bytes?”)
asks for a caller contract that distinguishes permission, observed
results, future rights and cost. P's bank restriction caught one
wrong reader. A constant bank still passed checking and returned
the wrong result. Our proof constrains a host-supplied map. A
host choosing the wrong bank can still violate its premise. A
successful retry in this test also says nothing about recovery
after a process restart.

[observed] Two new O results are useful alternatives. O2
`4e554be5a`, LLP 0058.001 “More than one impossible exit”, reports
checks for 13 linked routines across three images. It rechecks
one 19-word routine under a second symbol with the same evidence.
The O2 step model there lacks an independent ISA theorem. O Astra
`75b67e48a`, `examples/o-astra/rattle/WORDS.md`, checks an entire
static Linux image and modeled process through exit. The path
requires a pure one-to-four-slot entry and excludes loops, buffers
and spills. These are reports from the other experiments. I did
not rerun them or use unpublished implementations.

[observed] P's published reader interface gives a concrete obstacle.
`laser-p/p/retain/retain.h` (`70324a0a`) and its README (`ceae50af`)
require a store incarnation and acquisition ID. A failed copy leaves
the destination untouched. Empty publications and a zero-byte copy
at the end are valid. [K's relay](inplace/InPlaceRelay.lean) takes
the already selected regions and a live name. Its stale path stores
a distinguished 64-bit value. The [linked exit](inplace/SplitTail.lean)
sets the procedure status to zero even in that case.

[inferred] A direct substitution would change an observable write.
Start with a four-byte request at an aligned offset and pass K a
private reply cell. Require a valid store incarnation and acquisition
under the same borrow as bank selection. On refusal leave the
caller's destination unchanged. On success copy only the low four
bytes. Seed the destination with a different value, release a copied
lease and repeat the request against a fresh owner reusing the numeric
ID. Test explicit zero-length and unaligned handling separately.
Keep the borrowing code inside the store. P's public wrapper currently
exports no pointer to a bank. A system that proves this projection
without a special case in the compiler would have an advantage here.

[inferred] Prefer O2's reusable binding evidence over extending
K's location script. Try Astra's complete-image check on a small
caller where the model fits. For the stateful case, first prove
selection from a live P acquisition to the address passed to K.
Replace a bank with equal bytes under another owner. Test reading
the old allocation, recovering an old answer and repeating an
effect independently. A refcount is useful for release. Only a
live acquisition authorizes this reader. A durable receipt is a
separate promise.

[inferred] **Keep P as a candidate for specifying the client.
Keep the machine proof portable.** Splitting source proof, procedure
contract and current branch binding looks useful across all three
systems. Try P's discovery on preserved ranges and live register
demands. Give it a moved helper, a changed scratch register and a
new storage owner with equal bytes. Require the checker to reject a
scratch write to a live register and a new allocation presented
under the old acquisition. Compare hand-written obligations and an
O implementation on the same edits. Keep the simpler host if P adds more proof and
rebuild work without removing an assumption. A real limitation would
be an inability to express temporal ownership and failure effects
without putting each algorithm in the checker. This trial has shown
an integration cost. It has yet to establish that limitation.

[inferred] Continue **35% machine control, 40% executable
verification and 25% transfer** for this phase. The next useful
control feature is a programmable calling boundary whose memory,
scratch registers and continuation are visible to an independent
checker. Spend the extra verification time on the actual construction
of the gate arguments and the grant. Retire the bespoke location
rewrite once a common checker accepts symbolic sites. Keep K frozen
for the reference comparisons and Rust in production.

## What if the customer gives K a lease instead of a region?

[observed] The [bank replay](banks/README.md) tested the four-byte
case proposed above. We rebuilt the published P store in isolation,
kept its lock and installed two K procedures in the reader. P found
four of its 70 source obligations by search. Those checks did not
establish which bank the linked procedures would return. Using P's
acquisition law, K's register choices and O2's induction over the
independent Arm64 semantics, we proved that the linked scan and read return the physical pin.
The relation from each occupied row to the abstract lease is an
assumption. P's history law then identifies the original bytes. This is
conditional on the physical table, call interface and host protocol.
The proof reaches the pin. Native comparisons continue through the
customer's destination and refusal effects on all 113 functions.

[observed] Ordinary K could read the IDs. A frozen K machine query
could not describe an immutable 64-bit view. We fixed this general
restriction. A machine author still wrote 625 lines of Lean across
three files, including tests and comments. The discovery mechanism
did not supply the representation invariant or the calling convention.
This is a development run.

[observed] The follow-up to LLP 0062 (working blob `418be0fa`)
gives a stronger reason to try transferring P's handling of private
storage. In “Optimizing a working subsystem”, the three original P
authors had to split validation and private writes. P took 58.56
seconds median through a hidden change versus 35.89 for Rust and
about twice Rust's runtime on the two large successes. Tracking
allocation origins later admitted all three original drafts and
refused five caller-write variants. That follow-up needs fresh
authors. In “Resident helper edits” the paired recheck had a
1.495 ms median to first answers under reuse but a 27.751 ms p95
through release. “Deriving store implementations” reports that
a private cache costs 311,300 bytes per thread and that the tuned
retry still costs 1.174 times tuned Rust. “Compact value pages”
reports open timing comparisons and retains host obligations for
I/O and cancellation. These are P's reports. We independently
rebuilt the retained reader with the changed checker. The executable
was byte-identical and all checks repeated. This does not test
the new private-origin algorithm on an unfamiliar program.

[inferred] **Stay at 35% machine control, 40% executable
verification, 25% transfer for now.** I proposed moving five points
back toward control after the failure to express a 64-bit view.
[Astra](../../../../llp/reviews/0049-host278.astra.md),
[Fable](../../../../llp/reviews/0049-host278.fable.md) and
[Neon](../../../../llp/reviews/0049-host278.neon.md) independently
challenged that move. The general restriction is already fixed.
The independent author and two-convention test above is still open.
The integration used P's acquisition model and a private host
including P's store implementation. We have no evidence that P's
checker can derive the writer relation or certify these calls.

[inferred] **Try one procedure with three hosts.** Freeze a client
observation covering the requested bytes, all permitted reads and
writes, retained rights and refusal without publication. Freeze a
fused procedure including length, offset and payload. Offer that
same procedure to P, O2 with Lean and Rust with an independent
checker where supported. Vary only the host first. Require a
derivation of the writer invariant through acquire, publish, release
and reuse. Bind the actual incarnation at the call. Include the
lock, return to the caller and final write. Refuse a plausible
constant bank, a post-read substitution, a duplicated stale row, a
reply touching caller storage and early unlock. The native test
caught all 113 post-read substitutions by byte comparison. Each
substitution returned success. Byte comparison cannot detect an
unauthorized read that happens to return the expected bytes.

[inferred] Then interleave IDs and pins and replace first match
with any match under the live-name invariant. Count proof edits,
trusted additions, source changes, latency and independent author
effort. Compare the cost of a register return and one scoped
lookup per lease with equivalently inlined Rust using a guarded
slice and with shipping Rust where available. Measure misses,
sparse tables, contention, memory and paired uncertainty. Keep
the host that needs the least special machinery to preserve those
observations. Transfer K's instruction and register controls to
that host if it wins. Keep Rust in production.

## What changes when K owns the call through the last store?

[observed] The [new reader](fused/README.md) removes the intermediate
host choice of bank. The checker follows the caller, the K loop and
the final store or refusal in the linked image. The frozen compiler
could express neither this register convention nor the widening
multiply-add. Both gaps required changes. A later alteration of the
**input table** still fooled the reader in all 113 native trials.
The proof requires that this table represent the grant accurately.
We derived the register assumptions from the physical fields and
checked a concrete successful call to rule out a vacuous interface.
We have no derivation that P’s running writer establishes the fields.

[observed] The coordinating LLP 0057.000 advanced from `8b99ee1c` to
`65d463d6` during this run. LLP 0062 remained at `418be0fa`. The
coordinator reports 98,952 serialized histories and a controlled
thread schedule over P’s staged API. The new P handoff model
(`43d1eced`) keeps the first array private when the second could
fail. Those results reinforce the need to prove caller-visible
publication and preserve a distinct name per lease. Four newer
published O results change the comparison. These are
reports from the respective repositories.

| Experiment | Relevant result | My reading [inferred] |
| --- | --- | --- |
| O Ultra `879b480cb`, `ultra/ibex/wire/observe/reuse/owned/linked/README.md` | Connects sizing, ranks, scratch calls and builder arguments for the Ibex3 worker. Assumes successful allocation. Real storage, allocator bodies, cleanup and host decoding remain open. | Try Ultra’s call composition on the same reader. The writer and reclamation obligations belong in the comparison. |
| O Astra `52f2ef298`, `examples/o-astra/rattle/QUERY.md` | The process owns a packet and exposes one selected byte. Source and observation imply one another. This allows computing the byte without copying a complete mutable packet. | Keep the distinction between a private observation and updating someone else’s storage. The latter must retain the actual write and its frame. |
| O2 `37d9a8083`, LLP 0058.002, “Closing under pure equalities” | Proved word identities rewrite compound terms in one mode. The independent Boolean checker sees the rewritten premises. Substitution and congruence are trusted. | Useful for finding word-address equalities. Require a checked derivation before using the new expression to change a permitted address. |
| O Neon `a87e7b006`, `llp/0057.000-laser-o-neon-audit-and-benchmarks.research.md` | Across 16 layouts the verified path approached matched Rust on four small kernels but took 1.16–3.94 times Rust on LZ4. A log compression comparison for the optimized path changed from 0.84 times matched Rust to 1.04 times idiomatic Rust. | Keep the independent tuned baseline and distinguish the code actually verified from the fastest build. |

[inferred] **Retain the revised 35/40/25 allocation for one more
cycle.** The register experiment justifies continued investment in
control. It took 1,074 lines of new Lean including controls and a
witness to connect 59 instructions to a conditional observation, even
with the induction and history libraries already available. The
checker still needed a human to name the writer invariant. Generalizing
that connection has higher value now than expanding instruction coverage
one operation at a time. No syntax or ecosystem expansion is implied.

[inferred] **P remains a candidate for the client-facing language.**
The caller can retain the same question about acquired bytes under
different table layouts. The compiler cannot infer the answer from a
bound on the returned index. We found no fundamental incompatibility.
We did find a requirement for a common interface between discovery,
ownership and instruction checking. Carry the identity of the store,
the operations allowed on it, the observation and the evidence for
each separately. Let P or another host propose the facts. Check them
against the implementation actually called. If Ultra or O2 can keep
this observation through a writer and layout replacement with less
author work or trusted machinery, move the register and linked-code
controls there. Preserve K as the comparison until that test.

[inferred] Freeze the reader now. First vary the supplier of the
physical table facts. Require the same receipt after a row is reused,
after a publication that leaves a reader live and after a failed copy.
Test an in-bounds wrong pin with both equal and unequal data, early
unlock, a missing release and a foreign incarnation. Then change the
layout and calling convention separately. Keep the text of the client
observation and its proof fixed. Count new physical facts, trusted
rules, author time, recheck latency and application memory and runtime.
This comparison remains open. Keep Rust in production.

## Discriminating next trial

[inferred] Freeze the interface and toolchains before assigning fresh
authors. Use an already public Ibex3 caller with a retained, relocated
partial line, late failure, retry and a client that consumes the result.
Add a storage change and a loop-to-helper edit. Reserve new hidden
inputs and edits with the coordinator. Share only the interface with
unfamiliar authors. Compare K under a P observation, an independent O
checker or implementation, matched and tuned Rust and shipping Rust.
Include Rust with the same proposal generator. Record a refusal as a
refusal, never a slow timing. Separate discovery, installation, first
request, steady state and invalidation. Report edited files, author
time, proof repairs, trusted code, peak bytes, persistent storage,
paired uncertainty and a duplicate control.

Hold publication until the real linked return, preserved state, legal
accesses and failure effects have been checked. Reject old facts across
a changed prefix or loan. Keep P in front if both suppliers and the
layout edit leave the client proof alone and the total integration cost
is competitive. Favor the O or Rust host if it does this more simply.
If a new algorithm still needs compiler edits, revisit the interface
before another comparison. This trial remains open.
