import SClean.Split.Safety.TwinOrdinaryMemory
import SClean.Split.Safety.TwinMemoryForm

/-!
[inferred] Checked raw memory operands choose the common-byte or saved-link
rule. This is an exhaustive source/source rule, with no target safety premise.
-- @ref LLP 0002.003#34-producers — normalize the frozen source memory instructions locally.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source

theorem twin_offset_step (run : Run) (index next : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (bound : index < 8985)
    (load : Bool) (size : Arm64.Size) (rt rn : Arm64.Reg) (offset : Addr)
    (actual : Position.source index = .memory load size rt rn (.offset offset))
    (ordinary : ¬(index = 4994 ∨ index = 4995 ∨ index = 4996))
    (sourceSafe : ∀ event ∈ Lower.accesses (.memory load size rt rn (.offset offset)) source.machine, AccessAllowed source event)
    (otherSafe : ∀ event ∈ Lower.accesses (.memory load size rt rn (.offset offset)) other.machine, AccessAllowed other event)
    (sourceScope : SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken
      (.memory load size rt rn (.offset offset)) source)
    (otherScope : SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 (shadowBase run)) SPromote.Context.proposal.taken
      (.memory load size rt rn (.offset offset)) other)
    (notPool : next ≠ 4995 ∧ next ≠ 4996) :
    TwinRelated run next (Word.exec (.memory load size rt rn (.offset offset)) source)
      (Word.exec (.memory load size rt rn (.offset offset)) other) := by
  have rawForm := source_origin_form index bound
  rw [actual] at rawForm
  have form := rawForm
  simp only [sourceOriginForm,Bool.and_eq_true,decide_eq_true_eq] at form
  obtain ⟨_,⟨rtBound,rnBound,scalar⟩,addressForm⟩ := form
  let input : Fin 31 := ⟨rt.toNat,rtBound⟩
  let base : Fin 31 := ⟨rn.toNat,rnBound⟩
  have inputEq : rt = Recipe.reg input := SPromote.PrivateForm.register rt rtBound
  have baseEq : rn = Recipe.reg base := SPromote.PrivateForm.register rn rnBound
  have addressFormChecked := twin_address_form index bound
  rw [actual] at addressFormChecked
  have baseNotLink : base.val ≠ 30 := of_decide_eq_true addressFormChecked
  have checked := twin_instruction_form index bound _ actual ordinary
  have notTemporary : poolTemporary index = false := by simpa only [twinInstructionForm,Bool.not_eq_true'] using checked
  have notLoad : index ≠ 4996 := by omega
  by_cases direct : rn = 6
  · rw [if_pos direct] at addressForm
    simp only [Bool.and_eq_true,decide_eq_true_eq] at addressForm
    obtain ⟨⟨rfl,aligned,bounded⟩,linkForm⟩ := addressForm
    let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
    have slotEq : 8*slot.val = offset.toNat := by dsimp [slot]; omega
    have offsetEq : offset = BitVec.ofNat 64 (8*slot.val) := by
      rw [slotEq,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    by_cases linkSlot : offset.toNat ∈ SPromote.Context.links
    · rw [if_pos linkSlot] at linkForm
      have inputLink : rt = 30 := of_decide_eq_true linkForm
      rw [direct,inputLink,offsetEq] at actual sourceSafe otherSafe ⊢
      exact twin_link_memory run index next source other related bound load slot (slotEq ▸ linkSlot)
        actual notTemporary notLoad sourceSafe otherSafe notPool
    · rw [if_neg linkSlot] at linkForm
      have notLink : rt ≠ 30 := of_decide_eq_true linkForm
      have inputNotLink : input.val ≠ 30 := by
        intro equal
        exact notLink (BitVec.eq_of_toNat_eq equal)
      rw [inputEq,baseEq] at actual sourceSafe otherSafe sourceScope otherScope ⊢
      exact twin_ordinary_memory run index next source other related bound load .x input base offset (by decide)
        actual notTemporary notLoad inputNotLink baseNotLink sourceSafe otherSafe sourceScope otherScope notPool
  · rw [if_neg direct] at addressForm
    have notLink : rt ≠ 30 := of_decide_eq_true addressForm
    have inputNotLink : input.val ≠ 30 := by
      intro equal
      exact notLink (BitVec.eq_of_toNat_eq equal)
    rw [inputEq,baseEq] at actual sourceSafe otherSafe sourceScope otherScope ⊢
    exact twin_ordinary_memory run index next source other related bound load size input base offset scalar
      actual notTemporary notLoad inputNotLink baseNotLink sourceSafe otherSafe sourceScope otherScope notPool

end SClean.Split.Safety
