import SDscan.Split.HelperIdent.ContextControl

/-! [inferred] Unchanged ADR/ADRP words compute equal values from equal
physical PCs. Arbitrary image bytes are never treated as shared data.
-- @ref LLP 0002.003#34-producers — retain actual pool-address construction in caller context.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem adr_writes (page : Bool) (rd : Reg) (off : Addr) (summary : SPromote.Static.Effects)
    (shape : SPromote.Static.effects (.adr page rd off) = some summary) (q : Nat) (written : q ∈ summary.definitions) : q < 31 ∧ q = rd.toNat := by
  rw [←Option.some.inj shape,SPromote.SummarySound.mem_normalize_definitions] at written
  change q ∈ SPromote.Static.register rd ++ [] at written
  rw [List.append_nil] at written
  unfold SPromote.Static.register at written
  split at written
  · rename_i bound
    have same := List.mem_singleton.mp written
    exact ⟨same ▸ bound,same⟩
  · contradiction

theorem exec_adr (s : Arm64.State) (page : Bool) (rd : Reg) (off : Addr) :
    Arm64.exec (.adr page rd off) s =
      {s.writeX rd ((if page then s.pc &&& ~~~(4095#64) else s.pc)+off) with pc := s.pc+(4#64)} := rfl

theorem adr_flags (s : Arm64.State) (page : Bool) (rd : Reg) (off : Addr) :
    (Arm64.exec (.adr page rd off) s).flags = s.flags := by
  simp [exec_adr,State.writeX]
  split <;> rfl

theorem adr_step (run : Run 0) (index point : Nat) (bound : index < 4359) (reached : (row index).reachable = true)
    (source target : FragmentV1Machine.State) (pair : Pair run index source target)
    (notGate : gate index = false) (notAt : atCall index = false)
    (page : Bool) (rd : Reg) (off : Addr) (instruction : Typing.instruction index = .adr page rd off)
    (successor : point ∈ (row index).next)
    (pc : (Arm64.exec (Typing.instruction index) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*point)) :
    Pair run point (Word.exec (Typing.instruction index) source) (Word.exec (Typing.instruction index) target) ∧
    Word.Safe [Typing.instruction index] target ∧ Word.Located localImage [Typing.instruction index] target := by
  let i := Typing.instruction index
  have f := facts index bound reached
  obtain ⟨summary,shape⟩ := ordinary_effect index f notGate notAt
  have rawShape : SPromote.Static.effects (.adr page rd off) = some summary := by rw [←instruction]; exact shape
  have sourceFrame := SPromote.MemoryFrame.no_stores (fun _ => True) i source (by dsimp only [i]; rw [instruction]; rfl)
  have targetFrame := SPromote.MemoryFrame.no_stores (fun _ => True) i target (by dsimp only [i]; rw [instruction]; rfl)
  have samePC : source.machine.pc = target.machine.pc := pair.sourcePC.trans pair.targetPC.symm
  have pcSame : (Arm64.exec i source.machine).pc = (Arm64.exec i target.machine).pc := by
    dsimp only [i]
    rw [instruction,exec_adr,exec_adr]
    change source.machine.pc+(4#64) = target.machine.pc+(4#64)
    rw [samePC]
  refine ⟨step_pair run index point bound source target pair pc pcSame ?_ ?_ ?_,?_,ordinary_located run index bound reached source target pair⟩
  · exact SPromote.MemoryFrame.pair_frame _ source target _ _ pair.memory
      (fun address _ => sourceFrame address trivial) (fun address _ => targetFrame address trivial)
  · intro q member
    have valid := (facts point (f.edges point successor).1 (f.edges point successor).2.1).liveBound q member
    by_cases written : q ∈ summary.definitions
    · have info := adr_writes page rd off summary rawShape q written
      let reg : Fin 31 := ⟨q,info.1⟩
      have rdEq : rd = Recipe.reg reg := by
        apply BitVec.eq_of_toNat_eq
        rw [Recipe.reg_toNat,←info.2]
      rw [instruction,exec_adr,exec_adr]
      simp [SPromote.WordView.view,info.1,rdEq,State.writeX,Recipe.reg_toNat,reg,samePC]
    · have old := carried_live index point f successor q member (fun defined => written (definition_subset index notGate notAt summary shape q defined))
      rcases valid with physical | rfl
      · have left := SPromote.SummarySound.register_frame i summary shape (by dsimp only [i]; rw [instruction]; trivial) source.machine ⟨q,physical⟩ written
        have right := SPromote.SummarySound.register_frame i summary shape (by dsimp only [i]; rw [instruction]; trivial) target.machine ⟨q,physical⟩ written
        simp only [SPromote.WordView.view,physical,↓reduceDIte]
        rw [left,right]
        exact register run index source target pair ⟨q,physical⟩ old
      · rw [SPromote.WordView.flags,SPromote.WordView.flags,instruction,adr_flags,adr_flags]
        exact congrArg SPromote.WordView.flagsWord (flags run index source target pair old)
  · intro offset member
    have empty : homeDefinitions index = [] := by simp only [homeDefinitions,notGate,notAt,Bool.false_eq_true,↓reduceIte,instruction]
    have old := carried_home index point f successor offset member (by rw [empty]; simp)
    exact cell_pair_frame run.a offset source target _ _ (pair.homes offset old)
      (fun byte _ => sourceFrame _ trivial) (fun byte _ => targetFrame _ trivial)
  · rw [instruction]
    exact ⟨by intro event member; contradiction,trivial⟩

#print axioms adr_step
end SDscan.Split.HelperIdent.Contextual
