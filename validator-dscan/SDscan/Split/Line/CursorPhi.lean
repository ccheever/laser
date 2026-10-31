import SDscan.Split.Line.CursorFrame

/-! [inferred] A cursor-bound monitor for the root guard and scalar loop.
Its later use on a whole source path still needs actual CFG-edge provenance.
-- @ref LLP 0002.003#34-producers — derive the line-entry bound from the guard and bounded scalar backedge.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
private instance : Inhabited Instr := ⟨.branch false 0⟩

def CursorPhi (index : Nat) (state : Arm64.State) : Prop :=
  match index with
  | 69 => state.x 0 = lineBase state
  | 70 => state.flags.c = decide (state.x 9 ≤ lineBase state)
  | 71 | 72 | 73 | 74 | 75 => lineBase state < state.x 9
  | 76 | 83 => state.x 13 ≤ state.x 9
  | 77 => state.x 13 ≤ state.x 9 ∧ state.flags.c = decide (state.x 9 ≤ state.x 13)
  | 78 | 79 | 80 | 81 | 82 => state.x 13 < state.x 9
  | _ => True

def cursorNext (offset : Nat) : Nat := if offset = 15 then 76 else 69+offset

theorem cursor_next_pin : ∀ i : Fin 16,
    (successors demandData.calls (68+i.val) cursorCode[i.val]!).all
      (fun next => !cursorZone next || decide (next = cursorNext i.val)) = true := by decide +kernel

theorem cursor_load_zero (state : Arm64.State) :
    (Arm64.exec cursorCode[0]! state).x 0 = lineBase state := by
  change (state.writeX 0 ((state.mem.readLE (state.readX 6 true+19008) 8).setWidth 64)).x 0 = _
  simp +decide [Arm64.State.writeX,Arm64.State.readX,lineBase,BitVec.setWidth_eq]

theorem cursor_load_thirteen (state : Arm64.State) :
    (Arm64.exec cursorCode[7]! state).x 13 = lineBase state := by
  change (state.writeX 13 ((state.mem.readLE (state.readX 6 true+19008) 8).setWidth 64)).x 13 = _
  simp +decide [Arm64.State.writeX,Arm64.State.readX,lineBase,BitVec.setWidth_eq]

theorem cursor_increment (state : Arm64.State) :
    (Arm64.exec cursorCode[14]! state).x 13 = state.x 13+1 := by
  change (execAdd state .x64 false false 13 13 (.imm 1)).x 13 = _
  simp +decide [execAdd,Arm64.State.writeX,Arm64.State.write,Arm64.State.readX,Arm64.State.read,
    Arm64.operand,Arm64.Width.bits,Lower.add_value]

#print axioms cursor_increment
end SDscan.Split.Line
