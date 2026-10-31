import SDscan.Split.Line.CursorChecks
import SDscan.Split.Line.GPFrame
import SDscan.Split.Line.MemoryState
import SShape.Split.Control.HeapSteps

/-! [inferred] Small frame facts for the actual root guard and scalar
backedge. The neighboring counter store cannot alter the saved line base.
-- @ref LLP 0002.003#34-producers — use precise root slots and the pinned instruction semantics.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
private instance : Inhabited Instr := ⟨.branch false 0⟩

def lineBase (state : Arm64.State) : Addr := state.mem.readLE (state.x 6+19008) 8

theorem cursor_frame_pin : ∀ i : Fin 16,
    gpFrameEligible cursorCode[i.val]! = true ∧
    6 ∉ (effects cursorCode[i.val]!).2 ∧ 9 ∉ (effects cursorCode[i.val]!).2 ∧
    (i.val ≠ 7 → i.val ≠ 14 → 13 ∉ (effects cursorCode[i.val]!).2) ∧
    (i.val ≠ 6 → SShape.Split.Control.nonStoring cursorCode[i.val]! = true) := by decide +kernel

theorem cursor_gp_frame (i : Fin 16) (state : Arm64.State) :
    (Arm64.exec cursorCode[i.val]! state).x 6 = state.x 6 ∧
    (Arm64.exec cursorCode[i.val]! state).x 9 = state.x 9 ∧
    (i.val ≠ 7 → i.val ≠ 14 → (Arm64.exec cursorCode[i.val]! state).x 13 = state.x 13) := by
  have pin := cursor_frame_pin i
  have frame := effects_frame cursorCode[i.val]! pin.1 state
  exact ⟨frame 6 pin.2.1,frame 9 pin.2.2.1,fun a b => frame 13 (pin.2.2.2.1 a b)⟩

theorem cursor_no_store (i : Fin 16) (other : i.val ≠ 6) (state : Arm64.State) :
    (Arm64.exec cursorCode[i.val]! state).mem = state.mem := by
  have stores := SShape.Split.Control.nonStoring_stores _ ((cursor_frame_pin i).2.2.2.2 other) state
  funext address
  apply Arm64.Conformance.exec_frame
  intro base bytes member
  rw [stores] at member
  contradiction

theorem neighbor_store (state : Arm64.State) :
    (Arm64.exec (.memory false .x 0 6 (.offset 19000)) state).mem.readLE (state.x 6+19008) 8 =
      state.mem.readLE (state.x 6+19008) 8 := by
  apply read_equal
  intro i bound
  apply Arm64.Conformance.exec_frame
  intro base bytes member j small
  change (base,bytes) ∈ [(state.x 6+19000,8)] at member
  have equal := List.mem_singleton.mp member
  have baseEq : base = state.x 6+19000 := congrArg Prod.fst equal
  have bytesEq : bytes = 8 := congrArg Prod.snd equal
  subst base bytes
  bv_omega

theorem cursor_line_base (i : Fin 16) (state : Arm64.State) :
    lineBase (Arm64.exec cursorCode[i.val]! state) = lineBase state := by
  unfold lineBase
  rw [(cursor_gp_frame i state).1]
  by_cases store : i.val = 6
  · have code : cursorCode[i.val]! = .memory false .x 0 6 (.offset 19000) := by rw [store]; rfl
    rw [code]
    exact neighbor_store state
  · rw [cursor_no_store i store state]

theorem cursor_compare_carry (state : Arm64.State) (r : Reg) :
    (Arm64.exec (.addSub .x64 true true 31 r (.shifted 9 .lsl 0)) state).flags.c =
      decide (state.x 9 ≤ state.readX r) := by
  change (execAdd state .x64 true true 31 r (.shifted 9 .lsl 0)).flags.c = _
  simp +decide [execAdd,Arm64.operand,Arm64.shift,Arm64.State.read,Arm64.State.readX,
    Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Lower.sub_carry]

#print axioms cursor_line_base
#print axioms cursor_compare_carry
end SDscan.Split.Line
