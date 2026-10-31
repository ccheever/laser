import SDscan.Split.HelperIdent.AtCallExecution

/-! [inferred] The actual byte-at callee rejoins the checked caller state
at its next physical word, with only its live result home retained.
-- @ref LLP 0002.003#34-producers — discharge unchanged byte-at contextual macro transfers.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem word_singleton (i : Instr) (s : FragmentV1Machine.State) : Word.execute [i] s = Word.exec i s := rfl

theorem at_call_transfer (run : Run 0) (index : Nat) (bound : index < 4359) (reached : (row index).reachable = true)
    (code : List Instr) (source target : FragmentV1Machine.State) (pair : Pair run index source target)
    (tail : Tail run code source) (notGate : gate index = false) (called : atCall index = true) :
    ∃ rest, AtCallExecution run index code source target rest ∧
      Pair run (index+1) (Word.execute (atCallCode index source) source) (Word.execute (atCallCode index target) target) ∧ rest.length < code.length := by
  obtain ⟨rest,execution⟩ := at_call_execution run index bound reached code source target pair tail notGate called
  obtain ⟨off,literal,_point⟩ := at_shape index called
  have f := facts index bound reached
  have successor := at_next index f notGate called
  have afterFacts := facts (index+1) (f.edges (index+1) successor).1 (f.edges (index+1) successor).2.1
  have leftFrame := SClean.ReservedPath.execute (atCallCode index source) source (source_reserved _ source execution.sourceLocated)
  have rightFrame := SClean.ReservedPath.execute (atCallCode index target) target (target_reserved_path _ target execution.targetLocated)
  have sourcePC : (Word.execute (atCallCode index source) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*(index+1)) := by
    rw [atCallCode,Word.execute_append]
    change (atFinal (atCalled index source)).machine.pc = _
    rw [execution.pair.sourcePC]
    change (Arm64.exec (Typing.instruction index) source.machine).x 30 = _
    rw [literal,call_lr,pair.sourcePC]
    simp only [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  have targetPC : (Word.execute (atCallCode index target) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*(index+1)) := by
    rw [atCallCode,Word.execute_append]
    change (atFinal (atCalled index target)).machine.pc = _
    rw [execution.pair.targetPC]
    change (Arm64.exec (Typing.instruction index) target.machine).x 30 = _
    rw [literal,call_lr,pair.targetPC]
    simp only [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  refine ⟨rest,execution,⟨?_,?_,sourcePC,targetPC,leftFrame.2.1.trans pair.sourceBase,rightFrame.2.1.trans pair.targetBase,
    leftFrame.1.trans (pair.stack.trans rightFrame.1.symm),?_,?_,?_⟩,?_⟩
  · rw [Word.execute_entry]; exact pair.sourceEntry
  · rw [Word.execute_entry]; exact pair.targetEntry
  · simpa only [atCallCode,Word.execute_append,word_singleton,atCalled,atFinal] using execution.pair.memory
  · intro q member
    have absent := at_live_clean index f called q member
    have old : q ∈ (row index).live := carried_live index (index+1) f successor q member (by
      simpa only [definitions,notGate,called,Bool.false_eq_true,↓reduceIte] using absent)
    rcases afterFacts.liveBound q member with physical | rfl
    · let reg : Fin 31 := ⟨q,physical⟩
      have neq : q ≠ 30 := by intro equal; subst q; exact absent (by decide)
      have lc : (atCalled index source).machine.x reg = source.machine.x reg := by
        change (Arm64.exec (Typing.instruction index) source.machine).x reg = _
        rw [literal]
        exact call_register source.machine off reg neq
      have rc : (atCalled index target).machine.x reg = target.machine.x reg := by
        change (Arm64.exec (Typing.instruction index) target.machine).x reg = _
        rw [literal]
        exact call_register target.machine off reg neq
      have same := (execution.pair.sourceRegisters reg absent).trans
        (lc.trans ((register run index source target pair reg old).trans (rc.symm.trans (execution.pair.targetRegisters reg absent).symm)))
      simpa only [atCallCode,Word.execute_append,word_singleton,atCalled,atFinal,SPromote.WordView.view,physical,↓reduceDIte] using same
    · exact False.elim (absent (by decide))
  · intro offset member
    have equal := at_home_output index f called offset member
    subst offset
    simpa only [atCallCode,Word.execute_append,word_singleton,atCalled,atFinal] using execution.pair.cell
  · rw [execution.split,List.length_append]
    have positive : 0 < (atCallCode index source).length := by simp [atCallCode]
    omega

#print axioms at_call_transfer
end SDscan.Split.HelperIdent.Contextual
