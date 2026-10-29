import STune.Split.Safety.MemoryCheck
import STune.Split.Safety.Invariant
import STune.Split.Safety.OriginComplete

/-! [inferred] Saved-link copies retain the exact source slot while their
contents follow the composed code-origin interpretation. Ordinary loads and
stores preserve the separate protected pointer domain.
-- @ref LLP 0002.003#34-producers — keep saved links separate from equal data payloads.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks SClean.Links.proposal
  SClean.Position.source SClean.Position.target SClean.Position.kept SClean.Position.point

theorem saved_target (cursor : Cursor) (load : Bool) (size : Size) (base : Reg) (offset : Addr)
    (actual : Local.sourceOption cursor.index = some (.memory load size 30 base (.offset offset))) :
    Local.targetOption cursor.index = some (.memory load size 30 base (.offset offset)) := by
  have checked := Forms.checked cursor.index cursor.bounds.2.2
  unfold Forms.site at checked
  rw [actual] at checked
  simp only [↓reduceIte,Bool.and_eq_true] at checked
  have same := of_decide_eq_true checked.2.2.1
  simpa only [actual] using same

theorem saved_source (cursor : Cursor) (load : Bool) (offset : Addr)
    (selected : Local.sourceOption cursor.index = some (.memory load .x 30 6 (.offset offset))) :
    SClean.Position.source cursor.index = .memory load .x 30 6 (.offset offset) := by
  exact OriginKinds.original_saved cursor.index cursor.bounds.2.2 load offset selected

theorem memory_after (cursor : Cursor) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory load size rt rn mode)) (ordinary : rt.toNat ≠ 30) :
    ∀ q, SClean.Links.after (SClean.Links.atRow cursor.block.context cursor.index) cursor.row
      (SClean.Position.source cursor.index) q = SPromote.Abstract.lookup q (SClean.Links.atRow cursor.block.context cursor.index).known := by
  apply after_ordinary cursor
  · intro offset equal
    rw [actual] at equal
    cases Option.some.inj equal
  · intro otherLoad offset equal
    rw [actual] at equal
    have same := Option.some.inj equal
    have reg := congrArg (fun instruction => match instruction with | .memory _ _ input _ _ => input | _ => 31) same
    exact ordinary (congrArg BitVec.toNat reg)

theorem memory_destination (cursor : Cursor) (load : Bool) (size : Size) (rt rn : Reg) (offset : Addr)
    (otherLoad : Bool) (otherSize : Size) (otherRt otherRn : Reg) (otherMode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory load size rt rn (.offset offset)))
    (selected : Local.targetOption cursor.index = some (.memory otherLoad otherSize otherRt otherRn otherMode))
    (ordinary : rt.toNat ≠ 30) : otherRt.toNat ≠ 30 := by
  have raw : rt ≠ 30 := by intro equal; exact ordinary (congrArg BitVec.toNat equal)
  have checked := Forms.checked cursor.index cursor.bounds.2.2
  unfold Forms.site at checked
  rw [actual,selected] at checked
  simp only [if_neg raw,Bool.and_eq_true] at checked
  have all := checked.2.2
  exact of_decide_eq_true (List.all_eq_true.mp all (.memory otherLoad otherSize otherRt otherRn otherMode) (by simp))

theorem saved_origins (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (heap : Heap run cursor.demand.memoryLive source target) (origins : Origins run cursor target)
    (load : Bool) (offset : Addr)
    (actual : Local.sourceOption cursor.index = some (.memory load .x 30 6 (.offset offset))) :
    AfterOrigins run cursor (targetStep cursor target) := by
  have selected := saved_target cursor load .x 6 offset actual
  have sourceEq := saved_source cursor load offset actual
  obtain ⟨_word,aligned,within⟩ := source_frame cursor load .x 30 offset actual
  let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
  have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; omega
  have offsetEq : BitVec.ofNat 64 (8*slot.val) = offset := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  rw [targetStep,selected]
  intro q tag known
  rw [sourceEq] at known
  rw [←offsetEq] at known ⊢
  cases load with
  | true => exact SClean.LinksSound.load _ _ _ cursor.row target.machine slot origins heap.targetBase q tag known
  | false => exact SClean.LinksSound.store _ _ _ cursor.row target.machine slot origins heap.targetBase run.entry.frameNoWrap q tag known

theorem saved_form (cursor : Cursor) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory load size rt rn mode))
    (saved : rt.toNat = 30) : size = .x ∧ rn = 6 ∧ ∃ offset, mode = .offset offset := by
  have checked := Operands.source cursor.index cursor.bounds.2.2 _ actual
  have links := (Bool.and_eq_true_iff.mp checked).2
  simp only [Operands.linkCheck,saved,↓reduceIte,Bool.and_eq_true,decide_eq_true_eq] at links
  refine ⟨links.1.1,links.1.2,?_⟩
  cases mode with
  | offset offset => exact ⟨offset,rfl⟩
  | reg _ _ _ | pre _ | post _ => simp at links

end STune.Split.Safety
