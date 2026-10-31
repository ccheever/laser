import SDscan.Split.Quote.LinkFrame

/-! [inferred] Calls and the predecessor's vector instructions preserve x9;
ordinary scalar words use their independently proved register summaries.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — frame the trimmed limit across inherited scan code.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarPreserves (q : Fin 31) (instruction : Instr) : Bool :=
  SShape.Split.Control.noWriteback instruction && match SPromote.Static.effects instruction with
    | some summary => !(summary.definitions.contains q.val)
    | none => false

theorem scalar_preserves_register (q : Fin 31) (instruction : Instr)
    (checked : scalarPreserves q instruction = true) (state : Arm64.State) :
    (Arm64.exec instruction state).x q = state.x q := by
  obtain ⟨writeback,effects⟩ := Bool.and_eq_true_iff.mp checked
  cases actual : SPromote.Static.effects instruction with
  | none => simp [actual] at effects
  | some summary =>
    have absent : q.val ∉ summary.definitions := by
      intro member
      have found : summary.definitions.contains q.val = true := List.contains_iff_mem.mpr member
      simp only [actual,found,Bool.not_true] at effects
      contradiction
    exact SPromote.SummarySound.register_frame _ summary actual
      (SShape.Split.Control.noWriteback_sound _ writeback) state q absent

def preserves9 (instruction : Instr) : Bool := match instruction with
  | .branch .. | .vecMovi .. | .vecCompare .. | .vecLogical .. | .vecShrn .. => true
  | .vecToGP _ _ rd _ _ => rd != 9
  | _ => scalarPreserves 9 instruction

theorem preserves9_sound (instruction : Instr) (checked : preserves9 instruction = true) (state : Arm64.State) :
    (Arm64.exec instruction state).x 9 = state.x 9 := by
  cases instruction
  all_goals first | rfl | (apply scalar_preserves_register; simpa only [preserves9] using checked) | skip
  case branch link off => cases link <;> rfl
  case vecToGP width bits rd rn index =>
    have different : rd ≠ 9 := by simpa [preserves9,beq_iff_eq] using checked
    change (state.write width rd _).x 9 = _
    apply SPromote.SummarySound.register_write_frame
    intro equal
    exact different (BitVec.eq_of_toNat_eq equal.symm)

end SDscan.Split.Quote
