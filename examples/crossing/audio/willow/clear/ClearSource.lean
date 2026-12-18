-- @ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
import Nested
namespace Willow
open Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 1600000

def valid (n : Nat) := n ≠ 0 ∧ n ≤ 65536 ∧ n%32 = 0
instance (n) : Decidable (valid n) := by unfold valid; infer_instance

def output (n : Nat) := if valid n then 0 else 4294967295
def writes (p n : Nat) := if valid n then cells p 0 n else []
def allowance (n : Nat) := 69*(n/32)+5

theorem signature : primary.name = spelling "clear" ∧
    primary.params = [.edit (primary.slot "history")] ∧ primary.wideResult = false := by
  exact ⟨rfl,rfl,rfl⟩

-- k is the current tile. The inner loop's continuation contains
-- the next outer test and its already captured limit.
def outer (n k : Nat) :=
  progress (primary.atLoop (.induction "block")) k (n/32)

def innerCode (stop k : Nat) :=
  let block := primary.root.inside (.induction "block") k stop
  let taken := block.arm "top" true
  taken.atLoop (.induction "i")

def inner (n k j : Nat) := progress (innerCode (n/32) k) j (32*k+32)

def live (p n : Nat) (_ : Nat) (s : Locals) :=
  s (primary.slot "history") = some (.edit p n)

variable {p n k : Nat}

theorem eachWord (k : Nat) (j : Nat) (m : Memory) (s : Locals)
    (hi : j < 32*k+32) (fits : 32*k+32 ≤ n) (a : live p n j s) :
    ∃ t, walk m 2 s (inner n k j) =
      some (cells (p+4*(j*1)) 0 1,t,inner n k (j+1)) ∧ live p n (j+1) t := by
  unfold live at a
  resolve_slots [a]
  unfold inner
  generalize n/32 = stop
  conv in (occs := *) innerCode _ _ => cbv
  simp [progress,walk,tick,cells,a,hi,show j < n by omega,Expr.eval,checked]
  exact a

theorem enter (h : valid n) (m : Memory) (s : Locals)
    (lt : k < n/32) (a : live p n k s) :
    ∃ t, walk m 4 s (outer n k) = some ([],t,inner n k (32*k)) ∧ live p n (32*k) t := by
  have bound := h.2.1
  have top : word (k * 2^5) ||| 31 = 32*k+31 := by
    rw [word,Nat.mod_eq_of_lt (show k*2^5 < 4294967296 by omega),Nat.mul_comm,
      ← Nat.two_pow_add_eq_or_of_lt (i:=5) (by decide : 31 < 2^5)]
  unfold live at a
  resolve_slots [a]
  unfold outer inner
  generalize boundEq : n/32 = stop at *
  conv in primary.atLoop _ => cbv
  conv in innerCode _ _ => cbv
  simp [progress,walk,tick,Expr.eval,Test.eval,Cmp.apply,Math.apply,checked,a,lt,
    top,show 32*k+31 < n by omega,show 32*k+31 ≥ 31 by omega,
    show 32*k+31+1 < 4294967296 by omega]
  exact a

theorem finish (m : Memory) (s : Locals) :
    walk m 1 s (inner n k (32*k+32)) = some ([],s,outer n (k+1)) := by
  unfold outer inner
  generalize boundEq : n/32 = stop at *
  conv in primary.atLoop _ => cbv
  conv in innerCode _ _ => cbv
  simp [progress,walk,tick]


theorem oneTile (h : valid n) (k : Nat) (m : Memory) (s : Locals)
    (lt : k < n/32) (a : live p n k s) :
    ∃ t, walk m 69 s (outer n k) =
      some (cells (p+4*(k*32)) 0 32,t,outer n (k+1)) ∧ live p n (k+1) t := by
  obtain ⟨u,pre,au⟩ := enter h m s lt a
  obtain ⟨t,stores,atT⟩ := tiles (inner n k) (live p n) p 0 1 2 (32*k+32)
    (fun j mem r hj => eachWord k j mem r hj (by omega))
    (32*k) 32 m u (Nat.le_refl _) au
  have all := walk_append (walk_append pre stores) (finish (n:=n) (k:=k) _ _)
  rw [List.nil_append,List.append_nil,Nat.mul_one,Nat.mul_comm 32 k] at all
  exact ⟨t,all,atT⟩

theorem start (h : valid n) (m : Memory) (s : Locals) (a : live p n 0 s) :
    ∃ t, walk m 3 s program = some ([],t,outer n 0) ∧ live p n 0 t := by
  unfold live at a
  resolve_slots [a]
  unfold outer
  conv in primary.atLoop _ => cbv
  obtain ⟨nz,small,rem⟩ := h
  simp [progress,program,primary,walk,tick,Test.eval,Cmp.apply,Expr.eval,Math.apply,
    checked,a,nz,show ¬ n > 65536 by omega,rem]
  exact a

theorem reject (bad : ¬valid n) (m : Memory) (s : Locals) (a : live p n 0 s) (fuel : Nat) :
    run m (fuel+2) s program = .value 4294967295 := by
  unfold live at a
  resolve_slots [a]
  by_cases empty : n = 0
  · simp [run,program,primary,tick,Test.eval,Cmp.apply,Expr.eval,checked,a,empty]
  by_cases large : n > 65536
  · simp [run,program,primary,tick,Test.eval,Cmp.apply,Expr.eval,checked,a,large]
  have rem : n%32 ≠ 0 := by unfold valid at bad; omega
  simp [run,program,primary,tick,Test.eval,Cmp.apply,Expr.eval,Math.apply,checked,a,
    empty,large,rem]

theorem portable (m : Memory) (r : Nat → Nat) (base : r 0 = p) (len : word (r 1) = n)
    (extra : Nat) :
    run m (allowance n+extra) (initial r params 0) program =
      prependWrites (writes p n) (.value (output n)) := by
  have a : live p n 0 (initial r params 0) := by
    unfold live
    conv => lhs; arg 1; cbv
    simp [initial,params,primary,base,len]
    rfl
  by_cases ok : valid n
  · obtain ⟨s,initialStep,ready⟩ := start ok m _ a
    obtain ⟨t,steps,_⟩ := tiles (outer n) (live p n) p 0 32 69 (n/32) (oneTile ok)
      0 (n/32) m s (by omega) ready
    have all := walk_append initialStep steps
    have rem := ok.2.2
    rw [List.nil_append,Nat.zero_mul,Nat.mul_zero,Nat.add_zero,Nat.zero_add,
      show n/32*32 = n by omega] at all
    rw [show allowance n+extra = extra+2+(3+n/32*69) by unfold allowance; omega,
      transfer all,writes,output,ite_eq_left ok,ite_eq_left ok]
    unfold outer
    conv in primary.atLoop _ => cbv
    simp [run,progress,tick,Expr.eval,checked]
  · rw [writes,output,ite_eq_right ok,ite_eq_right ok,prependWrites,
      show allowance n+extra = (69*(n/32)+3+extra)+2 by unfold allowance; omega]
    exact reject ok m _ a _
#print axioms portable
end Willow
