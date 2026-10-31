import SDscan.Split.Line.BaselinePrior

/-! [inferred] Both checked predecessor address relations preserve the
stronger store footprint needed for root descriptors and saved links.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport actual byte addresses, not merely a final observation.
-/
namespace SDscan.Split.Line.Baseline
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open STune.Split.Memory
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem tuned_store_scope (run : SShape.Run) (head : List Instr) (word : Instr)
    (front : SShape.Split.Memory.SourceFront run head word) (size : Size) (rt rn : Reg) (mode : Address)
    (shape : word = .memory false size rt rn mode) (nonframe : rn ≠ 6) :
    SPromote.Scope.Outside run.a.frames protectedSlots
      (Arm64.address (SShape.Split.Memory.Trace.stateAt run head).machine rn mode).1 size.bytes := by
  have bound := front.cursor.bounds.2.2
  have selected := front.selected.trans (congrArg some shape)
  obtain ⟨oldRt,oldRn,offset,source⟩ := SShape.Split.Memory.SourceFront.memory_source _ bound false size rt rn mode selected
  obtain ⟨after,result,_one,_advanced,forms,_stable,_leftForm,_rightForms,symbolic,_afterEq⟩ := front.cursor.symbolic
  have oldNonframe := selected_nonframe _ false size oldRt oldRn offset rt rn mode source selected forms nonframe
  have oldForm := MetadataSound.source _ forms
  have raw := oldForm
  rw [source] at raw
  obtain ⟨scalar,_rtPhysical,_rnPhysical,oldBase,_direct,indirect⟩ := MetadataSound.source_memory false size oldRt oldRn offset raw
  have oldNotLink := indirect oldNonframe
  have rightForm := Targets.target _ bound (by
    intro l s r n m same
    have equal := Instr.memory.inj (source.symm.trans same)
    simpa only [←equal.2.2.1] using oldNotLink) (.memory false size rt rn mode)
    (by simp only [selected,Option.toList_some,List.mem_singleton])
  obtain ⟨_,_,_,_,baseOrdinary,_,indexOrdinary⟩ := MetadataSound.target_memory false size rt rn mode rightForm
  obtain ⟨term,leftAddress,rightAddress,_effect⟩ := SymbolicMemory.retained _ _ result false size oldRt oldRn rt rn
    offset mode source selected symbolic
  obtain ⟨env,_base,left,right⟩ := front.cursor.meaning
  have address := MemoryStep.addresses front.old.a.frames _ env _ _ left right oldRn rn offset mode term
    oldBase baseOrdinary indexOrdinary leftAddress rightAddress
  obtain ⟨code,classified⟩ := clean_store_classified front.old front.before _ front.after front.split _ bound
    front.cursor.machine.sourcePC size oldRt oldRn offset source oldForm oldNonframe
  rw [address] at classified
  rw [front.input,front.entry] at classified
  exact classified_scope run.a.frames code _ run.entry.frameNoWrap classified

theorem ordinary_store_scope (run : SShape.Run) (head : List Instr) (word : Instr) (tail : List Instr)
    (split : run.instructions = head++word::tail) (i : Nat) (bound : i < 4419)
    (outside : SShape.Split.Memory.Demand.interior i = false)
    (normal : SShape.Split.Memory.Demand.special i = false) (target : FragmentV1Machine.State)
    (pair : SShape.Split.Memory.Machine run i (SShape.Split.Memory.Trace.stateAt run head) target)
    (size : Size) (rt rn : Reg) (mode : Address)
    (actual : SShape.Checker.relocated i = .memory false size rt rn mode) (nonframe : rn ≠ 6) :
    SPromote.Scope.Outside run.a.frames protectedSlots (Arm64.address target.machine rn mode).1 size.bytes := by
  have shape := relocated_memory i false size rt rn mode actual
  have sourceShape := (SShape.Split.Memory.Trace.instruction run head word tail split i bound pair.sourcePC).trans shape
  obtain ⟨front⟩ := SShape.Split.Memory.source_front run head word tail split
  have scope := tuned_store_scope run head word front size rt rn mode sourceShape nonframe
  have form := (SShape.Split.Memory.Demand.ordinary i bound outside normal).1
  rw [shape] at form
  have ordinary : rt.toNat ≠ 30 := by
    intro equal
    obtain ⟨_width,base,_address,_more⟩ := SShape.Split.Memory.memory_link_form false size rt rn mode form equal
    exact nonframe base
  have address := (SShape.Split.Memory.memory_address i bound outside normal _ target.machine pair.shared
    false size rt rn mode shape ordinary).1
  rw [address] at scope
  exact scope

#print axioms tuned_store_scope
#print axioms ordinary_store_scope
end SDscan.Split.Line.Baseline
