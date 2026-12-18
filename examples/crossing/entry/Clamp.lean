-- @ref LLP 0049.019.004#connect-the-portable-loop
-- The K loop decrements to the ceiling, the Arm64 body uses CSEL.
import Bridge
open Laser.Portable Laser.Dispatch ArmBlock
namespace Clamp

def loopAt := resume (program.drop 1)

theorem decrements (mem : Memory) (s : Locals) (a b n : Nat)
    (input : s 0 = some (.scalar a)) (limit : s 1 = some (.scalar b))
    (current : s 2 = some (.scalar n)) (bound : n ≤ a) :
    run mem (2*n+2) s loopAt = .value (min n b) := by
  induction n generalizing s with
  | zero =>
    simp [loopAt,resume,program,primary,run,tick,Test.eval,Expr.eval,Cmp.apply,limit,current]
  | succ n ih =>
    by_cases more : n+1 > b
    · have h := ih (put s 2 (.scalar n)) input limit rfl (by omega)
      rw [show min (n+1) b = min n b by omega, ← h]
      rw [show 2*(n+1)+2 = (2*n+2)+2 by omega]
      conv =>
        lhs
        rw [run]
        simp [loopAt,resume,program,primary,tick,Test.eval,Expr.eval,Cmp.apply,current,limit,more,input,bound]
        rw [run]
        simp [tick,Expr.eval,Math.apply,current,checked]
      rfl
    · rw [Nat.min_eq_left (by omega)]
      simp [loopAt,resume,program,primary,run,tick,Test.eval,Expr.eval,Cmp.apply,more,limit,current]

theorem source (e : Env) (s : State) :
    runSource e s (2*W (s.r 0)+3) = .value (min (W (s.r 0)) (W (s.r 1))) := by
  let start := initial s.r params 0
  have proof := decrements e.read (put start 2 (.scalar (W (s.r 0)))) (W (s.r 0))
    (W (s.r 1)) (W (s.r 0)) rfl rfl rfl (Nat.le_refl _)
  unfold runSource
  rw [run]
  simp [program,primary,tick,Expr.eval,initial,params]
  exact proof

def body : List Action :=
  [.cmp 0 (.lsl 1 0),.select false 0 0 1 .ls,.store 0 2 (.plus 0),.mov 0 0]

theorem agreement (e : Env) (s : State) (empty : s.result = none)
    (slot : s.r 2 = e.output) (fits : e.output+4 ≤ 18446744073709551616) :
    Agrees e s 4 (2*W (s.r 0)+3) (min (W (s.r 0)) (W (s.r 1))) := by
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
