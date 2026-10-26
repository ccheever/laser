import S4Shape.V2.RootMemory.Stages

-- @ref LLP 0002.003#118-s4-the-route — assemble root memory over seven precise concrete stage subrows, with the final stage closed.
namespace S4Shape.V2.RootMemory.Stages
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 2000000

theorem output_read_names : "s@5117.ntok" ∈ readNames .returned ∧ "s@5117.nref" ∈ readNames .returned ∧
    "consumed@5293" ∈ readNames .returned := by decide +kernel

theorem final_pair (aligned : Aligned af .returned c d) : FinalBoundary af c d := by
  obtain ⟨source,pair,todoV⟩ := aligned
  obtain ⟨s,consumed,live,callers,inputs,todoF,nref⟩ := source
  have support : ∀ nv ∈ RootSplit.Observation.env s consumed, nv.1 ∈ readNames .returned := by
    intro nv member
    simp only [RootSplit.Observation.env,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact output_read_names.1
    · exact output_read_names.2.1
    · exact output_read_names.2.2
  have inputsV : Lexer.Inputs d (RootSplit.Observation.env s consumed) := by
    intro nv member
    rw [← pair.reads nv.1 (support nv member)]
    exact inputs nv member
  exact ⟨pair.memory,s,consumed,live,pair.live,agrees_of_inputs inputs,agrees_of_inputs inputsV,
    todoF,todoV,callers,pair.callers,nref⟩

private theorem advance_of_transition (av : EntryInput)
    (transition : StageTransition af stage allowed branch) (aligned : Aligned af stage c d)
    (selected : branch c) : FinalBoundary af c d ∨
    ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites af) c d t u) ∧ Related af av t u := by
  obtain ⟨t,u,chunk,next,_,aligned⟩ := transition c d aligned selected
  exact Or.inr ⟨t,u,chunk,Or.inr ⟨next,aligned⟩⟩

theorem advance_of_rows (rows : Rows) (emit : EmitRefines) (scan : ScanRefines) (af av : EntryInput) :
    Advance (Related af av) af := by
  intro c d related
  rcases related with entry | ⟨stage,aligned⟩
  · obtain ⟨t,u,chunk,aligned⟩ := rows.initialization emit scan af av c d entry
    exact Or.inr ⟨t,u,chunk,Or.inr ⟨.header none,aligned⟩⟩
  · cases stage with
    | header previous => exact advance_of_transition av (rows.physical emit scan af previous) aligned trivial
    | lineTail base => exact advance_of_transition av (rows.snapshot emit scan af base) aligned trivial
    | afterSnapshot base => exact advance_of_transition av (rows.indentationScan emit scan af base) aligned trivial
    | recovery base =>
      by_cases zero : c.frame.read c.state "refusal@6753" = .ok (u32 0)
      · exact advance_of_transition av (rows.success emit scan af base) aligned zero
      · exact advance_of_transition av (rows.refusal emit scan af base) aligned zero
    | eof => exact advance_of_transition av (rows.eof emit scan af) aligned trivial
    | returned => exact Or.inl (final_pair aligned)

theorem replay_rows (rows : Rows) : RootMemory.ReplayRows Related where
  initial := by
    intro af av c d pre entries same contract pools prepared
    exact Or.inl ⟨pre,⟨entries⟩,same,contract,pools,prepared⟩
  advance := advance_of_rows rows

/-- Exact SemanticRows.rootMemory handoff once the seven stage rows are
proved. All hypotheses are explicit; this theorem does not inhabit Rows. -/
theorem root_memory_of_stage_rows (rows : Rows) : EmitRefines → ScanRefines → RootMemoryAgrees :=
  root_memory_of_replay_rows Related (replay_rows rows)

#print axioms final_pair
#print axioms advance_of_rows
#print axioms root_memory_of_stage_rows
end S4Shape.V2.RootMemory.Stages
