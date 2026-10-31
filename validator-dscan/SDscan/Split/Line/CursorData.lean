import SDscan.Split.Line.DemandFacts

/-! [inferred] A local cursor monitor needs only the root guard at 68–75
and the scalar loop at 76–83, once actual edges follow the checked CFG.
-- @ref LLP 0002.003#34-producers — check all incoming edges instead of assuming a source loop-entry bound.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def cursorCode : Array Instr := #[
  .memory true .x 0 6 (.offset 19008),
  .addSub .x64 true true 31 0 (.shifted 9 .lsl 0),
  .branchCond 2 3392,
  .memory true .x 0 6 (.offset 19000),
  .addSub .x64 false false 0 0 (.imm 1),
  .bitfield .x64 false 0 0 0 31,
  .memory false .x 0 6 (.offset 19000),
  .memory true .x 13 6 (.offset 19008),
  .addSub .x64 true true 31 13 (.shifted 9 .lsl 0),
  .branchCond 2 28,
  .memory true .x 1 6 (.offset 19616),
  .memory true .b 0 1 (.reg 13 .uxtx 0),
  .addSub .x64 true true 31 0 (.imm 10),
  .branchCond 0 12,
  .addSub .x64 false false 13 13 (.imm 1),
  .branch false (-28)]

def cursorZone (index : Nat) : Bool := decide (69 ≤ index ∧ index ≤ 83)

def cursorIncoming (index : Nat) : Bool := match codeAt index with
  | none => true
  | some instruction => (successors demandData.calls index instruction).all fun next =>
    !cursorZone next || decide (68 ≤ index ∧ index ≤ 83)

def cursorIncomingChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4423-64*chunk))).all fun offset => cursorIncoming (64*chunk+offset)

private instance : Inhabited Instr := ⟨.branch false 0⟩
theorem cursor_code_pin : ∀ i : Fin 16, codeAt (68+i.val) = some cursorCode[i.val]! := by decide +kernel

end SDscan.Split.Line
