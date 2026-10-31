import SDscan.Split.Line.ScalarLoop
import SDscan.Split.Line.DemandChecks

/-! [inferred] The join demands exactly the live source values. Scratch
registers and vectors need not agree at word 84.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — justify liveness before discarding scan temporaries.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def Agree (keys : List Nat) (source target : Arm64.State) : Prop :=
  (∀ r : Fin 31, r.val ∈ keys → source.x r = target.x r) ∧
  (32 ∈ keys → source.flags = target.flags) ∧
  (∀ r : Fin 32, 64+r.val ∈ keys → source.v r = target.v r)

theorem source_frames : ∀ instruction ∈ sourceCode.toList, instructionFrame instruction := by
  intro i member
  simp only [sourceCode,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals intro state; change DataFrame state _
  · apply frame_pc; apply frame_flags; exact frame_refl state
  · exact frame_pc state state _ (frame_refl state)
  · apply frame_pc; change DataFrame state (state.writeX 1 _ false); apply frame_gp; decide
  · apply frame_pc; change DataFrame state (state.writeX 0 _ false); apply frame_gp; decide
  · apply frame_pc; apply frame_flags; exact frame_refl state
  · exact frame_pc state state _ (frame_refl state)
  · apply frame_pc; change DataFrame state (state.writeX 13 _ true); apply frame_gp; decide
  · exact frame_pc state state _ (frame_refl state)

theorem scalar_loop_member (steps : Nat) (atEnd : Bool) :
    ∀ i ∈ scalarLoopCode steps atEnd, i ∈ sourceCode.toList := by
  induction steps with
  | zero =>
    cases atEnd <;> simp only [scalarLoopCode,Bool.false_eq_true,↓reduceIte]
    all_goals intro i member; exact List.mem_of_mem_take member
  | succ steps ih =>
    intro i member
    rcases List.mem_append.mp member with first | rest
    · exact first
    · exact ih i rest

theorem join_agree (source target sourceFinal targetFinal : Arm64.State)
    (initial : Agree (live 84) source target)
    (sourceFrame : DataFrame source sourceFinal) (targetFrame : DataFrame target targetFinal)
    (cursor : sourceFinal.x 13 = targetFinal.x 13) : Agree (live 84) sourceFinal targetFinal := by
  refine ⟨?_,?_,?_⟩
  · intro r member
    by_cases isCursor : r.val = 13
    · have equal : r = 13 := Fin.ext isCursor
      subst r
      exact cursor
    · have untouched : r.val ∉ [0,1,8,13] := by
        intro clobbered
        simp only [List.mem_cons,List.not_mem_nil,or_false] at clobbered
        rcases clobbered with h | h | h | h
        · exact join_dead 0 (by simp) (h ▸ member)
        · exact join_dead 1 (by simp) (h ▸ member)
        · exact join_dead 8 (by simp) (h ▸ member)
        · exact isCursor h
      exact (sourceFrame.2.2.1 r untouched).trans ((initial.1 r member).trans (targetFrame.2.2.1 r untouched).symm)
  · intro member
    exact False.elim (join_dead 32 (by simp) member)
  · intro r member
    have untouched : r.val ∉ [0,1] := by
      intro clobbered
      simp only [List.mem_cons,List.not_mem_nil,or_false] at clobbered
      rcases clobbered with h | h
      · have bad : 64 ∈ live 84 := by simpa only [h,Nat.add_zero] using member
        exact join_dead 64 (by simp) bad
      · have bad : 65 ∈ live 84 := by simpa only [h] using member
        exact join_dead 65 (by simp) bad
    exact (sourceFrame.2.2.2 r untouched).trans ((initial.2.2 r member).trans (targetFrame.2.2.2 r untouched).symm)

#print axioms join_agree
end SDscan.Split.Line
