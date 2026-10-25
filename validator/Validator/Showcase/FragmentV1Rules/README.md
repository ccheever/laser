# FragmentV1 checked execution rules

[inferred] This library proves finite, scope-local executions over the frozen
`FragmentV1Hoare` interface. It does not modify that interface. All modules use
namespace `Validator.Showcase.FragmentV1.Hoare`; symbolic evaluators and their
stepping tactics live in its `Symbolic` namespace.

- `Paths`: `Checked`, sequencing, conditionals, atomic steps, pending returns,
  consequence, and conversion to `Triple`. A normal segment preserves its
  continuation; early returns and loop transfers remain pending as required by
  `Segment`. Continuations are real task stacks, not erased proof artifacts.
- `Locals`: injective frame cells, declared-local lookup, local assignment,
  protected reads, and the compositional `LocalEffect` footprint.
- `Atomic`: guards, facts, invariants, loads, and stores. Memory instructions
  retain both the actual address-check equation and `AccessAllowed`.
- `Symbolic`, `Pure`, `Structured`: a partial scalar evaluator, successful
  evaluation transport, and execution with a verified atomic callback.
  `EffectSystem` supplies the local-update and composition proofs.
- `ReadOnly`, `ReadExec`, `ByteRead`: read logs, initialized byte fetching,
  descriptor/address proofs, and read-only execution. `FetchSound` fixes the
  memory snapshot while actual accesses are still checked and recorded.
- `Control`, `ControlRead`: explicit normal/return/break/continue results.
  `ExitStack` proves that loop transfers select the nearest real marker.
- `Loops`, `LoopSteps`: checked administrative steps and rank induction over
  finite safe paths. Loop annotations and strict descent remain obligations.
- `Arithmetic`, `Conversions`, `Clauses`, `ByteList`: targeted unsigned
  arithmetic, checked conversions and packing, annotation evaluation, and a
  byte-array/list conversion theorem.
- `ControlEval`, `ControlLoopEval`, `TrackedEval`: equation certificates and
  `control_step`, `control_loop_step`, `tracked_step`. These tactics only apply
  a rule to a visible matching statement constructor. They avoid unconstrained
  recursive unification and large whole-body simplifier terms.
- `Tracked`, `Stores`, `StoreMemory`: arbitrary proof-side state, a tracked
  store model, checked singleton access propositions, immutable-region
  preservation, and compositional byte/init/access footprints. Model state
  never masquerades as a program local. `StoreLookupSound` must justify every
  successful modeled address, permission, and immutable-memory effect.

[inferred] For C2's read-only loops, start with `ControlRead`, `Loops`,
`LoopSteps`, `Arithmetic`, and `Clauses`; add the equation certificates for
larger frozen bodies. Lexer-specific region instantiations live in
`LexerLeaf/Simple/MemoryCommon.lean` and `TokenStores.lean`.

[observed] Successful evaluator equations are converted to actual checked
segments by `execWith_sound`, `execControl_sound`, `execTracked_sound`, and
`execStores_sound` in the corresponding source modules. An evaluator failure
makes no assertion about the real program. No rule relies on the deferred
transport lemmas in `FragmentV1Hoare.lean`.
