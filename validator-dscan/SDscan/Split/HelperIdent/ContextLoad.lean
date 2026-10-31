import SDscan.Split.HelperIdent.MemoryViews

/-! [inferred] Unchanged scalar loads use explicit value and initialization
agreement on their actual accessed bytes, and transfer the same permissions.
-- @ref LLP 0002.003#34-producers — preserve safe actual loads through private-frame divergence.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem load_step (run : Run 0) (index point : Nat) (bound : index < 4359) (reached : (row index).reachable = true)
    (source target : FragmentV1Machine.State) (pair : Pair run index source target)
    (notGate : gate index = false) (notAt : atCall index = false)
    (size : Size) (rt rn : Reg) (mode : Address) (instruction : Typing.instruction index = .memory true size rt rn mode)
    (scope : FrameScope.Primitive run.a.frames (.memory true size rt rn mode) source)
    (reads : ReadScope.Primitive run.a (.memory true size rt rn mode) source)
    (safe : ∀ event ∈ Lower.accesses (.memory true size rt rn mode) source.machine, AccessAllowed source event)
    (successor : point ∈ (row index).next)
    (pc : (Arm64.exec (Typing.instruction index) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*point)) :
    Pair run point (Word.exec (Typing.instruction index) source) (Word.exec (Typing.instruction index) target) ∧
    Word.Safe [Typing.instruction index] target ∧ Word.Located localImage [Typing.instruction index] target := by
  let i := Typing.instruction index
  have f := facts index bound reached
  obtain ⟨summary,shape⟩ := ordinary_effect index f notGate notAt
  have rawShape : SPromote.Static.effects (.memory true size rt rn mode) = some summary := by rw [←instruction]; exact shape
  have form := ordinary_form index f notGate notAt
  simp only [ordinaryForm,instruction,Bool.and_eq_true] at form
  have scalar := (of_decide_eq_true form.2.1).1
  have rtBound := (of_decide_eq_true form.2.1).2.1
  have noWB := form.1.2
  have inputs := ordinary_inputs run index source target pair f notGate notAt summary shape
  have address := memory_address true size rt rn mode summary rawShape source.machine target.machine inputs pair.stack
  have read := memory_read_pair run index source target pair f notGate notAt size rt rn mode instruction scope reads
  have sourceFrame := SPromote.MemoryFrame.no_stores (fun _ => True) i source (by dsimp only [i]; rw [instruction]; rfl)
  have targetFrame := SPromote.MemoryFrame.no_stores (fun _ => True) i target (by dsimp only [i]; rw [instruction]; rfl)
  have pcSame : (Arm64.exec i source.machine).pc = (Arm64.exec i target.machine).pc := by
    dsimp only [i]
    rw [instruction,memory_load_state source.machine size rt rn mode scalar noWB,memory_load_state target.machine size rt rn mode scalar noWB]
    change source.machine.pc+(4#64) = target.machine.pc+(4#64)
    rw [pair.sourcePC,pair.targetPC]
  refine ⟨step_pair run index point bound source target pair pc pcSame ?_ ?_ ?_,?_,ordinary_located run index bound reached source target pair⟩
  · exact SPromote.MemoryFrame.pair_frame _ source target _ _ pair.memory
      (fun address _ => sourceFrame address trivial) (fun address _ => targetFrame address trivial)
  · intro q member
    rw [instruction,memory_load_view run.a.frames source.machine size rt rn mode scalar rtBound noWB q,
      memory_load_view run.a.frames target.machine size rt rn mode scalar rtBound noWB q]
    by_cases same : q = rt.toNat
    · rw [if_pos same,if_pos same,←address,read.value]
    · rw [if_neg same,if_neg same]
      exact pair.live q (carried_live index point f successor q member (by
        rw [memory_load_definitions index notGate notAt size rt rn mode rtBound instruction]
        simpa only [List.mem_singleton] using same))
  · intro offset member
    have old := carried_home index point f successor offset member (by rw [load_home_definitions index notGate notAt size rt rn mode instruction]; simp)
    exact cell_pair_frame run.a offset source target _ _ (pair.homes offset old)
      (fun byte _ => sourceFrame _ trivial) (fun byte _ => targetFrame _ trivial)
  · rw [instruction]
    refine ⟨?_,trivial⟩
    intro event member
    rw [memory_accesses,←address] at member
    have same := List.mem_singleton.mp member
    subst event
    exact access_transfer run index source target pair _
      (safe _ (by rw [memory_accesses]; exact List.mem_singleton_self _)) (fun _ => read.ghosts)

#print axioms load_step
end SDscan.Split.HelperIdent.Contextual
