import Lz4W.Paths.XSemantic

/-! [observed] Bounded abstract walks stabilize before the shared resume horizon.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — keep the same continuation answer.
-/
namespace Lz4W.Paths.X
open Validator Arm64 Split
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def phaseDepth : Abstract.Phase → Nat
  | .literalLength _ => 5
  | .literalCopy .. => 4
  | .offset _ => 3
  | .matchLength .. => 2
  | .matchCopy .. | .endCheck _ => 1
  | _ => 0

theorem phaseDepth_bound (p : Abstract.Phase) : phaseDepth p ≤ 5 := by cases p <;> simp [phaseDepth]

theorem phaseDepth_step (src : ByteArray) (cap : Nat) (a : Abstract.State)
    (h : 0 < phaseDepth a.phase) :
    phaseDepth (Abstract.step src cap a).phase < phaseDepth a.phase := by
  cases hp : a.phase with
  | token | accept | refuse => simp [hp, phaseDepth] at h
  | literalLength token =>
    cases he : Lz4Spec.readLength src cap (token/16) 0 a.pos with
    | none => simp [Abstract.step, hp, he, phaseDepth]
    | some pair => obtain ⟨len, next⟩ := pair; simp [Abstract.step, hp, he, phaseDepth]
  | literalCopy token len =>
    simp only [Abstract.step, hp]
    by_cases past : a.pos+len > src.size
    · simp only [ite_eq_left past, phaseDepth]; decide
    · simp only [ite_eq_right past]
      by_cases over : a.out.size + (src.extract a.pos (a.pos+len)).size > cap
      · simp only [ite_eq_left over, phaseDepth]; decide
      · simp only [ite_eq_right over]
        by_cases final : a.pos+len = src.size <;> simp [final, phaseDepth]
  | offset token =>
    by_cases present : a.pos+1 < src.size <;> simp [Abstract.step, hp, present, phaseDepth]
  | matchLength off nibble =>
    cases he : Lz4Spec.readLength src cap nibble 4 a.pos with
    | none => simp [Abstract.step, hp, he, phaseDepth]
    | some pair => obtain ⟨len, next⟩ := pair; simp [Abstract.step, hp, he, phaseDepth]
  | matchCopy off len =>
    by_cases invalid : off = 0 ∨ off > a.out.size ∨ a.out.size + len > cap <;>
      simp [Abstract.step, hp, invalid, phaseDepth]
  | endCheck lit =>
    cases he : (a.pos = src.size && Lz4Spec.ending a.lastMatch lit a.out.size) <;>
      simp [Abstract.step, hp, he, phaseDepth]

theorem walk_stable (src : ByteArray) (cap k : Nat) (a : Abstract.State)
    (h : phaseDepth a.phase ≤ k) :
    Abstract.walk src cap (k+1) a = Abstract.walk src cap k a := by
  induction k generalizing a with
  | zero =>
    cases hp : a.phase <;> simp_all [phaseDepth, Abstract.walk]
  | succ k ih =>
    by_cases hd : phaseDepth a.phase = 0
    · cases hp : a.phase <;> simp_all [phaseDepth, Abstract.walk]
    · have hs := phaseDepth_step src cap a (by omega)
      have ht := ih (Abstract.step src cap a) (by omega)
      cases hp : a.phase <;> simp_all [Abstract.walk]

/-- [observed] Every non-head, nonterminal abstract step preserves resume. -/
theorem resume_step (src : ByteArray) (cap : Nat) (a : Abstract.State)
    (h : 0 < phaseDepth a.phase) :
    Abstract.resume src cap (Abstract.step src cap a) = Abstract.resume src cap a := by
  have hb : phaseDepth (Abstract.step src cap a).phase ≤ 5 := phaseDepth_bound _
  have he := walk_stable src cap 5 (Abstract.step src cap a) hb
  unfold Abstract.resume
  rw [he]
  cases hp : a.phase <;> simp_all [phaseDepth, Abstract.walk]

end Lz4W.Paths.X
