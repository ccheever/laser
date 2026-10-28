import SClean.Position

/-!
[inferred] Check the direct distinction between data operands and saved LR.
These literal facts avoid relying on implicit simplification of a symbolic
register match while dispatching the actual image's memory/ADR instructions.
-- @ref LLP 0002.003#34-producers — pin the physical data-register side conditions to the actual typed source words.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

def dataRegisterCheck (index : Nat) : Bool :=
  match Position.source index with
  | .memory _ _ register base (.offset _) => if base = 6 then true else decide (register.toNat ≠ 30)
  | .adr _ register _ => decide (register.toNat ≠ 30)
  | _ => true

set_option maxHeartbeats 0 in
theorem data_registers : (List.range 8985).all dataRegisterCheck = true := by decide +kernel

attribute [local irreducible] Position.source

theorem memory_data_register (index : Nat) (bound : index < 8985) (load : Bool) (size : Arm64.Size)
    (register base : Arm64.Reg) (offset : Addr) (nonframe : base ≠ 6)
    (source : Position.source index = .memory load size register base (.offset offset)) : register.toNat ≠ 30 := by
  have checked := List.all_eq_true.mp data_registers index (List.mem_range.mpr bound)
  unfold dataRegisterCheck at checked
  rw [source] at checked
  simp only [nonframe,↓reduceIte] at checked
  exact of_decide_eq_true checked

theorem adr_data_register (index : Nat) (bound : index < 8985) (page : Bool) (register : Arm64.Reg) (offset : Addr)
    (source : Position.source index = .adr page register offset) : register.toNat ≠ 30 := by
  have checked := List.all_eq_true.mp data_registers index (List.mem_range.mpr bound)
  unfold dataRegisterCheck at checked
  rw [source] at checked
  exact of_decide_eq_true checked

#print axioms data_registers
end SClean.Split.Control
