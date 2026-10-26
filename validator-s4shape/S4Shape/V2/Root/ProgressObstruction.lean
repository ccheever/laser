import S4Shape.V2.RootSplit
import S4Shape.V2.Composition
import S4Shape.V2.Compatibility

/-!
[observed] The pre-repair RootCompletes placed no restriction on the variant task
list. Frame/cell/memory entry facts survive replacing it with a failing guard.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — check the exact proposed row before attempting its proof.
-/
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

namespace RootProgress

/-- The pre-repair root progress row, kept to record why `RootCompletes`
now requires the variant to start at the root body. -/
def LegacyRootCompletes : Prop := AtRootEntries fun af av c d _ => Nonempty (RootRuns af av c d)

/-- Changing pending tasks changes none of the local entry relation's facts. -/
def entryPair_todo (entries : EntryPair fn vn visible c d) (todo : List Task) :
    EntryPair fn vn visible c { d with todo } where
  frozenReady := entries.frozenReady
  variantReady := entries.variantReady
  parameterModes := entries.parameterModes
  frozenBindings := entries.frozenBindings
  variantBindings := entries.variantBindings
  variantBufferDistinct := entries.variantBufferDistinct
  variantPrivateFresh := entries.variantPrivateFresh
  variantCallerBounds := entries.variantCallerBounds
  formals := entries.formals
  buffers := entries.buffers
  constants := entries.constants
  cells := {
    owns := entries.cells.owns
    rename := entries.cells.rename
    injective := entries.cells.injective
    callers := entries.cells.callers
    inouts := entries.cells.inouts
    bounds := entries.cells.bounds
    values := entries.cells.values
    publicOnly := entries.cells.publicOnly
    frozenSeparation := entries.cells.frozenSeparation
    variantSeparation := entries.cells.variantSeparation }
  aliases := entries.aliases
  memory := entries.memory

def failingTasks : List Task :=
  [.stmt (.guard (.lit (.bool false)) {} "root_progress_counterexample")]

theorem failing_run_not_returned (p : Program) (d : Config) (fuel : Nat)
    (values : List Value) :
    (run p fuel { d with todo := failingTasks }).outcome ≠ .returned values := by
  cases fuel with
  | zero => simp [run]
  | succ fuel =>
    simp [run,step,perform,performStmt,failingTasks,evalBool,eval,Value.asBool,
      Bind.bind,Except.bind,Pure.pure,Except.pure]

/-- Every admissible pair contradicts the current root progress interface.
The frozen function, actual V2 body and callee refinements are immaterial:
the quantified variant config can run a different task. -/
theorem legacy_root_completes_excludes_entry (complete : LegacyRootCompletes)
    (af av : EntryInput) (c d : Config) (pre : RootPre af c)
    (entries : EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract shapeProgram av d.state.mem) (pools : PoolsReady av d) :
    False := by
  obtain ⟨runs⟩ := complete af av c { d with todo := failingTasks } pre
    (entryPair_todo entries failingTasks) same contract pools
  have returned := runs.variantRun.symm ▸ runs.variantReturn
  exact failing_run_not_returned shapeProgram d runs.variantFuel runs.variantValues returned

/-- The planned entry row and root progress cannot both be discharged. Existing
canonical coverage supplies a contractual empty-input entry, without execution
premises or a new nonvacuity hypothesis. -/
theorem entry_transport_not_legacy_root_completes (entries : EntryTransport) :
    ¬ LegacyRootCompletes := by
  intro complete
  obtain ⟨a,m,_initial,_length,_source,contract,_machine,_artifact⟩ :=
    variant_coverage.2 0 (Nat.zero_le _) [] rfl (by decide)
  obtain ⟨c,d,pre,_startF,_startV,memF,memV,⟨pair⟩,pools⟩ := entries a m contract
  apply legacy_root_completes_excludes_entry complete a a c d pre pair
  · exact ⟨rfl,rfl,rfl,rfl,rfl,rfl,by intros; rw [memF,memV]⟩
  · rw [memV]
    exact contract
  · exact pools

#print axioms entryPair_todo
#print axioms failing_run_not_returned
#print axioms legacy_root_completes_excludes_entry
#print axioms entry_transport_not_legacy_root_completes

end RootProgress
end S4Shape.V2
