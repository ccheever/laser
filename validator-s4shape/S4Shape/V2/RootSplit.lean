import S4Shape.V2.Local

-- @ref LLP 0002.003#118-s4-the-route — root rows share actual run/return/observation witnesses.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

structure RootRuns (af av : EntryInput) (c d : Config) where
  frozenFuel : Nat
  variantFuel : Nat
  frozenResult : Result
  variantResult : Result
  frozenValues : List Value
  variantValues : List Value
  frozenObservation : Observation
  variantObservation : Observation
  frozenRun : run lexerS3 frozenFuel c = frozenResult
  variantRun : run shapeProgram variantFuel d = variantResult
  frozenReturn : frozenResult.outcome = .returned frozenValues
  variantReturn : variantResult.outcome = .returned variantValues
  frozenObserved : observeResult af frozenResult = some frozenObservation
  variantObserved : observeResult av variantResult = some variantObservation
  frozenSafe : AccessSafe lexerS3 af frozenFuel c
  variantSafe : AccessSafe shapeProgram av variantFuel d
  frozenImmutable : ImmutablePreserved lexerS3 af c.state.mem frozenResult.config.state.mem
  variantImmutable : ImmutablePreserved shapeProgram av d.state.mem variantResult.config.state.mem

def AtRootEntries (Q : ∀ (af av : EntryInput) (c d : Config),
    EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d → Prop) : Prop :=
  ∀ af av c d, RootPre af c →
    ∀ entries : EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d,
    FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem →
    InputContract shapeProgram av d.state.mem → PoolsReady av d → Q af av c d entries

/-- Progress is owed only from the actual root body: `EntryPair` and
`PoolsReady` do not constrain the pending task list (see
`RootProgress.entry_transport_not_legacy_root_completes` and
`RootMemory.entry_memory_inconsistent`). The value and memory rows carry the
same premise. -/
def RootCompletes : Prop := AtRootEntries fun af av c d _ =>
  d.todo = [.stmt shapeRoot.body] → Nonempty (RootRuns af av c d)

def RootValuesAgree : Prop := AtRootEntries fun af av c d entries =>
  d.todo = [.stmt shapeRoot.body] → ∀ runs : RootRuns af av c d,
  runs.frozenValues = runs.variantValues ∧
  (∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames,
    runs.frozenResult.config.frame.read runs.frozenResult.config.state name =
      runs.variantResult.config.frame.read runs.variantResult.config.state name) ∧
  ∀ cell, entries.cells.owns cell → runs.frozenResult.config.state.cells cell =
    runs.variantResult.config.state.cells (entries.cells.rename cell)

def RootMemoryAgrees : Prop := AtRootEntries fun af av c d _ =>
  d.todo = [.stmt shapeRoot.body] → ∀ runs : RootRuns af av c d,
  runs.frozenObservation = runs.variantObservation ∧
  PublicEqual (Public af) runs.frozenResult.config runs.variantResult.config ∧
  Effect LaserFragment.fn_935 c runs.frozenResult.config (rootWrites af) [] ∧
  Effect shapeRoot d runs.variantResult.config (rootWrites af) []

theorem root_function_assembly (complete : RootCompletes) (values : RootValuesAgree)
    (memory : RootMemoryAgrees) : RootRefines := by
  intro af av c d pre entries same contract pools started
  obtain ⟨runs⟩ := complete af av c d pre entries same contract pools started
  obtain ⟨sameValues, formals, cells⟩ := values af av c d pre entries same contract pools started runs
  obtain ⟨sameObservation, bytes, effectF, effectV⟩ := memory af av c d pre entries same contract pools started runs
  refine ⟨runs.frozenValues,runs.frozenResult,runs.variantResult,runs.frozenFuel,runs.variantFuel,
    runs.frozenObservation,runs.frozenRun,runs.variantRun,runs.frozenReturn,?_,runs.frozenObserved,?_,
    runs.frozenSafe,runs.variantSafe,runs.frozenImmutable,runs.variantImmutable,
    bytes,formals,cells,effectF,effectV⟩
  · rw [sameValues]
    exact runs.variantReturn
  · rw [sameObservation]
    exact runs.variantObserved

#print axioms root_function_assembly
end S4Shape.V2
