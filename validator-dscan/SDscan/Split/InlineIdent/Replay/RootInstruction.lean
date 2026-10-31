import SDscan.Split.InlineIdent.Replay.RootByte

/-! [observed] The specially shaped indexed root-byte instruction has one original physical site.
-- @ref LLP 0002.003#34-producers — identify the special access from frozen words rather than assume a PC.
-/
namespace SDscan.Split.InlineIdent
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def rootInstructionRows : List Nat := (List.range 4359).filter fun index =>
  decide (sourceInstruction index = .memory true .b 0 1 (.reg 13 .uxtx 0))

theorem root_instruction_rows : rootInstructionRows = [79] := by decide +kernel

theorem root_instruction_unique (index : Nat) (bound : index < 4359)
    (actual : sourceInstruction index = .memory true .b 0 1 (.reg 13 .uxtx 0)) : index = 79 := by
  have member : index ∈ rootInstructionRows := List.mem_filter.mpr ⟨List.mem_range.mpr bound,decide_eq_true actual⟩
  rw [root_instruction_rows] at member
  exact List.mem_singleton.mp member

#print axioms root_instruction_unique
end SDscan.Split.InlineIdent
