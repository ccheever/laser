import Lz4W.Paths.LTransfer

/-! [inferred] Local execution and abstract-continuation helpers for slice L.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — compose the literal words.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def word (j : Nat) : Instr := Image.instructions[j]?.getD (.branchReg 30 true)

theorem word_at (j : Nat) (hj : j < 250) : Image.instructions[j]? = some (word j) := by
  have hb : j < Image.instructions.length := by simpa [Image.size_instructions] using hj
  simp [word, List.getElem?_eq_getElem hb]

abbrev execute := Machine.execWords word

abbrev Follows (c : Context) :=
  Machine.WordsSafe word (fun j s => j < 250 ∧ s.pc = pc c j ∧ AccessSafe c.args (word j) s)

theorem follows_segment (c : Context) (js : List Nat) (s : State)
    (hp : Placed c.base s.mem) (h : Follows c js s) :
    Segment c s (execute js s) js.length :=
  Machine.words_segment word id _ c js s
    (fun j _ _ hj => ⟨word_at j hj.1, hj.2.1, hj.2.2⟩) hp h

theorem follows_append (c : Context) (xs ys : List Nat) (s : State) :
    Follows c (xs ++ ys) s ↔ Follows c xs s ∧ Follows c ys (execute xs s) :=
  Machine.wordsSafe_append word _ xs ys s

theorem resume_literal_step (src : ByteArray) (cap : Nat) (s : Abstract.State)
    (token len : Nat) (hp : s.phase = .literalCopy token len) :
    Abstract.resume src cap (Abstract.step src cap s) = Abstract.resume src cap s :=
  resume_phase_step src cap s (by simp [hp, phaseRank])

theorem literal_route_cut (c : Context) (cut : Cut) (a : Abstract.State) (s : State)
    (hr : route c cut a s = .literalWild ∨ route c cut a s = .literalTail) :
    cut = .literalCopy := by
  cases cut <;> try { simp [route] at hr }
  · rfl
  · cases hp : a.phase <;> simp [route, hp] at hr
    all_goals repeat first | split at hr | (simp_all)

end Lz4W.Paths.L
