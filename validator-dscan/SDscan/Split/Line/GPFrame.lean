import SDscan.Split.Line.RootAssignment
import SDscan.Split.Line.MemoryContext

/-! [inferred] The local read/write summaries frame every unlisted GP
register in the actual ISA semantics, including existing NEON context words.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finite effects must have a semantic framing theorem.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def plainMode : Address → Bool
  | .offset _ | .reg .. => true
  | _ => false

theorem plain_mode_sound (mode : Address) (checked : plainMode mode = true) : PlainMode mode := by
  cases mode <;> first | trivial | contradiction

def gpFrameEligible : Instr → Bool
  | .memory _ _ _ _ mode => plainMode mode
  | .vecMovi .. | .vecCompare .. | .vecLogical .. | .vecShrn .. | .vecShift .. | .vecReduce .. | .vecToGP .. => true
  | .branch .. => true
  | other => (SPromote.Static.effects other).isSome

theorem destination_different (d : Reg) (q : Fin 31) (absent : q.val ∉ gpKey d) : q.val ≠ d.toNat := by
  intro same
  exact absent (by simp [gpKey,←same,q.isLt])

theorem memory_effects_frame (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (plain : PlainMode mode) (state : Arm64.State) : EffectsFrame (.memory load size rt rn mode) state := by
  intro q absent
  change (execMemory state load size rt rn mode).x q = state.x q
  rw [memory_plain state load size rt rn mode plain]
  cases load with
  | false => rfl
  | true =>
    cases size with
    | q => rfl
    | b | h | w | x =>
      apply SPromote.SummarySound.register_write_frame
      apply destination_different rt q
      simpa +decide [effects] using absent

theorem effects_frame (instruction : Instr) (eligible : gpFrameEligible instruction = true)
    (state : Arm64.State) : EffectsFrame instruction state := by
  intro q absent
  cases instruction with
  | memory load size rt rn mode =>
    exact memory_effects_frame load size rt rn mode (plain_mode_sound mode eligible) state q absent
  | vecMovi d value width =>
    change (execVecMovi state d value width).x q = state.x q
    rfl
  | vecCompare op d r m =>
    change (execVecCompare state op d r m).x q = state.x q
    rfl
  | vecLogical op d r m =>
    change (execVecLogical state op d r m).x q = state.x q
    rfl
  | vecShrn d r amount =>
    change (execVecShrn state d r amount).x q = state.x q
    rfl
  | vecShift left bits d r amount =>
    change (execVecShift state left bits d r amount).x q = state.x q
    rfl
  | vecReduce op d r =>
    change (execVecReduce state op d r).x q = state.x q
    rfl
  | vecToGP width bits d r lane =>
    change (state.writeX d (((Arm64.lane bits (state.readV r) lane).setWidth width.bits).setWidth 64) false).x q = state.x q
    exact SPromote.SummarySound.register_write_frame state d _ false q (destination_different d q absent)
  | branch link off =>
    cases link with
    | false => rfl
    | true =>
      change (state.writeX 30 _ false).x q = state.x q
      apply SPromote.SummarySound.register_write_frame
      intro same
      apply absent
      simp only [effects,List.mem_singleton]
      simpa using same
  | _ =>
    simp only [gpFrameEligible] at eligible
    obtain ⟨summary,checked⟩ := Option.isSome_iff_exists.mp eligible
    exact SPromote.SummarySound.register_frame _ summary checked (by trivial) state q
      (by simpa only [effects,checked] using absent)

#print axioms effects_frame
end SDscan.Split.Line
