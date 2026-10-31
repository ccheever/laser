import SDscan.Split.Line.CursorPhi

-- @ref LLP 0002.003#34-producers — the cursor monitor follows the real root guard and bounded scalar increment.
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
private instance : Inhabited Instr := ⟨.branch false 0⟩

theorem cursor_fallthrough (offset : Fin 16) (base : Addr) (state : Arm64.State)
    (pc : state.pc = base+BitVec.ofNat 64 (4*(68+offset.val)))
    (after : (Arm64.exec cursorCode[offset.val]! state).pc = base+BitVec.ofNat 64 (4*cursorNext offset.val))
    (held : CursorPhi (68+offset.val) state) :
    CursorPhi (cursorNext offset.val) (Arm64.exec cursorCode[offset.val]! state) := by
  have frames := fun i : Fin 16 => cursor_gp_frame i state
  have homes := fun i : Fin 16 => cursor_line_base i state
  cases offset with
  | mk offset bounded =>
    have options : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨
        offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨
        offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
    rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    ·
      change (Arm64.exec cursorCode[0]! state).x 0 = lineBase (Arm64.exec cursorCode[0]! state)
      rw [homes ⟨0,by decide⟩]
      exact cursor_load_zero state
    ·
      change state.x 0 = lineBase state at held
      change (Arm64.exec cursorCode[1]! state).flags.c = decide ((Arm64.exec cursorCode[1]! state).x 9 ≤ lineBase (Arm64.exec cursorCode[1]! state))
      rw [(frames ⟨1,by decide⟩).2.1,homes ⟨1,by decide⟩]
      simpa +decide [cursorCode,Arm64.State.readX,held] using cursor_compare_carry state 0
    ·
      change state.flags.c = decide (state.x 9 ≤ lineBase state) at held
      change lineBase (Arm64.exec cursorCode[2]! state) < (Arm64.exec cursorCode[2]! state).x 9
      rw [(frames ⟨2,by decide⟩).2.1,homes ⟨2,by decide⟩]
      change (if state.flags.c then state.pc+3392 else state.pc+4) = base+284 at after
      rw [held,pc] at after
      by_cases outside : state.x 9 ≤ lineBase state
      · have taken := decide_eq_true outside
        rw [taken] at after
        simp only [↓reduceIte] at after
        bv_omega
      · bv_omega
    ·
      change lineBase state < state.x 9 at held
      change lineBase (Arm64.exec cursorCode[3]! state) < (Arm64.exec cursorCode[3]! state).x 9
      rw [(frames ⟨3,by decide⟩).2.1,homes ⟨3,by decide⟩]
      exact held
    ·
      change lineBase state < state.x 9 at held
      change lineBase (Arm64.exec cursorCode[4]! state) < (Arm64.exec cursorCode[4]! state).x 9
      rw [(frames ⟨4,by decide⟩).2.1,homes ⟨4,by decide⟩]
      exact held
    ·
      change lineBase state < state.x 9 at held
      change lineBase (Arm64.exec cursorCode[5]! state) < (Arm64.exec cursorCode[5]! state).x 9
      rw [(frames ⟨5,by decide⟩).2.1,homes ⟨5,by decide⟩]
      exact held
    ·
      change lineBase state < state.x 9 at held
      change lineBase (Arm64.exec cursorCode[6]! state) < (Arm64.exec cursorCode[6]! state).x 9
      rw [(frames ⟨6,by decide⟩).2.1,homes ⟨6,by decide⟩]
      exact held
    ·
      change lineBase state < state.x 9 at held
      change (Arm64.exec cursorCode[7]! state).x 13 ≤ (Arm64.exec cursorCode[7]! state).x 9
      rw [(frames ⟨7,by decide⟩).2.1,cursor_load_thirteen]
      bv_omega
    ·
      change state.x 13 ≤ state.x 9 at held
      change (Arm64.exec cursorCode[8]! state).x 13 ≤ (Arm64.exec cursorCode[8]! state).x 9 ∧ (Arm64.exec cursorCode[8]! state).flags.c = decide ((Arm64.exec cursorCode[8]! state).x 9 ≤ (Arm64.exec cursorCode[8]! state).x 13)
      constructor
      · rw [(frames ⟨8,by decide⟩).2.1,(frames ⟨8,by decide⟩).2.2 (by decide) (by decide)]
        exact held
      · rw [(frames ⟨8,by decide⟩).2.1,(frames ⟨8,by decide⟩).2.2 (by decide) (by decide)]
        simpa +decide [cursorCode,Arm64.State.readX] using cursor_compare_carry state 13
    ·
      change state.x 13 ≤ state.x 9 ∧ state.flags.c = decide (state.x 9 ≤ state.x 13) at held
      change (Arm64.exec cursorCode[9]! state).x 13 < (Arm64.exec cursorCode[9]! state).x 9
      rw [(frames ⟨9,by decide⟩).2.1,(frames ⟨9,by decide⟩).2.2 (by decide) (by decide)]
      change (if state.flags.c then state.pc+28 else state.pc+4) = base+312 at after
      rw [held.2,pc] at after
      by_cases outside : state.x 9 ≤ state.x 13
      · have taken := decide_eq_true outside
        rw [taken] at after
        simp only [↓reduceIte] at after
        bv_omega
      · bv_omega
    ·
      change state.x 13 < state.x 9 at held
      change (Arm64.exec cursorCode[10]! state).x 13 < (Arm64.exec cursorCode[10]! state).x 9
      rw [(frames ⟨10,by decide⟩).2.1,(frames ⟨10,by decide⟩).2.2 (by decide) (by decide)]
      exact held
    ·
      change state.x 13 < state.x 9 at held
      change (Arm64.exec cursorCode[11]! state).x 13 < (Arm64.exec cursorCode[11]! state).x 9
      rw [(frames ⟨11,by decide⟩).2.1,(frames ⟨11,by decide⟩).2.2 (by decide) (by decide)]
      exact held
    ·
      change state.x 13 < state.x 9 at held
      change (Arm64.exec cursorCode[12]! state).x 13 < (Arm64.exec cursorCode[12]! state).x 9
      rw [(frames ⟨12,by decide⟩).2.1,(frames ⟨12,by decide⟩).2.2 (by decide) (by decide)]
      exact held
    ·
      change state.x 13 < state.x 9 at held
      change (Arm64.exec cursorCode[13]! state).x 13 < (Arm64.exec cursorCode[13]! state).x 9
      rw [(frames ⟨13,by decide⟩).2.1,(frames ⟨13,by decide⟩).2.2 (by decide) (by decide)]
      exact held
    ·
      change state.x 13 < state.x 9 at held
      change (Arm64.exec cursorCode[14]! state).x 13 ≤ (Arm64.exec cursorCode[14]! state).x 9
      rw [(frames ⟨14,by decide⟩).2.1,cursor_increment]
      bv_omega
    ·
      change state.x 13 ≤ state.x 9 at held
      change (Arm64.exec cursorCode[15]! state).x 13 ≤ (Arm64.exec cursorCode[15]! state).x 9
      rw [(frames ⟨15,by decide⟩).2.1,(frames ⟨15,by decide⟩).2.2 (by decide) (by decide)]
      exact held

#print axioms cursor_fallthrough
end SDscan.Split.Line
