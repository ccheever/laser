import Question
import Config

-- @ref LLP 0049.017.008#revision — decode all words before using
-- the loop proof. All pointer offsets in this model count u32 words.
open Laser.Edit Laser.Edit.Prefix
namespace Resume
set_option maxRecDepth 4096

theorem decoded : Arm.decode Direct.trial.words = some code.ops := by decide +kernel
theorem update (v : Views) (i n : Nat) (z : Arm.State)
    (base : z.regs S = .ptr 0 i) (out : z.regs D = .ptr 1 i)
    (cnt : z.regs C = .num (n+1))
    (inside : i < (v 0).len) (space : i < (v 1).len)
    (nz : (z.heap ((v 0).base+i)).toNat ≠ 0) :
    ∃ t : Arm.State, t.regs S = .ptr 0 (i+1) ∧ t.regs D = .ptr 1 (i+1) ∧
      t.regs C = .num n ∧
      t.heap = write z.heap ((v 1).base+i) (op (z.heap ((v 0).base+i))) ∧
      ∀ fuel, Arm.run code v (fuel+after+2) 2 z =
        Arm.run code v fuel (if n = 0 then done else 2) t := by
  let w := z.heap ((v 0).base+i)
  let a := ((z.set X (.num (result w))).set S (.ptr 0 (i+1))).set D (.ptr 1 (i+1))
  let t : Arm.State := {a.set C (.num n) with zero := some (n == 0), heap := write z.heap ((v 1).base+i) (op w)}
  refine ⟨t,rfl,rfl,rfl,rfl,fun fuel => ?_⟩
  have value := arithmetic w
  unfold w result at value
  unfold S at base
  unfold D at out
  unfold C at cnt
  simp [guard,code,done,Arm.run,Arm.step,base,out,cnt,Arm.State.set,inside,space,nz,
    Arm.Gpr.w,Arm.Gpr.x,t,a,w,result,value,S,D,C,X] <;>
    (congr 2
     funext j
     by_cases eq : j = X
     · subst j
       rfl
     · unfold X at eq
       simp [eq])


theorem runArm (v : Views) (cap : (v 0).len ≤ (v 1).len)
    (small : (v 0).len < limit) (n i : Nat) (hi : i+n = (v 0).len)
    (z : Arm.State) (base : z.regs S = .ptr 0 i) (out : z.regs D = .ptr 1 i)
    (cnt : z.regs C = .num n) :
    ∃ fuel, Arm.run code v fuel (if n = 0 then done else 2) z =
      some (walk (action op) n ((v 0).base+i) ((v 1).base+i) z.heap) := by
  induction n generalizing i z with
  | zero =>
    refine ⟨1,?_⟩
    unfold C at cnt
    simp [walk,Arm.run,code,done,C,cnt,Arm.Gpr.w]
  | succ n ih =>
    have inside : i < (v 0).len := by omega
    have space : i < (v 1).len := by omega
    by_cases zero : (z.heap ((v 0).base+i)).toNat = 0
    · refine ⟨3,?_⟩
      have bound : (n+1)%limit = n+1 := Nat.mod_eq_of_lt (by omega)
      unfold S at base
      unfold C at cnt
      simp [code,done,Arm.run,Arm.step,base,cnt,Arm.State.set,inside,zero,
        Arm.Gpr.w,Arm.Gpr.x,S,C,X,walk,action,bound]
    · obtain ⟨t,bs,ds,cs,ht,step⟩ := update v i n z base out cnt inside space zero
      obtain ⟨f,hf⟩ := ih (i+1) (by omega) t bs ds cs
      refine ⟨f+after+2,?_⟩
      rw [ite_eq_right (Nat.succ_ne_zero _), step,hf,ht,walk,action,ite_eq_right zero]
      rfl

theorem runEntry (a : Input) (q : Nat → Arm.Q) (cap : (a.views 0).len ≤ (a.views 1).len)
    (small : (a.views 0).len < limit) :
    ∃ fuel, Arm.run code a.views fuel 0 (Arm.start Direct.trial.entry a q) =
      some (walk (action op) (a.views 0).len (a.views 0).base (a.views 1).base a.heap) := by
  let z := (Arm.start Direct.trial.entry a q).set C (.num (a.views 0).len)
  obtain ⟨f,hf⟩ := runArm a.views cap small _ 0 (Nat.zero_add _) z rfl rfl rfl
  refine ⟨f+2,?_⟩
  simpa [code,done,Arm.run,Arm.step,Arm.Gpr.w,Arm.Gpr.x,z,Arm.start,
    Direct.trial,Arm.State.set,S,D,C,X] using hf
end Resume
