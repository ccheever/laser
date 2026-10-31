import Lz4W.Paths.TTransfer

/-! [inferred] Match-only abstract transitions used by T's frozen-cut proof.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — retain the remaining answer.
-/
namespace Lz4W.Paths.T
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

def afterMatch (a : Abstract.State) (off len : Nat) : Abstract.State :=
  {a with
    out := a.out ++ Lz4Spec.matchBytes a.out off len
    lastMatch := some a.out.size
    phase := .token}

theorem match_step (src : ByteArray) (cap : Nat) (a : Abstract.State) (off len : Nat)
    (ha : a.phase = .matchCopy off len) (ho : 0 < off) (hh : off ≤ a.out.size)
    (hc : a.out.size+len ≤ cap) : Abstract.step src cap a = afterMatch a off len := by
  have valid : ¬(off = 0 ∨ off > a.out.size ∨ a.out.size+len > cap) := by omega
  simp only [Abstract.step,ha,valid,ite_false,afterMatch]

theorem resume_after_match (src : ByteArray) (cap : Nat) (a : Abstract.State) (off len : Nat)
    (ha : a.phase = .matchCopy off len) (ho : 0 < off) (hh : off ≤ a.out.size)
    (hc : a.out.size+len ≤ cap) :
    Abstract.resume src cap a = Abstract.resume src cap (afterMatch a off len) := by
  have valid : ¬(off = 0 ∨ off > a.out.size ∨ a.out.size+len > cap) := by omega
  simp only [Abstract.resume,Abstract.walk,ha,Abstract.step,valid,ite_false,afterMatch]

theorem resume_match_over (src : ByteArray) (cap : Nat) (a : Abstract.State) (off len : Nat)
    (ha : a.phase = .matchCopy off len) (hover : cap < a.out.size+len) :
    Abstract.resume src cap a = none := by
  have invalid : off = 0 ∨ off > a.out.size ∨ a.out.size+len > cap := by omega
  simp only [Abstract.resume,Abstract.walk,ha,Abstract.step,invalid,ite_true]
  rfl

theorem resume_token_at_end (src : ByteArray) (cap : Nat) (a : Abstract.State)
    (ha : a.phase = .token) (he : a.pos = src.size) : Abstract.resume src cap a = none := by
  simp only [Abstract.resume,Abstract.walk,ha]
  rw [Abstract.loop_eq,Lz4Spec.sequences]
  simp only [Lz4Spec.sequence,he,Nat.lt_irrefl,↓reduceDIte,bind,Option.bind]

theorem resume_refused (src : ByteArray) (cap : Nat) (a : Abstract.State)
    (ha : a.phase = .refuse) : Abstract.resume src cap a = none := by
  simp only [Abstract.resume,Abstract.walk,ha]
  rfl

theorem step_refuse_at_end (src : ByteArray) (cap : Nat) (a : Abstract.State)
    (ha : a.phase = .token) (he : a.pos = src.size) :
    Abstract.step src cap a = {a with phase := .refuse} := by
  simp only [Abstract.step,ha,he,Nat.lt_irrefl,↓reduceDIte]

#print axioms match_step
#print axioms resume_after_match
#print axioms resume_match_over
#print axioms resume_token_at_end
#print axioms resume_refused
#print axioms step_refuse_at_end
end Lz4W.Paths.T
