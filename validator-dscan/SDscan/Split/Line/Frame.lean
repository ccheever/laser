import SDscan.Split.Line.Step

/-! [inferred] The line substitution has no stores. These local frames
include the full reserved vectors and arbitrary untouched GP registers.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — prove the real destination effects of the NEON block.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def instructionFrame (instruction : Instr) : Prop := ∀ state : Arm64.State,
    (exec instruction state).mem = state.mem ∧
    (exec instruction state).sp = state.sp ∧
    (∀ r : Fin 31, r.val ∉ [0,1,8,13] → (exec instruction state).x r = state.x r) ∧
    (∀ r : Fin 32, r.val ∉ [0,1] → (exec instruction state).v r = state.v r)

def DataFrame (state final : Arm64.State) : Prop :=
    final.mem = state.mem ∧ final.sp = state.sp ∧
    (∀ r : Fin 31, r.val ∉ [0,1,8,13] → final.x r = state.x r) ∧
    (∀ r : Fin 32, r.val ∉ [0,1] → final.v r = state.v r)

theorem frame_refl (state : Arm64.State) : DataFrame state state :=
  ⟨rfl,rfl,fun _ _ => rfl,fun _ _ => rfl⟩

theorem frame_pc (state final : Arm64.State) (pc : Addr) (framed : DataFrame state final) :
    DataFrame state {final with pc := pc} := framed

theorem frame_flags (state final : Arm64.State) (flags : Arm64.Flags) (framed : DataFrame state final) :
    DataFrame state {final with flags := flags} := framed

theorem frame_gp (state : Arm64.State) (d : Reg) (value : Addr) (stack : Bool)
    (allowed : d.toNat ∈ [0,1,8,13]) : DataFrame state (state.writeX d value stack) := by
  have valid : d.toNat < 31 := by simp only [List.mem_cons,List.not_mem_nil,or_false] at allowed; omega
  unfold Arm64.State.writeX
  rw [dif_pos valid]
  refine ⟨rfl,rfl,?_,fun _ _ => rfl⟩
  intro r absent
  have ne : r.val ≠ d.toNat := by intro eq; exact absent (eq ▸ allowed)
  exact if_neg ne

theorem frame_vec (state : Arm64.State) (d : Reg) (value : BitVec 128)
    (allowed : d.toNat ∈ [0,1]) : DataFrame state (state.writeV d value) := by
  refine ⟨rfl,rfl,fun _ _ => rfl,?_⟩
  intro r absent
  have ne : r.val ≠ d.toNat := by intro eq; exact absent (eq ▸ allowed)
  exact if_neg ne

theorem gap_frame : ∀ instruction ∈ gapCode.toList, instructionFrame instruction := by
  intro instruction member
  simp only [gapCode,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
    rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals intro state; change DataFrame state _
  · apply frame_pc; change DataFrame state (state.writeX 1 _ false); apply frame_gp; decide
  · apply frame_pc; apply frame_vec; decide
  · apply frame_pc; change DataFrame state (state.writeX 8 _ false); apply frame_gp; decide
  · apply frame_pc; apply frame_vec; decide
  · apply frame_pc; apply frame_vec; decide
  · apply frame_pc; apply frame_vec; decide
  · apply frame_pc; apply frame_gp; decide
  · exact frame_pc state state _ (frame_refl state)
  · apply frame_pc; change DataFrame state (state.writeX 13 _ true); apply frame_gp; decide
  · exact frame_pc state state _ (frame_refl state)
  · apply frame_pc; apply frame_gp; decide
  · apply frame_pc; apply frame_gp; decide
  · apply frame_pc; change DataFrame state (state.writeX 13 _ false); apply frame_gp; decide
  · apply frame_pc; apply frame_flags; exact frame_refl state
  · apply frame_pc; apply frame_gp; decide
  · exact frame_pc state state _ (frame_refl state)

theorem setup_branch_frame : instructionFrame (.branch false 17136) := by
  intro state
  exact ⟨rfl,rfl,fun _ _ => rfl,fun _ _ => rfl⟩

theorem code_frame (code : List Instr) (frames : ∀ instruction ∈ code, instructionFrame instruction)
    (state : Arm64.State) :
    (calculate code state).mem = state.mem ∧ (calculate code state).sp = state.sp ∧
    (∀ r : Fin 31, r.val ∉ [0,1,8,13] → (calculate code state).x r = state.x r) ∧
    (∀ r : Fin 32, r.val ∉ [0,1] → (calculate code state).v r = state.v r) := by
  induction code generalizing state with
  | nil => exact ⟨rfl,rfl,fun _ _ => rfl,fun _ _ => rfl⟩
  | cons instruction rest ih =>
    have first := frames instruction (by simp)
    have tail := ih (fun i member => frames i (by simp [member])) (exec instruction state)
    exact ⟨tail.1.trans (first state).1,tail.2.1.trans (first state).2.1,
      fun r absent => (tail.2.2.1 r absent).trans ((first state).2.2.1 r absent),
      fun r absent => (tail.2.2.2 r absent).trans ((first state).2.2.2 r absent)⟩

theorem miss_constant (state : Arm64.State) (constant : state.v 1 = Showcase.splat 10)
    (empty : mask state.mem (address state) = 0) :
    (calculate miss state).v 1 = Showcase.splat 10 ∧
    (calculate miss state).x 1 = state.x 1 := by
  rw [miss_result state constant empty]
  simp +decide [gathered,Arm64.State.writeV,Arm64.State.writeX,constant]

theorem line_reserved : ∀ instruction ∈ gapCode.toList, ReservedInstruction instruction := by
  intro instruction member state
  have framed := gap_frame instruction member state
  exact ⟨framed.2.1,framed.2.2.1 6 (by decide),framed.2.2.1 18 (by decide),
    framed.2.2.1 29 (by decide),fun r lo hi => framed.2.2.2 r (by simp; omega)⟩

#print axioms line_reserved
end SDscan.Split.Line
