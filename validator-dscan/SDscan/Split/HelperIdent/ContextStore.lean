import SDscan.Split.HelperIdent.StoreCells
import SDscan.Split.HelperIdent.SlotFrames

/-! [inferred] Unchanged scalar stores write equal payloads at equal addresses,
retain live private cells and transfer the same actual write permissions.
-- @ref LLP 0002.003#34-producers — preserve the contextual heap through every unchanged store.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem store_step (run : Run 0) (index point : Nat) (bound : index < 4359) (reached : (row index).reachable = true)
    (source target : FragmentV1Machine.State) (pair : Pair run index source target)
    (notGate : gate index = false) (notAt : atCall index = false)
    (size : Size) (rt rn : Reg) (mode : Address) (instruction : Typing.instruction index = .memory false size rt rn mode)
    (scope : FrameScope.Primitive run.a.frames (.memory false size rt rn mode) source)
    (safe : ∀ event ∈ Lower.accesses (.memory false size rt rn mode) source.machine, AccessAllowed source event)
    (successor : point ∈ (row index).next)
    (pc : (Arm64.exec (Typing.instruction index) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*point)) :
    Pair run point (Word.exec (Typing.instruction index) source) (Word.exec (Typing.instruction index) target) ∧
    Word.Safe [Typing.instruction index] target ∧ Word.Located localImage [Typing.instruction index] target := by
  let i := Typing.instruction index
  have f := facts index bound reached
  obtain ⟨summary,shape⟩ := ordinary_effect index f notGate notAt
  have rawShape : SPromote.Static.effects (.memory false size rt rn mode) = some summary := by rw [←instruction]; exact shape
  have form := ordinary_form index f notGate notAt
  simp only [ordinaryForm,instruction,Bool.and_eq_true] at form
  have scalar := (of_decide_eq_true form.2.1).1
  have noWB := form.1.2
  have inputs := ordinary_inputs run index source target pair f notGate notAt summary shape
  have address := memory_address false size rt rn mode summary rawShape source.machine target.machine inputs pair.stack
  have payload := memory_payload size rt rn mode summary rawShape source.machine target.machine inputs
  have pcSame : (Arm64.exec i source.machine).pc = (Arm64.exec i target.machine).pc := by
    dsimp only [i]
    rw [instruction,memory_store_state source.machine size rt rn mode scalar noWB,memory_store_state target.machine size rt rn mode scalar noWB]
    change source.machine.pc+(4#64) = target.machine.pc+(4#64)
    rw [pair.sourcePC,pair.targetPC]
  refine ⟨step_pair run index point bound source target pair pc pcSame ?_ ?_ ?_,?_,ordinary_located run index bound reached source target pair⟩
  · rw [instruction]
    exact common_memory_store run.a source target size rt rn mode scalar noWB address payload pair.memory
  · intro q member
    have targetFacts := facts point (f.edges point successor).1 (f.edges point successor).2.1
    have valid := targetFacts.liveBound q member
    rw [instruction,store_view run.a.frames source.machine size rt rn mode scalar noWB q valid,
      store_view run.a.frames target.machine size rt rn mode scalar noWB q valid]
    apply pair.live q
    apply carried_live index point f successor q member
    intro written
    have large := store_definitions_large size rt rn mode summary rawShape q (definition_subset index notGate notAt summary shape q written)
    rcases valid with physical | rfl <;> omega
  · intro offset member
    rw [instruction]
    have homeMember := (facts point (f.edges point successor).1 (f.edges point successor).2.1).homesPrivate offset member
    have ignored := private_home_member offset homeMember
    have homeBounds := ignored_bounds offset ignored
    by_cases frame : rn = 6
    · subst rn
      have frameForm := form.2.2
      simp only [↓reduceIte] at frameForm
      cases mode <;> simp only at frameForm <;> try contradiction
      rename_i stored
      have info := of_decide_eq_true frameForm
      have sizeEq : size = .x := info.1
      subst size
      by_cases same : offset = stored.toNat
      · subst offset
        exact store_same_cell run.a source target rt stored pair.sourceBase pair.targetBase payload
      · have notDefined : offset ∉ homeDefinitions index := by
          simp only [homeDefinitions,notGate,notAt,Bool.false_eq_true,↓reduceIte,instruction]
          change offset ∉ (if stored.toNat ∈ privateHomes then [stored.toNat] else [])
          split
          · simpa only [List.mem_singleton] using same
          · simp
        have old := pair.homes offset (carried_home index point f successor offset member notDefined)
        have check : slotKeeps offset (.memory false .x rt 6 (.offset stored)) = true := by
          exact decide_eq_true ⟨rfl,info.2.1,info.2.2.1,Ne.symm same⟩
        exact cell_pair_frame run.a offset source target _ _ old
          (slot_one run.a.frames offset homeBounds.1 homeBounds.2 source pair.sourceBase run.entry.frameNoWrap _ check)
          (slot_one run.a.frames offset homeBounds.1 homeBounds.2 target pair.targetBase run.entry.frameNoWrap _ check)
    · have notDefined : offset ∉ homeDefinitions index := by
        simp only [homeDefinitions,notGate,notAt,Bool.false_eq_true,↓reduceIte,instruction]
        split
        · rename_i same
          exact False.elim (frame (Instr.memory.inj same).2.2.2.1)
        · simp
      have old := pair.homes offset (carried_home index point f successor offset member notDefined)
      have classified := nonframe_events run source false size rt rn mode frame scope
      have outside : ∀ j, j < size.bytes → SPromote.PrivateMemory.Outside run.a.frames ignoredSlots ((Arm64.address source.machine rn mode).1+BitVec.ofNat 64 j) :=
        fun j jb => classified_outside run.a run.entry.frameNoWrap _ classified j jb
      exact cell_pair_frame run.a offset source target _ _ old
        (outside_store_cell run.a source size rt rn mode offset ignored outside)
        (outside_store_cell run.a target size rt rn mode offset ignored (by rw [←address]; exact outside))
  · rw [instruction]
    refine ⟨?_,trivial⟩
    intro event member
    rw [memory_accesses,←address] at member
    have same := List.mem_singleton.mp member
    subst event
    exact access_transfer run index source target pair _
      (safe _ (by rw [memory_accesses]; exact List.mem_singleton_self _)) (by intro impossible; contradiction)

#print axioms store_step
end SDscan.Split.HelperIdent.Contextual
