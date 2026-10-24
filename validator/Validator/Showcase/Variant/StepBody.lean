import Validator.Showcase.Variant.StepClassifier

/-!
[inferred] Symbolic execution of the new nibble-table block programs.
Frame and the output emitter come from the first proof.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — variant-specific block obligations.
-/
namespace Validator.Showcase.IdentStep2
open IdentStep
set_option maxRecDepth 4096
set_option maxHeartbeats 4000000

def Ready (s : State) : Prop :=
  s.v 8 = lowTable ∧ s.v 9 = highTable ∧ s.v 10 = splat 15 ∧ s.v 11 = splat 0 ∧
  s.v 12 = splat 15 ∧ s.v 13 = splat 3 ∧ s.v 14 = splat 96 ∧ s.v 15 = splat 16

def spaceDistance (s : State) : U64 :=
  (shrn4 (~~~spacesVec (s.mem.readLE (s.x 0 + s.x 1) 16))).ctz >>> 2

def identDistance (s : State) : U64 :=
  let addr := s.x 0 + s.x 1
  (shrn4 (~~~identVec (s.mem.readLE addr 16)
    (vext (s.mem.readLE addr 16) (s.mem.readLE (addr+16) 16) 1))).ctz >>> 2

theorem spaceBlock_correct (f : Nat) (s : State) (h : Ready s) : ∃ t,
    exec f spaceBlock s = some t ∧ t.x 1 = s.x 1 + spaceDistance s ∧
    t.x 5 = spaceDistance s ∧ Frame s t ∧ Ready t := by
  rcases h with ⟨h8,h9,h10,h11,h12,h13,h14,h15⟩
  let t := (exec f spaceBlock s).getD s
  refine ⟨t, ?_, ?_, ?_, ?_, ?_⟩
  all_goals simp [t, spaceBlock, classify, advance, IdentStep.advance, block, i,
    exec_seq, Instr.eval, Arg.eval, IntOp.eval, VecOp.eval, State.setX, State.setV,
    spaceDistance, spacesVec, classVec, nibbleClass, masked, Frame, Ready,
    h8,h9,h10,h11,h12,h13,h14,h15]
  all_goals rfl

theorem identBlock_correct (f : Nat) (s : State) (h : Ready s) : ∃ t,
    exec f identBlock s = some t ∧ t.x 1 = s.x 1 + identDistance s ∧
    t.x 5 = identDistance s ∧ Frame s t ∧ Ready t := by
  rcases h with ⟨h8,h9,h10,h11,h12,h13,h14,h15⟩
  let t := (exec f identBlock s).getD s
  refine ⟨t, ?_, ?_, ?_, ?_, ?_⟩
  all_goals simp [t, identBlock, classify, advance, IdentStep.advance, block, i, imm,
    exec_seq, Instr.eval, Arg.eval, IntOp.eval, VecOp.eval, State.setX, State.setV,
    identDistance, identVec, classVec, nibbleClass, masked, Frame, Ready,
    h8,h9,h10,h11,h12,h13,h14,h15]
  all_goals rfl

theorem constants_correct (f : Nat) (s : State) : ∃ t,
    exec f constants s = some t ∧ t.x = s.x ∧ t.mem = s.mem ∧ Ready t := by
  let t := (exec f constants s).getD s
  refine ⟨t, ?_, ?_, ?_, ?_⟩
  all_goals simp [t, constants, block, i, Instr.eval, State.setV, Ready]

theorem starts_correct (f : Nat) (s : State) (hr : Ready s) : ∃ t,
    exec f starts s = some t ∧ t.x 1 = s.x 1 ∧
    t.x 9 = (if Spec.first (s.mem (s.x 0 + s.x 1)) then 1 else 0) ∧
    t.mem = s.mem ∧ t.x 0 = s.x 0 ∧ t.x 2 = s.x 2 ∧ t.x 3 = s.x 3 ∧
    t.x 4 = s.x 4 ∧ Ready t := by
  rcases hr with ⟨h8,h9,h10,h11,h12,h13,h14,h15⟩
  have hk : (4 : Fin 8).val = 4 := rfl
  have hv := first_value (s.mem (s.x 0 + s.x 1))
  simp [bits, nibbleByte, tableByte] at hv
  let t := (exec f starts s).getD s
  refine ⟨t, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  all_goals simp [t, starts, classify, block, i, imm, eq, Cond.eval, Instr.eval,
    Arg.eval, IntOp.eval, VecOp.eval, State.setX, State.setV, Ready,
    h8,h9,h10,h11,h12,h13,h14,h15, hk, tableByte]
  all_goals exact hv

end Validator.Showcase.IdentStep2
