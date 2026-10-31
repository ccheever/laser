import Lz4W.Paths.SMemory

/-! [observed] Continuation and phase facts used by the shortcut.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — advance the frozen automaton.
-/
namespace Lz4W.Paths.S
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

def phaseRank : Abstract.Phase → Nat
  | .literalLength _ => 5
  | .literalCopy .. => 4
  | .offset _ => 3
  | .matchLength .. => 2
  | .matchCopy .. | .endCheck _ => 1
  | _ => 0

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

theorem resume_step (src : ByteArray) (cap : Nat) (a : Abstract.State)
    (h : 0 < phaseRank a.phase) :
    Abstract.resume src cap (Abstract.step src cap a) = Abstract.resume src cap a := by
  have hw : Abstract.walk src cap 6 (Abstract.step src cap a) = Abstract.walk src cap 7 a := by
    cases hp : a.phase <;> simp_all [phaseRank, Abstract.walk]
  have bound : phaseRank a.phase ≤ 6 := by cases a.phase <;> simp [phaseRank]
  have hs := walk_stable src cap 6 1 a bound
  rw [hs] at hw
  simp only [Abstract.resume, hw]

theorem steps_trans {src : ByteArray} {cap : Nat} {a b d : Abstract.State}
    (h : Abstract.Steps src cap a b) (g : Abstract.Steps src cap b d) :
    Abstract.Steps src cap a d := by
  induction h with
  | refl => exact g
  | cons s t u he _ ih => exact .cons s t d he (ih g)

theorem steps_one (src : ByteArray) (cap : Nat) (a : Abstract.State) :
    Abstract.Steps src cap a (Abstract.step src cap a) :=
  .cons a _ _ rfl (.refl _)

def literalState (src : ByteArray) (a : Abstract.State) (token len : Nat) : Abstract.State :=
  {a with pos := a.pos + len, out := a.out ++ src.extract a.pos (a.pos+len), phase := .offset token}

def offsetValue (src : ByteArray) (p : Nat) : Nat := src[p]!.toNat + 256 * src[p+1]!.toNat

def offsetState (src : ByteArray) (a : Abstract.State) (token : Nat) : Abstract.State :=
  {a with pos := a.pos+2, phase := .matchLength (offsetValue src a.pos) (token%16)}

def shortState (a : Abstract.State) (off token : Nat) : Abstract.State :=
  {a with phase := .matchCopy off (token%16+4)}

def matchedState (a : Abstract.State) (off len : Nat) : Abstract.State :=
  {a with out := a.out ++ Lz4Spec.matchBytes a.out off len
          lastMatch := some a.out.size
          phase := .token}

@[simp] theorem literal_size (src : ByteArray) (a : Abstract.State) (token len : Nat)
    (h : a.pos+len ≤ src.size) :
    (literalState src a token len).out.size = a.out.size+len := by
  simp [literalState, ByteArray.size_extract, Nat.min_eq_left h, Nat.min_eq_left (by omega : a.pos ≤ src.size)]

theorem literal_step (src : ByteArray) (cap : Nat) (a : Abstract.State) (token len : Nat)
    (hp : a.phase = .literalCopy token len) (hi : a.pos+len < src.size)
    (hc : a.out.size+len ≤ cap) :
    Abstract.step src cap a = literalState src a token len := by
  have hs : (src.extract a.pos (a.pos+len)).size = len := by
    simp [ByteArray.size_extract, Nat.min_eq_left (by omega : a.pos+len ≤ src.size),
      Nat.min_eq_left (by omega : a.pos ≤ src.size)]
  simp [Abstract.step, hp, hs, literalState, Nat.not_lt_of_ge (Nat.le_of_lt hi), Nat.ne_of_lt hi,
    Nat.not_lt_of_ge hc]

theorem offset_step (src : ByteArray) (cap : Nat) (a : Abstract.State) (token : Nat)
    (hp : a.phase = .offset token) (hi : a.pos+1 < src.size) :
    Abstract.step src cap a = offsetState src a token := by
  simp [Abstract.step, hp, hi, offsetState, offsetValue,
    getElem!_pos src a.pos (by omega), getElem!_pos src (a.pos+1) hi]

theorem short_step (src : ByteArray) (cap : Nat) (a : Abstract.State) (off token : Nat)
    (hp : a.phase = .matchLength off (token%16)) (ht : token%16 < 15)
    (hc : token%16+4 ≤ cap) : Abstract.step src cap a = shortState a off token := by
  simp [Abstract.step, hp, Lz4Spec.readLength, Nat.not_lt_of_ge hc,
    Nat.ne_of_lt ht, shortState]

theorem match_step (src : ByteArray) (cap : Nat) (a : Abstract.State) (off len : Nat)
    (hp : a.phase = .matchCopy off len) (ho : 0 < off) (hh : off ≤ a.out.size)
    (hc : a.out.size+len ≤ cap) : Abstract.step src cap a = matchedState a off len := by
  simp [Abstract.step, hp, Nat.ne_of_gt ho, Nat.not_lt_of_ge hh,
    Nat.not_lt_of_ge hc, matchedState]

end Lz4W.Paths.S
