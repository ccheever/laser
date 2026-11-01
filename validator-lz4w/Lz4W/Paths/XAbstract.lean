import Lz4W.Paths.XSemantic

/-! [observed] Remaining-capacity parser refusals advance the same abstract state.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — early refusal preserves the strict answer.
-/
namespace Lz4W.Paths.X
open Validator Arm64 Split
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000

theorem advance_step (src : ByteArray) (cap : Nat) (a b : Abstract.State)
    (h : Abstract.step src cap a = b) (hd : 0 < Machine.phaseRank a.phase) :
    Abstract.Steps src cap a b ∧ Abstract.resume src cap b = Abstract.resume src cap a := by
  refine ⟨.cons a b b h (.refl b), ?_⟩
  rw [← h]
  exact Machine.resume_phase_step src cap a hd

structure RefusedAdvance (src : ByteArray) (cap : Nat) (a b : Abstract.State) : Prop where
  phase : b.phase = .refuse
  position : b.pos ≤ src.size
  out : b.out = a.out
  last : b.lastMatch = a.lastMatch
  steps : Abstract.Steps src cap a b
  answer : Abstract.resume src cap b = Abstract.resume src cap a

/-- [observed] A parsed saturated literal length is at least fifteen. -/
theorem literal_length_success (src : ByteArray) (cap rem pos len next token : Nat)
    (ht : token/16 = 15) (he : Lz4Spec.extension src rem pos 15 = some (len,next))
    (hb : rem ≤ cap) :
    Lz4Spec.readLength src cap (token/16) 0 pos = some (len,next) := by
  have bounds := Lz4Spec.extension_bounds src rem pos 15 len next he
  have hbig := extension_relimit src rem cap pos 15 len next he (by omega)
  simp [Lz4Spec.readLength, ht, show ¬15 > cap by omega, hbig]

theorem match_length_success (src : ByteArray) (cap rem pos len next : Nat)
    (he : Lz4Spec.extension src rem pos 19 = some (len,next)) (hb : rem ≤ cap) :
    Lz4Spec.readLength src cap 15 4 pos = some (len,next) := by
  have bounds := Lz4Spec.extension_bounds src rem pos 19 len next he
  have hbig := extension_relimit src rem cap pos 19 len next he (by omega)
  simp [Lz4Spec.readLength, show ¬19 > cap by omega, hbig]

theorem literal_refused (src : ByteArray) (cap : Nat) (a : Abstract.State) (token : Nat)
    (hphase : a.phase = .literalLength token) (ht : token/16 = 15)
    (hp : a.pos ≤ src.size)
    (hn : Lz4Spec.extension src (cap-a.out.size) a.pos 15 = none) :
    ∃ b, RefusedAdvance src cap a b := by
  have hd : 0 < Machine.phaseRank a.phase := by simp [hphase, Machine.phaseRank]
  cases he : Lz4Spec.readLength src cap (token/16) 0 a.pos with
  | none =>
    let b : Abstract.State := {a with phase := .refuse}
    have hab : Abstract.step src cap a = b := by simp [Abstract.step, hphase, he, b]
    obtain ⟨hs, hr⟩ := advance_step src cap a b hab hd
    exact ⟨b, rfl, hp, rfl, rfl, hs, hr⟩
  | some pair =>
    obtain ⟨len, next⟩ := pair
    have bounds := Lz4Spec.readLength_bounds src cap (token/16) 0 a.pos len next he
    have hext : Lz4Spec.extension src cap a.pos 15 = some (len,next) := by
      have hc : ¬15 > cap := by omega
      simpa [Lz4Spec.readLength, ht, hc] using he
    have over : cap-a.out.size < len := by
      by_cases hb : cap-a.out.size < len
      · exact hb
      · have bad := extension_relimit src cap (cap-a.out.size) a.pos 15 len next hext (by omega)
        rw [hn] at bad
        cases bad
    let mid : Abstract.State := {a with pos := next, phase := .literalCopy token len}
    let b : Abstract.State := {a with pos := next, phase := .refuse}
    have ham : Abstract.step src cap a = mid := by simp [Abstract.step, hphase, he, mid]
    have hmb : Abstract.step src cap mid = b := by
      by_cases past : next+len > src.size
      · simp [Abstract.step, mid, b, past]
      · have hs : (src.extract next (next+len)).size = len := by
          rw [ByteArray.size_extract, Nat.min_eq_left (show next+len ≤ src.size by omega)]
          omega
        simp [Abstract.step, mid, b, past, hs, show a.out.size + len > cap by omega]
    obtain ⟨hsm, hrm⟩ := advance_step src cap a mid ham hd
    obtain ⟨hsb, hrb⟩ := advance_step src cap mid b hmb (by simp [mid, Machine.phaseRank])
    exact ⟨b, rfl, by simp [b]; omega, rfl, rfl,
      steps_trans src cap a mid b hsm hsb, hrb.trans hrm⟩

theorem match_refused (src : ByteArray) (cap : Nat) (a : Abstract.State) (off : Nat)
    (hphase : a.phase = .matchLength off 15) (hp : a.pos ≤ src.size)
    (hn : Lz4Spec.extension src (cap-a.out.size) a.pos 19 = none) :
    ∃ b, RefusedAdvance src cap a b := by
  have hd : 0 < Machine.phaseRank a.phase := by simp [hphase, Machine.phaseRank]
  cases he : Lz4Spec.readLength src cap 15 4 a.pos with
  | none =>
    let b : Abstract.State := {a with phase := .refuse}
    have hab : Abstract.step src cap a = b := by simp [Abstract.step, hphase, he, b]
    obtain ⟨hs, hr⟩ := advance_step src cap a b hab hd
    exact ⟨b, rfl, hp, rfl, rfl, hs, hr⟩
  | some pair =>
    obtain ⟨len, next⟩ := pair
    have bounds := Lz4Spec.readLength_bounds src cap 15 4 a.pos len next he
    have hext : Lz4Spec.extension src cap a.pos 19 = some (len,next) := by
      have hc : ¬19 > cap := by omega
      simpa [Lz4Spec.readLength, hc] using he
    have over : cap-a.out.size < len := by
      by_cases hb : cap-a.out.size < len
      · exact hb
      · have bad := extension_relimit src cap (cap-a.out.size) a.pos 19 len next hext (by omega)
        rw [hn] at bad
        cases bad
    let mid : Abstract.State := {a with pos := next, phase := .matchCopy off len}
    let b : Abstract.State := {a with pos := next, phase := .refuse}
    have ham : Abstract.step src cap a = mid := by simp [Abstract.step, hphase, he, mid]
    have hmb : Abstract.step src cap mid = b := by
      simp [Abstract.step, mid, b, show a.out.size + len > cap by omega]
    obtain ⟨hsm, hrm⟩ := advance_step src cap a mid ham hd
    obtain ⟨hsb, hrb⟩ := advance_step src cap mid b hmb (by simp [mid, Machine.phaseRank])
    exact ⟨b, rfl, by simp [b]; omega, rfl, rfl,
      steps_trans src cap a mid b hsm hsb, hrb.trans hrm⟩

end Lz4W.Paths.X
