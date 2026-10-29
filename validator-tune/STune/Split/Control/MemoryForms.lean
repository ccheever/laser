import STune.Split.Control.ControlPC
import STune.Split.Control.FlowChecks
import STune.Split.Control.MemoryOps

/-!
[inferred] Literal access shapes prevent invented stores and isolate the
unchanged saved-LR operations from routed ordinary loads and stores.
-- @ref LLP 0002.003#34-producers — expose the actual instruction families used by memory replay.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle SPromote.Context.proposal

theorem checked_access (index : Nat) (bound : index < 6027) : Checker.accessShape index = true := by
  have checked := Sound.checked index bound
  simp only [Checker.check,Bool.and_eq_true] at checked
  exact checked.1.1.1.1.1.1.2

theorem source_memory_form (index : Nat) (bound : index < 6027) : memoryForm (source index) = true := by
  have checked := row_shape index bound
  simp only [rowShape,Bool.and_eq_true] at checked
  exact checked.1.1.1

theorem target_memory_form (index : Nat) (bound : index < 6027) (instruction : Instr)
    (chosen : selected index = some instruction) : memoryForm instruction = true := by
  have checked := row_shape index bound
  simp only [rowShape,Bool.and_eq_true] at checked
  exact List.all_eq_true.mp checked.1.1.2 instruction (by rw [chosen]; exact List.mem_singleton_self _)

theorem memory_registers (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (checked : memoryForm (.memory load size rt rn mode) = true) :
    size ≠ .q ∧ rt.toNat < 31 ∧ rn.toNat < 31 := by
  simp only [memoryForm,Bool.and_eq_true] at checked
  exact of_decide_eq_true checked.1

theorem source_offset (index : Nat) (bound : index < 6027) (load : Bool) (size : Arm64.Size)
    (rt rn : Reg) (mode : Address) (actual : source index = .memory load size rt rn mode) :
    ∃ off, mode = .offset off := by
  have checked := checked_access index bound
  unfold Checker.accessShape at checked
  rw [actual] at checked
  cases mode with
  | offset off => exact ⟨off,rfl⟩
  | reg register extend amount | pre off | post off =>
    cases selected index <;> contradiction

theorem selected_memory (index : Nat) (bound : index < 6027) (load : Bool) (size : Arm64.Size)
    (rt rn : Reg) (off : Addr) (actual : source index = .memory load size rt rn (.offset off))
    (instruction : Instr) (chosen : selected index = some instruction) :
    ∃ dst base addr, instruction = .memory load size dst base addr ∧ plainMode addr := by
  have checked := checked_access index bound
  unfold Checker.accessShape at checked
  rw [actual,chosen] at checked
  cases instruction <;> first | contradiction | skip
  rename_i other width dst base addr
  simp only [Bool.and_eq_true] at checked
  have equal : load = other ∧ size = width := of_decide_eq_true checked.1
  rcases equal with ⟨rfl,rfl⟩
  refine ⟨dst,base,addr,rfl,?_⟩
  cases addr <;> simp_all only [plainMode,Bool.false_eq_true]

theorem removed_load (index : Nat) (bound : index < 6027) (load : Bool) (size : Arm64.Size)
    (rt rn : Reg) (off : Addr) (actual : source index = .memory load size rt rn (.offset off))
    (removed : selected index = none) : load = true := by
  have checked := checked_access index bound
  unfold Checker.accessShape at checked
  rw [actual,removed] at checked
  cases load <;> first | contradiction | rfl

theorem memory_data_forms (instruction : Instr) (load : Bool) (size : Arm64.Size) (rt rn dst base : Reg)
    (mode addr : Address) (same : instruction = .memory load size dst base addr)
    (checked : semanticForm (.memory load size rt rn mode) (some instruction) = true) :
    addressData rn mode ∧ addressData base addr ∧ (rt = 30 ↔ dst = 30) := by
  rw [same] at checked
  simp only [semanticForm,Option.toList_some,List.all_cons,List.all_nil,Bool.and_true,Bool.and_eq_true,decide_eq_true_eq] at checked
  exact ⟨checked.1,checked.2.1,checked.2.2⟩

theorem address_plain (rn : Reg) (mode : Address) (values : Nat → Term) (address : Term)
    (checked : Symbolic.address rn mode values = some address) : plainMode mode := by
  cases mode <;> first | trivial | contradiction

theorem saved_shape (index : Nat) (bound : index < 6027) (load : Bool) (size : Arm64.Size)
    (rn : Reg) (off : Addr) (actual : source index = .memory load size 30 rn (.offset off)) :
    size = .x ∧ rn = 6 ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∈ SPromote.Context.links := by
  have checked := source_memory_form index bound
  rw [actual] at checked
  change (decide (size ≠ .q ∧ (30 : Reg).toNat < 31 ∧ rn.toNat < 31) &&
    (decide (size = .x ∧ rn = 6) && (decide (off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904) && SPromote.Context.links.contains off.toNat))) = true at checked
  simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
  exact ⟨checked.2.1.1,checked.2.1.2,checked.2.2.1.1,checked.2.2.1.2,List.contains_iff_mem.mp checked.2.2.2⟩

theorem selected_saved (index : Nat) (bound : index < 6027) (load : Bool) (off : Addr)
    (actual : source index = .memory load .x 30 6 (.offset off)) :
    selected index = some (.memory load .x 30 6 (.offset off)) := by
  have checked := row_shape index bound
  simp only [rowShape,actual,Bool.and_eq_true] at checked
  exact of_decide_eq_true checked.1.2

end STune.Split.Control
