import SDscan.Split.Line.CursorStep

-- @ref LLP 0002.003#34-producers — lift the small cursor monitor over every checked source CFG edge.
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
private instance : Inhabited Instr := ⟨.branch false 0⟩

theorem cursor_phi_outside (index : Nat) (outside : ¬(69 ≤ index ∧ index ≤ 83)) (state : Arm64.State) :
    CursorPhi index state := by
  unfold CursorPhi
  split <;> first | trivial | omega

theorem cursor_step (index next : Nat) (bound : index < 4423) (instruction : Instr)
    (actual : codeAt index = some instruction) (edge : next ∈ successors demandData.calls index instruction)
    (base : Addr) (state : Arm64.State) (pc : state.pc = base+BitVec.ofNat 64 (4*index))
    (after : (Arm64.exec instruction state).pc = base+BitVec.ofNat 64 (4*next))
    (held : CursorPhi index state) : CursorPhi next (Arm64.exec instruction state) := by
  by_cases inside : 69 ≤ next ∧ next ≤ 83
  · have incoming := cursor_incoming index next bound instruction actual edge inside
    let offset : Fin 16 := ⟨index-68,by omega⟩
    have position : 68+offset.val = index := by dsimp only [offset]; omega
    have pinned := cursor_code_pin offset
    rw [position,actual] at pinned
    have same := Option.some.inj pinned
    subst instruction
    have outgoing := List.all_eq_true.mp (cursor_next_pin offset) next (by simpa only [position] using edge)
    have zone : cursorZone next = true := decide_eq_true inside
    rw [zone] at outgoing
    have nextSame : next = cursorNext offset.val := of_decide_eq_true (by simpa only [Bool.not_true,Bool.false_or] using outgoing)
    rw [nextSame] at after ⊢
    exact cursor_fallthrough offset base state (by simpa only [position] using pc) after
      (by simpa only [position] using held)
  · exact cursor_phi_outside next inside _

#print axioms cursor_step
end SDscan.Split.Line
