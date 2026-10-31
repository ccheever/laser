import Lz4W.Paths.OMachine

/-! [inferred] Offset-phase continuations, including early malformed-offset
refusal before the grammar parses the match extension.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — preserve the frozen strict answer.
-/
namespace Lz4W.Paths.O
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem resume_offset_step (input : ByteArray) (cap : Nat) (a : Abstract.State)
    (token : Nat) (hphase : a.phase = .offset token) :
    Abstract.resume input cap (Abstract.step input cap a) = Abstract.resume input cap a := by
  rcases a with ⟨pos,out,last,phase⟩
  simp only at hphase
  subst phase
  by_cases havail : pos + 1 < input.size
  · cases hl : Lz4Spec.readLength input cap (token % 16) 4 (pos+2) with
    | none => simp only [Abstract.step, havail, Abstract.resume, Abstract.walk, hl, ↓reduceDIte, ↓reduceIte, bind, Option.bind]
    | some pair =>
      rcases pair with ⟨len,p⟩
      by_cases bad : input[pos].toNat + 256 * input[pos+1].toNat = 0 ∨
          input[pos].toNat + 256 * input[pos+1].toNat > out.size ∨ out.size + len > cap
      · simp only [Abstract.step, havail, Abstract.resume, Abstract.walk, hl, bad, ↓reduceDIte, ↓reduceIte, bind, Option.bind]
      · simp only [Abstract.step, havail, Abstract.resume, Abstract.walk, hl, bad, ↓reduceDIte, ↓reduceIte, bind, Option.bind]
  · simp [Abstract.step, Abstract.resume, Abstract.walk, havail]

theorem resume_length_step (input : ByteArray) (cap : Nat) (a : Abstract.State)
    (off nibble : Nat) (hphase : a.phase = .matchLength off nibble) :
    Abstract.resume input cap (Abstract.step input cap a) = Abstract.resume input cap a := by
  rcases a with ⟨pos,out,last,phase⟩
  simp only at hphase
  subst phase
  cases hl : Lz4Spec.readLength input cap nibble 4 pos with
  | none => simp [Abstract.step, Abstract.resume, Abstract.walk, hl]
  | some pair =>
    rcases pair with ⟨len,p⟩
    by_cases bad : off = 0 ∨ off > out.size ∨ out.size + len > cap
    · simp [Abstract.step, Abstract.resume, Abstract.walk, hl, bad]
    · simp [Abstract.step, Abstract.resume, Abstract.walk, hl, bad]

theorem resume_offset_missing (input : ByteArray) (cap : Nat) (a : Abstract.State)
    (token : Nat) (hphase : a.phase = .offset token) (h : ¬ a.pos + 1 < input.size) :
    Abstract.resume input cap a = none := by
  simp [Abstract.resume, Abstract.walk, Abstract.step, hphase, h]

theorem resume_offset_invalid (input : ByteArray) (cap : Nat) (a : Abstract.State)
    (token : Nat) (hphase : a.phase = .offset token) (h : a.pos + 1 < input.size)
    (bad : input[a.pos].toNat + 256 * input[a.pos+1].toNat = 0 ∨
      a.out.size < input[a.pos].toNat + 256 * input[a.pos+1].toNat) :
    Abstract.resume input cap a = none := by
  cases hl : Lz4Spec.readLength input cap (token % 16) 4 (a.pos+2) with
  | none => simp [Abstract.resume, Abstract.walk, hphase, Abstract.step, h, hl]
  | some pair =>
    rcases pair with ⟨len,p⟩
    have hb : input[a.pos].toNat + 256 * input[a.pos+1].toNat = 0 ∨
        input[a.pos].toNat + 256 * input[a.pos+1].toNat > a.out.size ∨
        a.out.size + len > cap := by omega
    simp only [Abstract.resume, Abstract.walk, hphase, Abstract.step, h, hl, hb, ↓reduceDIte, ↓reduceIte, bind, Option.bind]

theorem resume_offset_length_over (input : ByteArray) (cap : Nat) (a : Abstract.State)
    (token : Nat) (hphase : a.phase = .offset token) (h : a.pos + 1 < input.size)
    (over : cap < token % 16 + 4) : Abstract.resume input cap a = none := by
  simp [Abstract.resume, Abstract.walk, Abstract.step, hphase, h,
    Lz4Spec.readLength, over]

/-- [observed] A direct exit needs the remaining answer to be none; it does
not require the machine to perform the grammar's postponed extension reads. -/
theorem exit_after_refusal (c : Context) (why : Refusal) (cut : Cut) (a : Abstract.State)
    (s t : State) (k : Nat) (h : LoopInv c cut a s) (seg : Segment c s t k)
    (hp : t.pc = pc c 234) (hm : t.mem = s.mem) (hnone : c.answer = none)
    (budget : k + 2 ≤ credit c cut a) : PathResult c cut a s := by
  let b : Abstract.State := {a with phase := .refuse}
  have hb : LoopInv c (.refused why) b t := {
    limits := h.limits
    position := h.position
    capacity := h.capacity
    lastBound := h.lastBound
    location := hp
    phase := trivial
    guards := trivial
    scalars := trivial
    phaseRegs := trivial
    source := by simpa [hm] using h.source
    historyBytes := by simpa [b, hm] using h.historyBytes
    image := by simpa [hm] using h.image
    frame := frame_trans h.frame seg.frame
    abi := abi_trans h.abi seg.abi
    answer := by simp [b, Abstract.resume, Abstract.walk, hnone] }
  obtain ⟨u,hu⟩ := refusal_exit_at c why b t hb
  exact Or.inr ⟨u,k+2,budget,exit_prepend c s t u k 2 seg hu⟩

end Lz4W.Paths.O
