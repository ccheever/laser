import Lz4W.Abstract

/-! [observed] Shared bounded walks of the frozen abstract machine.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — preserve the continuation without changing the abstract model.
-/
namespace Lz4W.Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def phaseRank : Abstract.Phase → Nat
  | .literalLength _ => 5
  | .literalCopy .. => 4
  | .offset _ => 3
  | .matchLength .. => 2
  | .matchCopy .. | .endCheck _ => 1
  | _ => 0

theorem phaseRank_bound (p : Abstract.Phase) : phaseRank p ≤ 5 := by
  cases p <;> simp [phaseRank]

theorem phaseRank_step (src : ByteArray) (cap : Nat) (a : Abstract.State)
    (h : 0 < phaseRank a.phase) :
    phaseRank (Abstract.step src cap a).phase < phaseRank a.phase := by
  cases hp : a.phase with
  | token | accept | refuse => simp [hp, phaseRank] at h
  | literalLength token =>
    cases he : Lz4Spec.readLength src cap (token/16) 0 a.pos with
    | none => simp [Abstract.step, hp, he, phaseRank]
    | some pair => cases pair; simp [Abstract.step, hp, he, phaseRank]
  | literalCopy token len =>
    by_cases hi : a.pos+len > src.size
    · simp [Abstract.step, hp, hi, phaseRank]
    · by_cases hc : a.out.size+(src.extract a.pos (a.pos+len)).size > cap
      · simp only [Abstract.step, hp, ite_eq_right hi, ite_eq_left hc, phaseRank]; decide
      · by_cases hf : a.pos+len = src.size
        · simp only [Abstract.step, hp, ite_eq_right hi, ite_eq_right hc, ite_eq_left hf, phaseRank]; decide
        · simp only [Abstract.step, hp, ite_eq_right hi, ite_eq_right hc, ite_eq_right hf, phaseRank]; decide
  | offset token =>
    by_cases hi : a.pos+1 < src.size <;> simp [Abstract.step, hp, hi, phaseRank]
  | matchLength off nibble =>
    cases he : Lz4Spec.readLength src cap nibble 4 a.pos with
    | none => simp [Abstract.step, hp, he, phaseRank]
    | some pair => cases pair; simp [Abstract.step, hp, he, phaseRank]
  | matchCopy off len =>
    by_cases hi : off = 0 ∨ off > a.out.size ∨ a.out.size+len > cap <;>
      simp [Abstract.step, hp, hi, phaseRank]
  | endCheck lit =>
    by_cases hi : (decide (a.pos = src.size) && Lz4Spec.ending a.lastMatch lit a.out.size) = true <;>
      simp [Abstract.step, hp, hi, phaseRank]

theorem walk_stable (src : ByteArray) (cap n k : Nat) (a : Abstract.State)
    (h : phaseRank a.phase ≤ n) :
    Abstract.walk src cap (n+k) a = Abstract.walk src cap n a := by
  induction n generalizing a with
  | zero =>
    cases hp : a.phase <;> simp_all [phaseRank, Abstract.walk]
    all_goals cases k <;> simp [Abstract.walk, hp]
  | succ n ih =>
    rw [show n+1+k = (n+k)+1 by omega]
    cases hp : a.phase <;> simp only [Abstract.walk, hp]
    all_goals apply ih
    all_goals have hr := phaseRank_step src cap a (by simp [hp, phaseRank])
    all_goals have hr' : phaseRank (Abstract.step src cap a).phase < phaseRank a.phase := hr
    all_goals have hn : phaseRank a.phase ≤ n+1 := h
    all_goals omega

theorem resume_phase_step (src : ByteArray) (cap : Nat) (a : Abstract.State)
    (h : 0 < phaseRank a.phase) :
    Abstract.resume src cap (Abstract.step src cap a) = Abstract.resume src cap a := by
  have hw : Abstract.walk src cap 6 (Abstract.step src cap a) = Abstract.walk src cap 7 a := by
    cases hp : a.phase <;> simp_all [phaseRank, Abstract.walk]
  have bound : phaseRank a.phase ≤ 6 := by cases a.phase <;> simp [phaseRank]
  have hs := walk_stable src cap 6 1 a bound
  rw [hs] at hw
  simp only [Abstract.resume, hw]

end Lz4W.Machine
