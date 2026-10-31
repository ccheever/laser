import SDscan.Split.HelperIdent.ControlFields
import SDscan.Split.HelperIdent.MemoryViews

/-! [inferred] Every unchanged physical branch preserves the contextual
relation and selects the same next instruction on both actual machines.
-- @ref LLP 0002.003#34-producers — retain complete caller control around the substituted helper.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem control_no_stores (i : Instr) (eligible : SPromote.ControlFrame.supported i = true) (s : Arm64.State) : Arm64.Conformance.stores i s = [] := by
  cases i <;> simp_all [SPromote.ControlFrame.supported,Arm64.Conformance.stores]

theorem control_no_accesses (i : Instr) (eligible : SPromote.ControlFrame.supported i = true) (s : Arm64.State) : Lower.accesses i s = [] := by
  cases i <;> simp_all [SPromote.ControlFrame.supported,Lower.accesses]

theorem control_step (run : Run 0) (index point : Nat) (bound : index < 4359) (reached : (row index).reachable = true)
    (source target : FragmentV1Machine.State) (pair : Pair run index source target)
    (notGate : gate index = false) (notAt : atCall index = false)
    (eligible : SPromote.ControlFrame.supported (Typing.instruction index) = true)
    (successor : point ∈ (row index).next)
    (pc : (Arm64.exec (Typing.instruction index) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*point)) :
    Pair run point (Word.exec (Typing.instruction index) source) (Word.exec (Typing.instruction index) target) ∧
    Word.Safe [Typing.instruction index] target ∧ Word.Located localImage [Typing.instruction index] target := by
  let i := Typing.instruction index
  have f := facts index bound reached
  obtain ⟨summary,shape⟩ := ordinary_effect index f notGate notAt
  have inputs := ordinary_inputs run index source target pair f notGate notAt summary shape
  have sourceFrame := SPromote.MemoryFrame.no_stores (fun _ => True) i source (control_no_stores i eligible source.machine)
  have targetFrame := SPromote.MemoryFrame.no_stores (fun _ => True) i target (control_no_stores i eligible target.machine)
  have pcSame := control_pc i eligible summary shape source.machine target.machine inputs pair.stack (pair.sourcePC.trans pair.targetPC.symm)
  refine ⟨step_pair run index point bound source target pair pc pcSame ?_ ?_ ?_,?_,ordinary_located run index bound reached source target pair⟩
  · exact SPromote.MemoryFrame.pair_frame _ source target _ _ pair.memory
      (fun address _ => sourceFrame address trivial) (fun address _ => targetFrame address trivial)
  · intro q member
    rw [control_view i eligible run.a.frames source.machine q,control_view i eligible run.a.frames target.machine q]
    by_cases selected : (isLink i && decide (q = 30)) = true
    · rw [if_pos selected,if_pos selected,pair.sourcePC,pair.targetPC]
    · rw [if_neg selected,if_neg selected]
      apply pair.live q
      apply carried_live index point f successor q member
      intro defined
      rw [control_definitions index notGate notAt eligible] at defined
      change q ∈ (if isLink i then [30] else []) at defined
      cases link : isLink i with
      | false => simp only [link,Bool.false_eq_true,↓reduceIte,List.not_mem_nil] at defined
      | true =>
        simp only [link,↓reduceIte,List.mem_singleton] at defined
        subst q
        simp only [link,decide_true,Bool.and_self] at selected
        exact selected trivial
  · intro offset member
    have old : offset ∈ (row index).homes := carried_home index point f successor offset member (by rw [control_home_definitions index notGate notAt eligible]; simp)
    exact cell_pair_frame run.a offset source target _ _ (pair.homes offset old)
      (fun byte _ => sourceFrame _ trivial) (fun byte _ => targetFrame _ trivial)
  · refine ⟨?_,trivial⟩
    intro event member
    rw [control_no_accesses i eligible target.machine] at member
    contradiction

#print axioms control_step
end SDscan.Split.HelperIdent.Contextual
