import SShape.Split.Control.Address
import SShape.Split.Control.Sequential
import SShape.Split.Control.History

/-! [inferred] Memory forms, addresses and control-live payloads are proved
locally. Actual source-prefix history supplies the read and store domains.
-- @ref LLP 0002.003#34-producers — interpret unchanged memory instructions without assuming another shape row.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem memory_form (index : Nat) (bound : index < 4419) (ordinary : ordinary index = true)
    (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source index = .memory load size rt rn mode) :
    STune.Split.Control.memoryForm (.memory load size rt rn mode) = true ∧
      STune.Split.Control.plainMode mode ∧ STune.Split.Control.addressData rn mode := by
  have form := ordinary_form index bound ordinary
  rw [instructionForm,actual] at form
  simp only [Bool.and_eq_true,decide_eq_true_eq] at form
  refine ⟨form.1.1,?_,form.2⟩
  cases mode <;> first | trivial | exact False.elim (Bool.noConfusion form.1.2)

 theorem memory_actual_effects (index : Nat) (ordinary : ordinary index = true)
    (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source index = .memory load size rt rn mode) (summary : SPromote.Static.Effects)
    (effect : SPromote.Static.effects (.memory load size rt rn mode) = some summary) :
    actualEffects index = (summary.uses.filter (· < 34),summary.definitions.filter (· < 34)) := by
  rw [ordinary_effects index ordinary,actual]
  simp [STune.Checker.effects,effect]

 theorem memory_address_equal (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run index source target) (ordinary : ordinary index = true)
    (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source index = .memory load size rt rn mode) :
    (Arm64.address source.machine rn mode).1 = (Arm64.address target.machine rn mode).1 := by
  have form := memory_form index normal.bound ordinary load size rt rn mode actual
  obtain ⟨summary,effect⟩ : ∃ summary, SPromote.Static.effects (.memory load size rt rn mode) = some summary := ⟨_,rfl⟩
  have effects := memory_actual_effects index ordinary load size rt rn mode actual summary effect
  apply address_agree (live index) source.machine target.machine normal.data heap.stack rn mode form.2.1
  intro q member
  have key := address_keys rn mode form.2.2 q member
  have used := memory_effect_address load size rt rn mode summary effect q member
  apply checked_inputs index normal.bound q ?_ (Or.inl key)
  rw [effects]
  exact List.mem_filter.mpr ⟨used,by simp only [decide_eq_true_eq]; omega⟩

 theorem memory_successor (index : Nat) (bound : index < 4419) (ordinary : ordinary index = true)
    (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source index = .memory load size rt rn mode) :
    index+1 < 4419 ∧ index+1 ∈ realNext liveData.calls index := by
  have checked := static_checked index bound
  simp only [staticCheck,Bool.and_eq_true] at checked
  have form := checked.1.1.2
  rw [ordinary] at form
  have following := (Bool.and_eq_true_iff.mp form).2
  rw [actual] at following
  have after : index+1 < 4419 := of_decide_eq_true following
  refine ⟨after,?_⟩
  rw [ordinary_next index ordinary,actual]
  simp [Checker.next,after]

 theorem memory_relocated (index : Nat) (bound : index < 4419) (ordinary : ordinary index = true)
    (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source index = .memory load size rt rn mode) :
    Certificate.target (point index) = .memory load size rt rn mode := by
  have equal := (ordinary_facts index bound ordinary).2.2.2
  simpa only [Checker.relocated,actual] using equal

 theorem memory_effect_payload (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (summary : SPromote.Static.Effects)
    (effect : SPromote.Static.effects (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) = some summary) :
    rt.val ∈ summary.uses := by
  unfold SPromote.Static.effects at effect
  dsimp only at effect
  have equal := Option.some.inj effect
  rw [←equal]
  simp [SPromote.SummarySound.mem_normalize_uses,SPromote.Static.register,Recipe.reg_toNat,rt.isLt]

 theorem memory_payload_equal (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (normal : Normal run index source target) (ordinary : ordinary index = true)
    (size : Arm64.Size) (rt rn : Fin 31) (mode : Address) (notLink : rt.val < 30)
    (actual : Certificate.source index = .memory false size (Recipe.reg rt) (Recipe.reg rn) mode) :
    source.machine.x rt = target.machine.x rt := by
  obtain ⟨summary,effect⟩ : ∃ summary,
      SPromote.Static.effects (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) = some summary := ⟨_,rfl⟩
  have effects := memory_actual_effects index ordinary false size _ _ mode actual summary effect
  apply normal.data.1 rt
  apply checked_inputs index normal.bound rt.val ?_ (Or.inl notLink)
  rw [effects]
  exact List.mem_filter.mpr ⟨memory_effect_payload size rt rn mode summary effect,by simp only [decide_eq_true_eq]; omega⟩

end SShape.Split.Control
