-- @ref LLP 0049.019.004#connect-the-portable-loop
-- The K loop decrements to the ceiling, the Arm64 body uses CSEL.
import Bridge
-- @ref LLP 0049.019.004#name-facts-in-the-source
import Path
open ArmBlock.Path
open Laser.Portable Laser.Dispatch ArmBlock
namespace Clamp

def anchor := primary.atLoop (.guard "n")
def loopAt := resume anchor
def pre := headSteps primary anchor
def stride := (bodyOf anchor).length + 1
def budget (a : Nat) := stride*a+2+pre

structure At (s : Locals) (a b n : Nat) : Prop where
  value : s (primary.slot "value") = some (.scalar a)
  limit : s (primary.slot "limit") = some (.scalar b)
  counter : s (primary.slot "n") = some (.scalar n)

theorem decrements (mem : Memory) (s : Locals) (a b n : Nat)
    (atLoop : At s a b n) (bound : n ≤ a) :
    run mem (stride*n+2) s loopAt = .value (min n b) := by
  induction n generalizing s with
  | zero =>
    obtain ⟨_,limit,current⟩ := atLoop
    resolve_slots [limit current]
    conv in loopAt => cbv
    simp [run,tick,Test.eval,Expr.eval,Cmp.apply,limit,current]
  | succ n ih =>
    obtain ⟨input,limit,current⟩ := atLoop
    resolve_slots [input limit current]
    by_cases more : n+1 > b
    · have step : ∃ t, walk mem stride s loopAt = some ([],t,loopAt) ∧ At t a b n := by
        conv in stride => cbv
        conv in (occs := *) loopAt => cbv
        simp [walk,tick,Test.eval,Expr.eval,Cmp.apply,Math.apply,checked,current,limit,more,input,bound]
        exact ⟨input,limit,rfl⟩
      obtain ⟨t,h,post⟩ := step
      rw [show min (n+1) b = min n b by omega,Nat.mul_succ,Nat.add_right_comm,transfer h]
      exact ih t post (by omega)
    · have stop : run mem 2 s loopAt = .value (n+1) := by
        conv in loopAt => cbv
        simp [run,tick,Test.eval,Expr.eval,Cmp.apply,more,limit,current]
      rw [Nat.min_eq_left (by omega),Nat.add_comm,stable (by rw [stop]; rfl),stop]

theorem source (e : Env) (s : State) :
    runSource e s (budget (W (s.r 0))) = .value (min (W (s.r 0)) (W (s.r 1))) := by
  have entry : ∃ t, walk e.read pre (initial s.r params 0) program = some ([],t,anchor) ∧
      At t (W (s.r 0)) (W (s.r 1)) (W (s.r 0)) := by
    conv in pre => cbv
    conv in anchor => cbv
    simp [walk,program,primary,tick,Expr.eval,initial,params]
    exact ⟨rfl,rfl,rfl⟩
  obtain ⟨t,h,atT⟩ := entry
  rw [runSource,budget,transfer h,prependWrites,applyWrites,← resume_run]
  exact decrements _ _ _ _ _ atT (Nat.le_refl _)

-- @ref LLP 0049.019.004#carry-a-proof-across-schedules
theorem readOnly {ws e pc s w k t} (r : Edit.Runs ws e pc s w k t) (empty : w = []) :
    Runs ws e pc s k t := by
  induction r with
  | same => exact .same
  | plain f h _ ih => exact .step f h (ih empty)
  | store | storeW | storePost => contradiction

def retPC := exactlyOne (returns words)

def outcome (x : Nat) (exit : Exit) (t : State) (w : Writes) :=
  exit = .ret retPC ∧ t.r 0 = 0 ∧ t.result = some x ∧ w = []

theorem agreement (e : Env) (s : State) (empty : s.result = none)
    (slot : s.r 2 = e.output) (fits : e.output+4 ≤ 18446744073709551616) :
    Agrees e s retPC (budget (W (s.r 0))) (min (W (s.r 0)) (W (s.r 1))) := by
  refine connect empty slot (source e s) ?_
  have path : Reaches words [] e 0 s (outcome (min (W (s.r 0)) (W (s.r 1)))) := by
    have out : X e.output = e.output := Nat.mod_eq_of_lt (by omega)
    have ls (a b : Nat) : (compare32 a b).test .ls = decide (a ≤ b) := by
      apply Bool.eq_iff_iff.mpr; simp [Flags.test,compare32]; omega
    linked_path
    by_cases le : W (s.r 0) ≤ W (s.r 1) <;> run_path
    · simp [outcome]
      rfl
    · simp [outcome,Nat.min_eq_right (Nat.le_of_not_ge le)]
      rfl
  obtain ⟨exit,t,w,fetched,r,ret,status,result,clean⟩ := path
  subst exit
  exact ⟨t,readOnly r clean,fetched,status,result⟩
#print axioms agreement

-- The scalar model above also works for abstract addresses. A caller
-- needs a live word slot disjoint from the linked procedure.
abbrev ImageFits (origin : Nat) :=
  origin%32 = 0 ∧ origin+4*words.length ≤ 18446744073709551616

-- The slot at 0 passes the linear separation test, but RET would wrap to 0.
example : 0+4 ≤ 18446744073709551600 ∧
    18446744073709551600 + 4*words.length > 18446744073709551616 ∧
    ¬ImageFits 18446744073709551600 := by decide +kernel
example : ¬ImageFits 4 := by decide +kernel
example : ¬ImageFits 18446744073709551616 := by decide +kernel

theorem placed (e : Env) (s : State) (empty : s.result = none)
    (slot : s.r 2 = e.output) (align : e.output%4 = 0)
    (fits : e.output+4 ≤ 18446744073709551616)
    (image : ImageFits e.origin)
    (apart : e.origin+4*words.length ≤ e.output ∨ e.output+4 ≤ e.origin) :
    Agrees e s retPC (budget (W (s.r 0))) (min (W (s.r 0)) (W (s.r 1))) ∧
    ImageFits e.origin ∧ Edit.Slot e [] ∧
    ∀ q, e.origin ≤ q → q < e.origin+4*words.length →
      update e.read e.output (min (W (s.r 0)) (W (s.r 1))) q = e.read q := by
  refine ⟨agreement e s empty slot fits,image,⟨align,fits,by simp⟩,?_⟩
  intro q lo hi
  exact ite_eq_right (by omega)
#print axioms placed
end Clamp
