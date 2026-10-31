import SDscan.Split.Line.Setup

/-! [inferred] Extend the existing scalar checker locally for the exact
NEON forms in the source context. Full v8–v15, x6, x18, x29 and SP are kept.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — semantic framing includes implicit destinations.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def NeonPreserves (state final : Arm64.State) : Prop :=
  final.sp = state.sp ∧ final.x 6 = state.x 6 ∧ final.x 18 = state.x 18 ∧ final.x 29 = state.x 29 ∧
    ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → final.v r = state.v r

theorem vector_preserves (state : Arm64.State) (d : Reg) (value : BitVec 128)
    (safe : d.toNat < 8 ∨ 16 ≤ d.toNat) : NeonPreserves state (state.writeV d value) := by
  refine ⟨rfl,rfl,rfl,rfl,?_⟩
  intro r lo hi
  change (if r.val = d.toNat then value else state.v r) = state.v r
  have different : r.val ≠ d.toNat := by omega
  exact if_neg different

def vectorDestination (d : Reg) : Bool := decide (d.toNat < 8 ∨ 16 ≤ d.toNat)
def neonReserved : Instr → Bool
  | .memory true .q d _ (.offset _) => vectorDestination d
  | .vecMovi d .. | .vecCompare _ d .. | .vecLogical _ d .. | .vecShrn d .. => vectorDestination d
  | .vecToGP .x64 _ d _ _ => decide (d = 0)
  | _ => false

theorem neon_reserved_sound (instruction : Instr) (checked : neonReserved instruction = true) :
    ReservedInstruction instruction := by
  cases instruction with
  | memory load size d r mode =>
    cases load <;> cases size <;> cases mode <;> simp only [neonReserved] at checked <;> try contradiction
    intro state
    change NeonPreserves state (state.writeV d _)
    apply vector_preserves
    exact of_decide_eq_true checked
  | vecMovi d value width =>
    intro state
    change NeonPreserves state (state.writeV d _)
    exact vector_preserves state d _ (of_decide_eq_true checked)
  | vecCompare op d r m =>
    intro state
    change NeonPreserves state (state.writeV d _)
    exact vector_preserves state d _ (of_decide_eq_true checked)
  | vecLogical op d r m =>
    intro state
    change NeonPreserves state (state.writeV d _)
    exact vector_preserves state d _ (of_decide_eq_true checked)
  | vecShrn d r amount =>
    intro state
    change NeonPreserves state (state.writeV d _)
    exact vector_preserves state d _ (of_decide_eq_true checked)
  | vecToGP width bits d r index =>
    cases width <;> simp only [neonReserved,decide_eq_true_eq] at checked <;> try contradiction
    subst d
    intro state
    have framed := frame_gp state 0 ((Arm64.lane bits (state.readV r) index).setWidth 64) false (by decide)
    exact ⟨framed.2.1,framed.2.2.1 6 (by decide),framed.2.2.1 18 (by decide),
      framed.2.2.1 29 (by decide),fun r lo hi => framed.2.2.2 r (by simp; omega)⟩
  | _ => simp only [neonReserved] at checked <;> contradiction

def scanReserved (instruction : Instr) : Bool := SShape.shapeReserved instruction || neonReserved instruction

theorem scan_reserved_sound (instruction : Instr) (checked : scanReserved instruction = true) :
    ReservedInstruction instruction := by
  rcases Bool.or_eq_true_iff.mp checked with old | neon
  · exact SShape.shapeReserved_sound instruction old
  · exact neon_reserved_sound instruction neon

#print axioms scan_reserved_sound
end SDscan.Split.Line
