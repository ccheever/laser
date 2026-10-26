import S4Shape.V2.RootMemory.FinalBoundary
import S4Shape.V2.RootMemory.FrozenPrefix

-- @ref LLP 0002.003#118-s4-the-route — assemble the root memory row from local literal replay, with cells and final return already discharged.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxHeartbeats 1000000

/-- Control points may stop at the final scalar subtree. Other transitions
consume a positive frozen prefix and an independently sized literal prefix,
retaining public bytes, initialization and the real variant write footprint. -/
def Advance (related : Config → Config → Prop) (af : EntryInput) : Prop :=
  ∀ c d, related c d → FinalBoundary af c d ∨
    ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites af) c d t u) ∧ related t u

theorem replay_to_boundary (related : Config → Config → Prop) (af : EntryInput)
    (advance : Advance related af) (fuel : Nat) (c d : Config) (frozen : Result)
    (paired : related c d) (executed : run lexerS3 fuel c = frozen)
    (returned : frozen.outcome = .returned values) :
    Nonempty (ByteLockstep.Replayed (Public af) (rootWrites af) frozen d) := by
  induction fuel using Nat.strongRecOn generalizing c d with
  | ind fuel ih =>
    rcases advance c d paired with final | ⟨t,u,⟨chunk⟩,paired⟩
    · exact final_boundary_replay final executed returned
    · have bound := prefix_shorter chunk.frozen executed returned
      have smaller : fuel-chunk.count < fuel := by have := chunk.positive; omega
      have remaining := returned_after_prefix chunk.frozen executed returned
      obtain ⟨tail⟩ := ih _ smaller t u paired remaining
      exact ⟨tail.prepend chunk.variant⟩

/-- No cell-effect, output-observation or whole-root execution hypothesis
remains here. The open work is selection of a concrete control relation and
its initial and local-advance proofs over the literal root. -/
structure ReplayRows (related : EntryInput → EntryInput → Config → Config → Prop) : Prop where
  initial : AtRootEntries fun af av c d _ => Prepared d → related af av c d
  advance : EmitRefines → ScanRefines → ∀ af av, Advance (related af av) af

theorem replay_of_rows (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : ReplayRows related) (emit : EmitRefines) (scan : ScanRefines) :
    AtRootEntries fun af av c d _ => Prepared d → ∀ runs : RootRuns af av c d,
      Nonempty (ByteLockstep.Replayed (Public af) (rootWrites af) runs.frozenResult d) := by
  intro af av c d pre entries same contract pools prepared runs
  exact replay_to_boundary (related af av) af (rows.advance emit scan af av)
    runs.frozenFuel c d runs.frozenResult
    (rows.initial af av c d pre entries same contract pools prepared) runs.frozenRun runs.frozenReturn

theorem root_memory_of_replay_rows
    (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : ReplayRows related) (emit : EmitRefines) (scan : ScanRefines) : RootMemoryAgrees := by
  intro af av c d pre entries same contract pools prepared runs
  obtain ⟨replayed⟩ := replay_of_rows related rows emit scan af av c d pre entries same contract pools prepared runs
  have replayComplete : replayed.result.outcome ≠ .exhausted := by
    rw [replayed.outcome,runs.frozenReturn]
    intro impossible
    cases impossible
  have actualComplete : runs.variantResult.outcome ≠ .exhausted := by
    rw [runs.variantReturn]
    intro impossible
    cases impossible
  have endpoint := completed_results_equal shapeProgram d replayed.fuel runs.variantFuel
    replayed.result runs.variantResult replayed.run runs.variantRun replayComplete actualComplete
  have bytes : PublicEqual (Public af) runs.frozenResult.config runs.variantResult.config :=
    endpoint ▸ replayed.memory
  have byteEffect : ByteEffect (rootWrites af) d.state runs.variantResult.config.state := endpoint ▸ replayed.bytes
  have basic := variant_basic_effects entries runs
  have variant := (variant_cells af av c d pre entries same contract pools prepared runs).with_bytes
    basic.1 basic.2.1 byteEffect
  have frozen := frozen_effect af c _ _ pre runs.frozenRun _ runs.frozenReturn
  have outcomes : runs.frozenResult.outcome = runs.variantResult.outcome :=
    replayed.outcome.symm.trans (congrArg Result.outcome endpoint)
  obtain ⟨_,m,valid,_⟩ := pre
  exact ⟨result_observation_equal valid same _ _ bytes outcomes _ _
    runs.frozenObserved runs.variantObserved,bytes,frozen,variant⟩

/-- The earlier trace assembly also loses its cell residual now. Exact helper
store traces are stronger than needed by ReplayRows, but remain a valid route. -/
theorem root_memory_of_return_and_traces
    (returns : EmitRefines → ScanRefines → ReturnedRow Prepared)
    (stores : EmitRefines → ScanRefines → StoreTracesMatch) :
    EmitRefines → ScanRefines → RootMemoryAgrees :=
  root_memory_of_trace_rows ⟨returns,stores,fun _ _ => variant_cells⟩

#print axioms replay_to_boundary
#print axioms root_memory_of_replay_rows
#print axioms root_memory_of_return_and_traces
end S4Shape.V2.RootMemory
