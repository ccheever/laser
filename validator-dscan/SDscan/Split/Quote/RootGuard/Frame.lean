import SDscan.Split.Quote.RootGuard.Data

/-! [inferred] The LF search and argument preparation preserve the actual
root position word; their private stores target distinct aligned slots.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain the guarded position through real memory.
-/
namespace SDscan.Split.Quote.RootGuard
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem preserves13_sound (instruction : Instr) (checked : preserves13 instruction = true) (state : Arm64.State) :
    (Arm64.exec instruction state).x 13 = state.x 13 := by
  cases instruction
  all_goals first | rfl | (apply scalar_preserves_register; simpa only [preserves13] using checked) | skip
  case branch link off => cases link <;> rfl
  case vecToGP width bits rd rn index =>
    have different : rd ≠ 13 := by simpa [preserves13,beq_iff_eq] using checked
    change (state.write width rd _).x 13 = _
    apply SPromote.SummarySound.register_write_frame
    intro equal
    exact different (BitVec.eq_of_toNat_eq equal.symm)

theorem checked_form (instruction : Instr) (checked : framePosCheck instruction = true) :
    readOnly instruction = true ∨ ∃ rt off, instruction = .memory false .x rt 6 (.offset off) ∧
      off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off ≠ 0x4a40 := by
  rcases Bool.or_eq_true_iff.mp checked with pure | store
  · exact Or.inl pure
  · apply Or.inr
    cases instruction <;> try contradiction
    case memory load size rt base mode =>
      cases load <;> cases mode <;> try contradiction
      rename_i off
      obtain ⟨rfl,rfl,alignment,extent,different⟩ := of_decide_eq_true store
      exact ⟨rt,off,rfl,alignment,extent,different⟩

theorem word_frame (run : Run 2) (state : FragmentV1Machine.State) (i : Nat)
    (reached : SourceReachable run state) (lo : 68 ≤ i) (hi : i ≤ 113) :
    word run (Word.exec (Dead.code i) state) = word run state := by
  apply Lower.readLE_congr
  intro byte small
  apply (home_slot_frame run.a.frames 0x4a40 state (Dead.code i) ?_ byte small).1
  rcases checked_form (Dead.code i) (frame_pos_checked i lo hi) with pure | ⟨rt,off,actual,alignment,extent,different⟩
  · intro address bytes impossible
    rw [no_stores _ pure state.machine] at impossible
    contradiction
  · have outside := other_private_scope run 0x4a40 (by decide) (by decide) off alignment extent different
    intro address bytes stored
    rw [actual] at stored
    have pair : address = state.machine.x 6+off ∧ bytes = 8 := by
      simpa [Arm64.Conformance.stores,Arm64.address,Arm64.State.readX,Arm64.Size.bytes] using stored
    obtain ⟨rfl,rfl⟩ := pair
    rw [reached.frame run state]
    exact outside

theorem load_value (run : Run 2) (state : FragmentV1Machine.State) (frame : state.machine.x 6 = run.a.frames) (q : Fin 31) :
    (Word.exec (.memory true .x (Recipe.reg q) 6 (.offset 0x4a40)) state).machine.x q = word run state := by
  have loaded := SShape.Split.Control.load_register state.machine .x q (6 : Fin 31) (.offset 0x4a40) trivial (by decide) q
  simpa [word,Word.exec,Arm64.address,Recipe.read_reg,Arm64.State.readX,Arm64.Size.bytes,frame,BitVec.setWidth_eq,
    show Recipe.reg (6 : Fin 31) = (6 : Reg) from rfl] using loaded

theorem fallthrough_false (state : Arm64.State) (cond : BitVec 4) (off : Addr) (different : off ≠ 4)
    (next : (Arm64.exec (.branchCond cond off) state).pc = state.pc+4) : Arm64.condition state.flags cond = false := by
  cases chosen : Arm64.condition state.flags cond
  · rfl
  · simp only [Arm64.exec,chosen,ite_true] at next
    have same : off = 4 := by bv_omega
    contradiction

end SDscan.Split.Quote.RootGuard
