-- @ref LLP 0049.019.004#connect-the-portable-loop
-- The K loop decrements to the ceiling, the Arm64 body uses CSEL.
import Bridge
-- @ref LLP 0049.019.004#name-facts-in-the-source
import Names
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

def body : List Action :=
  [.cmp 0 (.lsl 1 0),.select false 0 0 1 .ls,.store 0 2 (.plus 0),.mov 0 0]

theorem agreement (e : Env) (s : State) (empty : s.result = none)
    (slot : s.r 2 = e.output) (fits : e.output+4 ≤ 18446744073709551616) :
    Agrees e s 4 (budget (W (s.r 0))) (min (W (s.r 0)) (W (s.r 1))) := by
  refine connect empty slot (source e s) ?_
  have code : matchesAt words 0 body = true := by decide +kernel
  have out : X e.output = e.output := Nat.mod_eq_of_lt (by omega)
  have ls (a b : Nat) : (compare32 a b).test .ls = decide (a ≤ b) := by
    apply Bool.eq_iff_iff.mpr; simp [Flags.test,compare32]; omega
  let t := (s.flags (compare32 (W (s.r 0)) (W (s.r 1)))).set 0 (min (W (s.r 0)) (W (s.r 1)))
  have done : segment e 0 s body =
      some ({t with result := some (min (W (s.r 0)) (W (s.r 1)))}.set 0 0) := by
    by_cases le : W (s.r 0) ≤ W (s.r 1)
    · rw [Nat.min_eq_left le]
      simp [body,segment,exec,clip,State.set,State.flags,State.low,Operand.get,Addr.get,
        ls,le,empty,slot,out,t,Nat.min_eq_left le,guard,show ∀ n,W (W n)=W n from fun n => Nat.mod_mod _ _]
    · have gt := Nat.le_of_not_ge le
      rw [Nat.min_eq_right gt]
      simp [body,segment,exec,clip,State.set,State.flags,State.low,Operand.get,Addr.get,
        ls,le,empty,slot,out,t,Nat.min_eq_right gt,guard,show ∀ n,W (W n)=W n from fun n => Nat.mod_mod _ _]
  exact ⟨_,compose code done,by decide +kernel,rfl,rfl⟩
#print axioms agreement
end Clamp
