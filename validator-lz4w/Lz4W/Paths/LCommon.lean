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

def execute : List Nat → State → State
  | [], s => s
  | j::js, s => execute js (exec (word j) s)

def Follows (c : Context) : List Nat → State → Prop
  | [], _ => True
  | j::js, s => j < 250 ∧ s.pc = pc c j ∧ AccessSafe c.args (word j) s ∧
      Follows c js (exec (word j) s)

theorem follows_segment (c : Context) (js : List Nat) (s : State)
    (hp : Placed c.base s.mem) (h : Follows c js s) :
    Segment c s (execute js s) js.length := by
  induction js generalizing s with
  | nil => exact segment_refl c s
  | cons j js ih =>
    obtain ⟨hj, hpc, ha, hrest⟩ := h
    have hs := segment_step_at c s hp j (word j) (word_at j hj) hpc ha
    have hp' := placed_of_frame c.contract.imageNoWrap
      c.contract.outputImageDisjoint hp hs.frame
    have ht := ih (exec (word j) s) hp' hrest
    simpa [execute, Nat.add_comm] using segment_trans c s _ _ 1 js.length hs ht

@[simp] theorem execute_append (xs ys : List Nat) (s : State) :
    execute (xs ++ ys) s = execute ys (execute xs s) := by
  induction xs generalizing s <;> simp_all [execute]

theorem follows_append (c : Context) (xs ys : List Nat) (s : State) :
    Follows c (xs ++ ys) s ↔ Follows c xs s ∧ Follows c ys (execute xs s) := by
  induction xs generalizing s <;> simp_all [Follows, execute, and_assoc]

def phaseRank : Abstract.Phase → Nat
  | .literalLength .. => 5
  | .literalCopy .. => 4
  | .offset .. => 3
  | .matchLength .. => 2
  | .matchCopy .. | .endCheck .. => 1
  | _ => 0

theorem phaseRank_step (src : ByteArray) (cap : Nat) (s : Abstract.State)
    (h : 0 < phaseRank s.phase) :
    phaseRank (Abstract.step src cap s).phase < phaseRank s.phase := by
  cases hp : s.phase with
  | token | accept | refuse => simp [hp, phaseRank] at h
  | literalLength token =>
    cases hr : Lz4Spec.readLength src cap (token / 16) 0 s.pos with
    | none => simp [Abstract.step, hp, hr, phaseRank]
    | some pair => cases pair; simp [Abstract.step, hp, hr, phaseRank]
  | matchLength off nibble =>
    cases hr : Lz4Spec.readLength src cap nibble 4 s.pos with
    | none => simp [Abstract.step, hp, hr, phaseRank]
    | some pair => cases pair; simp [Abstract.step, hp, hr, phaseRank]
  | literalCopy token len =>
    by_cases hin : s.pos + len > src.size
    · simp only [Abstract.step, hp, hin, ↓reduceIte, phaseRank, Nat.reduceLT]
    · by_cases hout : s.out.size + (src.extract s.pos (s.pos+len)).size > cap
      · simp only [Abstract.step, hp, hin, hout, ↓reduceIte, phaseRank, Nat.reduceLT]
      · simp only [Abstract.step, hp, if_neg hin, if_neg hout]
        split <;> simp only [phaseRank, hp, Nat.reduceLT]
  | offset token =>
    by_cases hin : s.pos + 1 < src.size <;> simp [Abstract.step, hp, hin, phaseRank]
  | matchCopy off len =>
    by_cases bad : off = 0 ∨ off > s.out.size ∨ s.out.size + len > cap <;>
      simp [Abstract.step, hp, bad, phaseRank]
  | endCheck lit =>
    by_cases he : (s.pos = src.size && Lz4Spec.ending s.lastMatch lit s.out.size) = true <;>
      simp [Abstract.step, hp, he, phaseRank]

theorem walk_stable (src : ByteArray) (cap : Nat) (s : Abstract.State) (fuel : Nat)
    (hf : phaseRank s.phase ≤ fuel) :
    Abstract.walk src cap (fuel+1) s = Abstract.walk src cap fuel s := by
  induction fuel generalizing s with
  | zero =>
    cases hp : s.phase <;> simp_all [phaseRank, Abstract.walk]
  | succ fuel ih =>
    cases hp : s.phase <;> simp only [Abstract.walk, hp]
    all_goals first
      | rfl
      | exact ih _ (by have := phaseRank_step src cap s (by simp [phaseRank, hp]); omega)

theorem resume_literal_step (src : ByteArray) (cap : Nat) (s : Abstract.State)
    (token len : Nat) (hp : s.phase = .literalCopy token len) :
    Abstract.resume src cap (Abstract.step src cap s) = Abstract.resume src cap s := by
  unfold Abstract.resume
  rw [show Abstract.walk src cap 6 s = Abstract.walk src cap 5 (Abstract.step src cap s) by
    simp only [Abstract.walk, hp]]
  rw [walk_stable src cap (Abstract.step src cap s) 5 (by
    cases he : (Abstract.step src cap s).phase <;> simp [phaseRank])]

theorem literal_route_cut (c : Context) (cut : Cut) (a : Abstract.State) (s : State)
    (hr : route c cut a s = .literalWild ∨ route c cut a s = .literalTail) :
    cut = .literalCopy := by
  cases cut <;> try { simp [route] at hr }
  · rfl
  · cases hp : a.phase <;> simp [route, hp] at hr
    all_goals repeat first | split at hr | (simp_all)

end Lz4W.Paths.L
