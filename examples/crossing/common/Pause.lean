-- @ref LLP 0049.017.014#chunk-contracts
import Route

namespace Pause
open Route

structure Point (σ : Type) where
  pc : Nat
  s : State
  data : σ

variable {σ α : Type}

-- Observe before executing a requested PC or any existing exit. Even
-- when canStop would decline, do not skip an old boundary. On resume
-- the original policy makes its own decision. A read observation or a
-- return is terminal and cannot invent a continuation point.
def before (p : Policy σ α) (cuts : List Nat) : Policy σ (Point σ) where
  fetch := p.fetch
  step := p.step
  call := p.call
  exits := cuts ++ p.exits
  obs s t action := match action with
    | .exit pc => some ⟨pc,s,t⟩
    | .read .. => none
  load8 := p.load8
  load := p.load
  store := p.store
  load64 := p.load64
  store64 := p.store64

-- The same observation persists at every larger probe budget. A
-- failing probe one unit earlier can therefore pin the offset exactly.
def Leads (code : Code) (p : Policy σ α) (bound : Nat)
    (cut : Option (Point σ)) (run : Nat → Option α) (probe : Nat → Option (Point σ)) :=
  ∀ y, cut = some y → ∃ k, k < bound ∧
    (∀ n, run (n+k) = execute code p n y.pc y.s y.data) ∧
    ∀ n, probe (n+1+k) = some y

variable {c : Code} {p : Policy σ α} {n : Nat} {exec : Nat → Option α}
    {cut : Option (Point σ)} {again : Nat → Option (Point σ)}

theorem miss : Leads c p n none exec again := by
  intro y eq;cases eq

theorem earlier (h : Leads c p n cut (fun n => exec (n+1)) (fun n => again (n+1))) :
    Leads c p (n+1) cut exec again := by
  intro y hit
  obtain ⟨k,lt,resume,stable⟩ := h y hit
  exact ⟨k+1,Nat.succ_lt_succ lt,resume,stable⟩

set_option maxHeartbeats 1800000 in
theorem sound (code : Code) (p : Policy σ α) (cuts : List Nat)
    (budget : Nat) (pc : Int) (s : State) (t : σ) :
    Leads code p budget (execute code (before p cuts) budget pc s t)
      (fun fuel => execute code p fuel pc s t)
      (fun fuel => execute code (before p cuts) fuel pc s t) := by
  induction budget generalizing pc s t with
  | zero => exact miss
  | succ n ih =>
    rw [execute]
    by_cases neg : pc < 0
    · rw [ite_eq_left neg]; exact miss
    rw [ite_eq_right neg]
    by_cases stop : (cuts ++ p.exits).contains pc.toNat = true
    · rw [ite_eq_left (by simpa [before] using stop)]
      intro y eq
      change some (Point.mk pc.toNat s t) = some y at eq
      cases eq
      refine ⟨0,Nat.zero_lt_succ _,?_,?_⟩
      · intro extra; simp [Int.toNat_of_nonneg (Int.not_lt.mp neg)]
      intro extra
      simp only [execute,neg,ite_false]
      rw [ite_eq_left (by simpa [before] using stop)];rfl
    have old : p.exits.contains pc.toNat = false := by
      simp at stop
      simpa using stop.2
    rw [ite_eq_right (by simpa [before] using stop)]
    apply earlier
    simp only [before,execute,neg,ite_false,old,Bool.false_and,Bool.false_eq_true,stop,Bool.and_true]
    generalize (code.lookup pc.toNat).bind (p.fetch pc.toNat) = found
    cases found with
    | none => exact miss
    | some op =>
      cases op <;> try dsimp only [byZero]
      all_goals try exact miss
      all_goals try exact ih _ _ _
      all_goals try simp only [bind,Option.bind]
      all_goals
        repeat' first
          | exact miss
          | exact ih _ _ _
          | split <;> rename_i h <;> try simp only [h,ite_true,ite_false,Bool.false_eq_true]

def Point.run (x : Point σ) (c : Code) (p : Policy σ α) (budget : Nat) :=
  execute c p budget x.pc x.s x.data

-- A temporary observation needs one extra unit of interpreter fuel.
-- At the original budget and above, the client chooses its postcondition
-- (including whether none is allowed). A cut at entry may cost zero
-- actual steps. This result alone cannot establish progress around a loop.
def Meets (c : Code) (p : Policy σ α) (x : Point σ) (budget : Nat)
    (post : Option α → Prop) :=
  ∀ spare, post (x.run c p (spare+budget))

theorem link {x y : Point σ} {fuel rest : Nat} {post : Option α → Prop}
    {stops : List Nat} (hit : x.run c (before p stops) (fuel+1) = some y)
    (tail : Meets c p y rest post) : Meets c p x (fuel+rest) post := by
  intro spare
  obtain ⟨used,limit,eq,_⟩ := sound c p stops (fuel+1) x.pc x.s x.data y hit
  unfold Point.run
  dsimp only at eq
  rw [show spare+(fuel+rest)=spare+(fuel-used)+rest+used by omega,eq]
  exact tail _

end Pause
