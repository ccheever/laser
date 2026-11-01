import Lz4W.Machine.Run

/-! [observed] Checked finite word paths share one execution and Segment composition.
The instruction tables and each slice's per-word obligations remain local.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — compose actual fetched instructions and preserve placement through the capacity frame.
-/
namespace Lz4W.Machine
open Validator Arm64 Split
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

/-- [observed] A finite trace records the fetched index and the access proof at every step. -/
inductive Trace (c : Context) : State → State → Nat → Prop where
  | nil (s) : Trace c s s 0
  | cons (s t u : State) (k j : Nat) (i : Instr)
      (word : Image.instructions[j]? = some i)
      (location : s.pc = pc c j) (access : AccessSafe c.args i s)
      (next : exec i s = t) (rest : Trace c t u k) : Trace c s u (k+1)

theorem Trace.segment {c : Context} {s t : State} {k : Nat}
    (h : Trace c s t k) (image : Placed c.base s.mem) : Segment c s t k := by
  induction h with
  | nil s => exact segment_refl c s
  | cons s t u k j i hi hp ha he hr ih =>
    subst t
    have first := segment_step_at c s image j i hi hp ha
    have nextImage := placed_of_frame c.contract.imageNoWrap
      c.contract.outputImageDisjoint image first.frame
    simpa only [Nat.add_comm] using segment_trans c s (exec i s) u 1 k first (ih nextImage)

def execWords {α : Type} (instruction : α → Instr) : List α → State → State
  | [], s => s
  | j :: js, s => execWords instruction js (exec (instruction j) s)

def WordsSafe {α : Type} (instruction : α → Instr) (guard : α → State → Prop) :
    List α → State → Prop
  | [], _ => True
  | j :: js, s => guard j s ∧ WordsSafe instruction guard js (exec (instruction j) s)

theorem words_trace {α : Type} (instruction : α → Instr) (index : α → Nat)
    (guard : α → State → Prop) (c : Context) (js : List α) (s : State)
    (valid : ∀ j ∈ js, ∀ t, guard j t →
      Image.instructions[index j]? = some (instruction j) ∧
      t.pc = pc c (index j) ∧ AccessSafe c.args (instruction j) t)
    (h : WordsSafe instruction guard js s) :
    Trace c s (execWords instruction js s) js.length := by
  induction js generalizing s with
  | nil => exact .nil s
  | cons j js ih =>
    obtain ⟨hj, ht⟩ := h
    obtain ⟨hi, hp, ha⟩ := valid j (by simp) s hj
    exact .cons s (exec (instruction j) s) _ js.length (index j) (instruction j)
      hi hp ha rfl (ih _ (fun k hk => valid k (by simp [hk])) ht)

theorem words_segment {α : Type} (instruction : α → Instr) (index : α → Nat)
    (guard : α → State → Prop) (c : Context) (js : List α) (s : State)
    (valid : ∀ j ∈ js, ∀ t, guard j t →
      Image.instructions[index j]? = some (instruction j) ∧
      t.pc = pc c (index j) ∧ AccessSafe c.args (instruction j) t)
    (hp : Placed c.base s.mem) (h : WordsSafe instruction guard js s) :
    Segment c s (execWords instruction js s) js.length :=
  (words_trace instruction index guard c js s valid h).segment hp

@[simp] theorem execWords_append {α : Type} (instruction : α → Instr)
    (xs ys : List α) (s : State) :
    execWords instruction (xs ++ ys) s = execWords instruction ys (execWords instruction xs s) := by
  induction xs generalizing s <;> simp_all [execWords]

theorem wordsSafe_append {α : Type} (instruction : α → Instr) (guard : α → State → Prop)
    (xs ys : List α) (s : State) :
    WordsSafe instruction guard (xs ++ ys) s ↔
      WordsSafe instruction guard xs s ∧ WordsSafe instruction guard ys (execWords instruction xs s) := by
  induction xs generalizing s <;> simp_all [WordsSafe, execWords, and_assoc]

end Lz4W.Machine
