import SDscan.Split.Line.Prior.Block

/-! [inferred] Carry the actual first preceding native scan through its
registered exit while preserving every canonical descriptor home. This is a
source-prefix result, not equality with the scalar scan's dead private words.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — identify the exact remaining join relation after a real native source scan.
-/
namespace SDscan.Split.Line.Prior
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem first_kind (i : Nat) (member : i ∈ [1832,3361,3669]) : ∃ kind : Fin 3, Block.inside kind.val i := by
  simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl
  · exact ⟨0,by decide +kernel⟩
  · exact ⟨1,by decide +kernel⟩
  · exact ⟨2,by decide +kernel⟩

theorem join_common (kind : Fin 3) (i : Nat) (member : i ∈ Block.joins kind.val) : Common i := by
  have cert : ∀ k : Fin 3, (Block.joins k.val).all (fun i => decide (Common i)) = true := by decide +kernel
  exact of_decide_eq_true (List.all_eq_true.mp (cert kind) i member)

def FirstScanExit (run : Run 3) (trace : SourceTrace run) : Prop :=
  ∃ old : SShape.Run, old.a = run.a ∧ old.target = Baseline.scalar run ∧
  ∃ entryInstruction entryRest source, ∃ history : History run trace (entryInstruction::entryRest) source,
    sourceIndex run source ∈ [1832,3361,3669] ∧ Path run history.headCode (Reference.state 3 run.a run.target) ∧
    ∃ kind : Fin 3, ∃ code instruction rest final,
      entryInstruction::entryRest = code++instruction::rest ∧ code ≠ [] ∧ final = Word.execute code source ∧
      sourceIndex run final ∈ Block.joins kind.val ∧ Common (sourceIndex run final) ∧
      final.machine.mem = source.machine.mem ∧ final.initialized = source.initialized ∧
      ScalarTyping.Typing.Homes (ScalarTyping.Typing.environment old) final

theorem completion_or_first_scan_exit (run : Run 3) (trace : SourceTrace run) :
    MachineCompletion (after 3) run.a run.target run.observation ∨ FirstScanExit run trace := by
  rcases completion_or_obstruction run trace with complete | obstruction
  · exact Or.inl complete
  · obtain ⟨entryInstruction,entryRest,source,history,index,path,old,input,entry,scalar,cursor,related,links⟩ := obstruction
    obtain ⟨kind,active⟩ := first_kind _ index
    obtain ⟨code,instruction,rest,final,split,nonempty,finalEq,joined,memory,ghosts⟩ :=
      Block.exit run trace kind (entryInstruction::entryRest) source history (by simp) active
    have before := source_homes run trace old input entry (entryInstruction::entryRest) source scalar history path related cursor
    exact Or.inr ⟨old,input,entry,entryInstruction,entryRest,source,history,index,path,kind,code,instruction,rest,final,
      split,nonempty,finalEq,joined,join_common kind _ joined,memory,ghosts,Block.homes old source final before memory ghosts⟩

#print axioms completion_or_first_scan_exit
end SDscan.Split.Line.Prior
