import Validator.Lower.FragmentV1Encode.Encoder

/-!
[inferred] A syntactic sufficient check for the frozen semantic no-write contract.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve the frame base, host reserved registers, SP and vectors.
-/
namespace Validator.Lower.FragmentV1.Encode
open Arm64

private def destination (r : Reg) : Bool :=
  r.toNat != 6 && r.toNat != 18 && r.toNat != 29

/-- Writeback and vector forms are rejected even when the encoder could be
extended to support them. Register 31 is allowed only where it means ZR. -/
def reserved : Instr → Bool
  | .addSub _ _ flags d _ rhs => destination d &&
      (match rhs with | .shifted .. => true | _ => flags || d != 31)
  | .logical _ _ _ d _ (.shifted ..) => destination d
  | .moveWide _ _ d _ _ | .bitfield _ _ d _ _ _ | .shiftVar _ _ d _ _
  | .multiply _ _ d _ _ _ | .adr _ d _ | .select _ _ d _ _ _ | .bit _ _ d _ => destination d
  | .memory load size t _ (.offset _) | .memory load size t _ (.reg ..) =>
      size != .q && (!load || destination t)
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => true
  | _ => false

private def Preserved (s t : Arm64.State) : Prop :=
  t.sp = s.sp ∧ t.x 6 = s.x 6 ∧ t.x 18 = s.x 18 ∧ t.x 29 = s.x 29 ∧
    ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.v r = s.v r

private theorem write_preserves (s : Arm64.State) (d : Reg) (value : BitVec 64) (sp : Bool)
    (hd : destination d = true) (hsp : sp = false ∨ d ≠ 31) :
    Preserved s (s.writeX d value sp) := by
  have hd' : d.toNat ≠ 6 ∧ d.toNat ≠ 18 ∧ d.toNat ≠ 29 := by
    simpa [destination, and_assoc] using hd
  simp only [State.writeX]
  split
  · refine ⟨rfl, ?_, ?_, ?_, by intros; rfl⟩
    · change (if 6 = d.toNat then value else s.x 6) = s.x 6
      rw [if_neg (Ne.symm hd'.1)]
    · change (if 18 = d.toNat then value else s.x 18) = s.x 18
      rw [if_neg (Ne.symm hd'.2.1)]
    · change (if 29 = d.toNat then value else s.x 29) = s.x 29
      rw [if_neg (Ne.symm hd'.2.2)]
  · split
    · rename_i h hs
      rcases hsp with hsp | hsp
      · simp_all
      · have : d = 31 := by apply BitVec.eq_of_toNat_eq; have := d.isLt; simp; omega
        exact (hsp this).elim
    · exact ⟨rfl, rfl, rfl, rfl, by intros; rfl⟩

/-- Kernel proof against `Arm64.exec`, rather than a promise about explicit
assembly destinations: implicit SP writes and memory writebacks matter too. -/
theorem reserved_sound (instruction : Instr) (h : reserved instruction = true) :
    ReservedInstruction instruction := by
  intro s
  change Preserved s (Arm64.exec instruction s)
  cases instruction with
  | addSub w sub flags d n rhs =>
    have hd : destination d = true := (Bool.and_eq_true_iff.mp h).1
    have hs := (Bool.and_eq_true_iff.mp h).2
    change Preserved s (execAdd s w sub flags d n rhs)
    cases rhs <;> cases flags <;>
      simp_all only [reserved, Bool.true_or, Bool.false_or, Bool.and_true, Bool.and_eq_true_iff,
        execAdd, State.write]
    all_goals first
      | exact write_preserves _ _ _ _ hd (Or.inl rfl)
      | apply write_preserves _ _ _ _ hd; right; simpa using hs
  | logical w op inv d n rhs =>
    cases rhs <;> simp_all [reserved]
    change Preserved s (execLogical s w op inv d n (.shifted _ _ _))
    simp only [execLogical]
    cases op <;> simp only [reduceCtorEq, ite_true, ite_false]
    all_goals exact write_preserves _ _ _ false h (Or.inl rfl)
  | memory load size t n addr =>
    cases addr <;> simp_all [reserved]
    all_goals
      obtain ⟨hq, hd⟩ := h
      have hq' : size ≠ .q := by intro eq; subst size; cases hq
      change Preserved s (execMemory s load size t n _)
      cases load <;> simp_all [execMemory, address, writeback, Preserved]
      all_goals exact write_preserves _ _ _ false hd (Or.inl rfl)
  | branch link off =>
    cases link <;> simp [Arm64.exec, Preserved]
    exact write_preserves _ _ _ false (by decide) (Or.inl rfl)
  | branchCond _ _ | compareBranch _ _ _ _ | testBranch _ _ _ _ | branchReg _ _ =>
    exact ⟨rfl, rfl, rfl, rfl, by intros; rfl⟩
  | moveWide w op d imm k =>
    change Preserved s (execMoveWide s w op d imm k)
    exact write_preserves _ _ _ false h (Or.inl rfl)
  | bitfield w signed d n r t =>
    change Preserved s (execBitfield s w signed d n r t)
    exact write_preserves _ _ _ false h (Or.inl rfl)
  | shiftVar _ _ _ _ _ | multiply _ _ _ _ _ _ | adr _ _ _ | select _ _ _ _ _ _ =>
    change Preserved s (s.writeX _ _ false)
    exact write_preserves _ _ _ false h (Or.inl rfl)
  | bit w op d n =>
    change Preserved s (execBit s w op d n)
    exact write_preserves _ _ _ false h (Or.inl rfl)
  | _ => simp [reserved] at h

#print axioms reserved_sound
end Validator.Lower.FragmentV1.Encode
