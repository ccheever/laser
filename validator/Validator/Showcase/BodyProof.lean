import Validator.Showcase.ClassifierProof

/-!
[inferred] Step-specific symbolic execution. Frame facts are stated separately
from scratch registers, allowing a hand lowering to choose scratch allocation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — explicit memory equality.
-/
namespace Validator.Showcase
namespace IdentStep

set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

def Ready (s : State) : Prop :=
  s.v 8 = splat 32 ∧ s.v 9 = splat 9 ∧ s.v 10 = splat 95 ∧ s.v 11 = splat 96 ∧
  s.v 12 = splat 123 ∧ s.v 13 = splat 47 ∧ s.v 14 = splat 58 ∧ s.v 15 = splat 45

def Frame (s t : State) : Prop :=
  t.mem = s.mem ∧ t.x 0 = s.x 0 ∧ t.x 2 = s.x 2 ∧ t.x 3 = s.x 3 ∧
  t.x 4 = s.x 4 ∧ t.x 7 = s.x 7 ∧ t.x 9 = s.x 9

theorem frame_refl (s : State) : Frame s s := ⟨rfl,rfl,rfl,rfl,rfl,rfl,rfl⟩
theorem frame_trans {s t u : State} (h : Frame s t) (g : Frame t u) : Frame s u := by
  rcases h with ⟨hm,h0,h2,h3,h4,h7,h9⟩
  rcases g with ⟨gm,g0,g2,g3,g4,g7,g9⟩
  exact ⟨gm.trans hm,g0.trans h0,g2.trans h2,g3.trans h3,g4.trans h4,g7.trans h7,g9.trans h9⟩

def spaceDistance (s : State) : U64 :=
  (shrn4 (~~~spacesVec (s.mem.readLE (s.x 0 + s.x 1) 16))).ctz >>> 2
def identDistance (s : State) : U64 :=
  (shrn4 (~~~identVec (s.mem.readLE (s.x 0 + s.x 1) 16)
    (s.mem.readLE (s.x 0 + s.x 1 + 1) 16))).ctz >>> 2

theorem spaceBody_correct (f : Nat) (s : State) (h : Ready s) : ∃ t,
    exec f spaceBody s = some t ∧ t.x 1 = s.x 1 + spaceDistance s ∧
    t.x 5 = spaceDistance s ∧ Frame s t ∧ Ready t := by
  rcases h with ⟨h8,h9,h10,h11,h12,h13,h14,h15⟩
  let t := (exec f spaceBody s).getD s
  refine ⟨t, ?_, ?_, ?_, ?_, ?_⟩
  all_goals simp [t, spaceBody, advance, block, i, exec_seq, Instr.eval, Arg.eval,
    IntOp.eval, VecOp.eval, State.setX, State.setV, spaceDistance, spacesVec,
    Frame, Ready, h8,h9,h10,h11,h12,h13,h14,h15]

theorem identBody_correct (f : Nat) (s : State) (h : Ready s) : ∃ t,
    exec f identBody s = some t ∧ t.x 1 = s.x 1 + identDistance s ∧
    t.x 5 = identDistance s ∧ Frame s t ∧ Ready t := by
  rcases h with ⟨h8,h9,h10,h11,h12,h13,h14,h15⟩
  let t := (exec f identBody s).getD s
  refine ⟨t, ?_, ?_, ?_, ?_, ?_⟩
  all_goals simp [t, identBody, alpha, advance, block, i, imm, exec_seq, Instr.eval, Arg.eval,
    IntOp.eval, VecOp.eval, State.setX, State.setV, identDistance, identVec, alphaVec,
    Frame, Ready, h8,h9,h10,h11,h12,h13,h14,h15]

end IdentStep
namespace IdentStep
set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

theorem constants_correct (f : Nat) (s : State) : ∃ t,
    exec f constants s = some t ∧ t.x = s.x ∧ t.mem = s.mem ∧ Ready t := by
  let t := (exec f constants s).getD s
  refine ⟨t, ?_, ?_, ?_, ?_⟩
  all_goals simp [t, constants, block, i, Instr.eval, State.setV, Ready]

theorem load_byte (m : Mem) (a : Addr) : m.readLE a 1 = m a := by
  have h := readLE_byte m a 1 0 (by decide)
  change (m.readLE a 1).extractLsb' 0 (8*1) = m (a+0#64) at h
  simpa only [BitVec.extractLsb'_eq_self, BitVec.add_zero] using h

theorem starts_correct (f : Nat) (s : State) (hr : Ready s) : ∃ t,
    exec f starts s = some t ∧ t.x 1 = s.x 1 ∧
    t.x 9 = (if Spec.first (s.mem (s.x 0 + s.x 1)) then 1 else 0) ∧
    t.mem = s.mem ∧ t.x 0 = s.x 0 ∧ t.x 2 = s.x 2 ∧ t.x 3 = s.x 3 ∧
    t.x 4 = s.x 4 ∧ Ready t := by
  have hb := starts_byte (s.mem (s.x 0 + s.x 1))
  let t := (exec f starts s).getD s
  refine ⟨t, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  all_goals simp [t, starts, block, i, imm, eq, Cond.eval, Instr.eval, Arg.eval,
    IntOp.eval, State.setX, Width.bytes, load_byte, Ready] at *
  all_goals try (split <;> simp_all)
  all_goals try (split <;> simp_all)
  all_goals generalize hbyte : s.mem (s.x 0 + s.x 1) = b at *
  all_goals have hv := starts_value b
  all_goals simp_all
  all_goals have hnot : ¬(b.setWidth 64 ||| 32#64) - 97#64 ≤ 25#64 := BitVec.not_le.mpr ‹_›
  all_goals rw [ite_eq_right hnot] at hv
  all_goals split at hv <;> simp_all

theorem emit_correct (f : Nat) (s : State) (m : Mem) (a : Spec.Args) (q e : Nat)
    (hm : s.mem = m) (h1 : s.x 1 = BitVec.ofNat 64 e) (h7 : s.x 7 = BitVec.ofNat 64 q)
    (h2 : s.x 2 = a.out) (h3 : s.x 3 = a.line.setWidth 64)
    (h4 : s.x 4 = BitVec.ofNat 64 a.lineStart) (hl : a.lineStart ≤ q) : ∃ t,
    exec f emit s = some t ∧ t.x 1 = s.x 1 ∧ t.x 9 = s.x 9 ∧
    t.mem = Spec.writeIdent m a q e := by
  have hsub : BitVec.ofNat 64 q - BitVec.ofNat 64 a.lineStart = BitVec.ofNat 64 (q-a.lineStart) := by
    have heq : q = (q-a.lineStart)+a.lineStart := by omega
    calc
      _ = (BitVec.ofNat 64 (q-a.lineStart) + BitVec.ofNat 64 a.lineStart) - BitVec.ofNat 64 a.lineStart := by
        rw [← BitVec.ofNat_add, ← heq]
      _ = _ := BitVec.add_sub_cancel _ _
  let t := (exec f emit s).getD s
  refine ⟨t, ?_, ?_, ?_, ?_⟩
  all_goals simp [t, emit, block, i, imm, Instr.eval, Arg.eval, IntOp.eval, State.setX,
    Width.bytes, hm,h1,h7,h2,h3,h4, Spec.writeIdent, BitVec.ofNat_add,
    hsub]
  all_goals rfl

end IdentStep
end Validator.Showcase
