-- @ref LLP 0049.005#revision — validate a mixed three-view
-- projection, including a store between two loads.
namespace Offsets
open Proof Laser.Values Arm
set_option maxHeartbeats 6000000
set_option maxRecDepth 6000

def action := K.seq [K.read 9 0 (K.var 8), K.set 10 (K.var 9),
  K.store 1 (K.var 8) (K.var 6), K.read 11 2 (K.var 8),
  K.set 12 (K.var 11), K.set 6 (K.plus (K.var 6) (K.plus (K.var 10) (K.var 12)))]
def finish := K.seq [K.ret (K.var 6)]
def code : List Op := [
  .mov 10 0,.add 1 7 10,.narrow 4 4,.narrow 5 5,.narrow 6 6,
  .cbz 4 17,.cbz 5 17,.cbz 6 17,
  .load 8 0 true,.store 1 2,.load 9 3 true,.add 10 8 9,.add 1 1 10,
  .dec 6 6,.dec 5 5,.dec 4 4,.cond false 6,.ret]

def limit (a : Args) := min (a 0).len (min (a 1).len (a 2).len)
def entry (a : Args) (i : Nat) := Link.target (if i = (a 0).len then 17 else 6)
abbrev acc (a : Args) := allowed [.read,.edit,.read,.scalar] a

def corresponds (a : Args) (i : Nat) (rest : K.Cmd) :=
  ∀ (s : K.State) (t : State) fuel,
    11*(limit a-i)+3 ≤ fuel →
    s.args = a → s.h = t.h → s.x 6 = t.x 1 → t.ok → t.lr = .outside →
    t.x 0 = word ((a 0).addr i) → t.x 2 = word ((a 1).addr i) →
    t.x 3 = word ((a 2).addr i) →
    t.x 4 = word ((a 0).len-i) → t.x 5 = word ((a 1).len-i) →
    t.x 6 = word ((a 2).len-i) →
    meets code (acc a) 1 (K.follow finish (rest s)) fuel (entry a i) t

theorem exhausted (a : Args) (hy : (a 1).len < 2^32) :
    corresponds a (limit a) K.Result.more := by
  intro s t fuel time args heap pos ok lr p q r n m l
  obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le (show 3 ≤ fuel by omega)
  rw [Nat.add_comm] at hk
  rw [hk]
  by_cases h : limit a = (a 0).len
  · simp [entry,h,finish,K.seq,K.follow,K.ret,K.var,meets,code,step,lr,ok,pos,heap]
  have z : word 0 = 0#64 := rfl
  by_cases j : limit a = (a 1).len
  · rw [j,Nat.sub_self,z] at m
    simp [entry,h,finish,K.seq,K.follow,K.ret,K.var,meets,code,step,lr,ok,pos,heap,m]
  have u : limit a = (a 2).len := by unfold limit at *; omega
  have live : word ((a 1).len-limit a) ≠ 0#64 := by
    rw [ne_eq,isZero (by omega)]
    unfold limit at *
    omega
  rw [u,Nat.sub_self,z] at l
  simp [entry,h,finish,K.seq,K.follow,K.ret,K.var,meets,code,step,lr,ok,pos,heap,m,l,live]

theorem advanceRow (a : Args) (x : (a 0).valid) (y : (a 1).valid) (z : (a 2).valid)
    (i : Nat) (next : i < limit a) (rest : K.Cmd) (known : corresponds a (i+1) rest) :
    corresponds a i (fun s => K.follow rest (action (s.set 8 (word i)))) := by
  intro s t fuel time args heap pos ok lr p q r n m l
  have lx := x.1
  have ly := y.1
  have lz := z.1
  obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le (show 11 ≤ fuel by omega)
  rw [Nat.add_comm] at hk
  rw [hk]
  have enough : 11*(limit a-(i+1))+3 ≤ k := by omega
  unfold limit at next
  have ix : i < (a 0).len := by omega
  have iy : i < (a 1).len := by omega
  have iz : i < (a 2).len := by omega
  have ip := addr x (Nat.le_of_lt ix)
  have iq := addr y (Nat.le_of_lt iy)
  have ir := addr z (Nat.le_of_lt iz)
  have canX : acc a false ((a 0).addr i) := ⟨0,i,.inr ⟨rfl,rfl⟩,ix,rfl⟩
  have canY : acc a true ((a 1).addr i) := permit a true (j:=1) rfl iy
  have canZ : acc a false ((a 2).addr i) := ⟨2,i,.inr ⟨rfl,rfl⟩,iz,rfl⟩
  have nzY : word ((a 1).len-i) ≠ 0#64 := by rw [ne_eq,isZero (by omega)]; omega
  have nzZ : word ((a 2).len-i) ≠ 0#64 := by rw [ne_eq,isZero (by omega)]; omega
  have sub (j : Nat) (hj : i < j) : word (j-i) - 1#64 = word (j-(i+1)) := by
    rw [← dec (j-(i+1)),show j-(i+1)+1 = j-i by omega]
  have again : word ((a 0).len-(i+1)) = 0#64 ↔ i+1 = (a 0).len := by
    rw [isZero (by omega)]
    omega
  have si := small (show i < 2^32 by omega)
  simp [entry,Nat.ne_of_lt ix,code,meets,step,State.set,put,ok,p,q,r,n,m,l,
    ip,iq,ir,nzY,nzZ,canX,canY,canZ,sub _ ix,sub _ iy,sub _ iz,again,advance,
    action,K.seq,K.follow,K.State.set,K.read,K.store,K.set,K.var,K.plus,args,heap,pos,si,ix,iy,iz]
  apply known _ _ k enough <;> simp [put,lr]

theorem header (a : Args) (h : Heap) (x : (a 0).valid) (y : (a 1).valid) (z : (a 2).valid) :
    ∃ s : K.State, s.args = a ∧ s.h = h ∧ s.x 6 = (a 3).value ∧
      Direct.portable ⟨a,fun i => (a i).value,h⟩ =
        K.follow finish (K.iterations action 8 (limit a) 0 s) := by
  have zero : (word 0).toNat = 0 := rfl
  have strict (m n : Nat) : min m n = if m < n then m else n := by split <;> omega
  by_cases yz : (a 1).len < (a 2).len
  · have lt : limit a = min (a 0).len (a 1).len := by unfold limit; omega
    by_cases xy : (a 0).len < (a 1).len
    all_goals
      simp [Direct.portable,K.seq,K.follow,K.branch,K.set,K.State.set,put,
        K.var,K.len,K.lt,K.counted,K.lit,less y.1 z.1,less x.1 y.1,yz,xy,
        zero,small x.1,small y.1,lt,strict]
      refine ⟨_,?_,?_,?_,rfl⟩ <;> rfl
  · have lt : limit a = min (a 0).len (a 2).len := by unfold limit; omega
    by_cases xz : (a 0).len < (a 2).len
    all_goals
      simp [Direct.portable,K.seq,K.follow,K.branch,K.set,K.State.set,put,
        K.var,K.len,K.lt,K.counted,K.lit,less y.1 z.1,less x.1 z.1,yz,xz,
        zero,small x.1,small z.1,lt,strict]
      refine ⟨_,?_,?_,?_,rfl⟩ <;> rfl

theorem verified : Direct.AllInputs := by
  refine ⟨by decide +kernel, code, by decide +kernel, ?_⟩
  intro a good h file flag
  have x := good.1 0 (.inr rfl)
  have y := good.1 1 (.inl rfl)
  have z := good.1 2 (.inr rfl)
  have loop := K.countedFrom action 8 (limit a) (corresponds a)
    (exhausted a y.1) (advanceRow a x y z)
  obtain ⟨s,sa,sh,sx,portable⟩ := header a h x y z
  simp only [Direct.trial,portable]
  obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le
    (show 6 ≤ budget [.read,.edit,.read,.scalar] a by simp [budget])
  rw [Nat.add_comm] at hk
  rw [hk]
  have time : 11*(limit a-0)+3 ≤ k := by
    simp [budget, show (Mode.read == Mode.scalar) = false from rfl,
      show (Mode.edit == Mode.scalar) = false from rfl,
      show (Mode.scalar == Mode.scalar) = true from rfl] at hk
    unfold limit
    omega
  have first (t : State) (pc : Link) (atHead : pc = entry a 0)
      (mem : t.h = h) (ok : t.ok) (lr : t.lr = .outside) (pos : s.x 6 = t.x 1)
      (p : t.x 0 = word (a 0).base) (q : t.x 2 = word (a 1).base)
      (r : t.x 3 = word (a 2).base) (n : t.x 4 = word (a 0).len)
      (m : t.x 5 = word (a 1).len) (l : t.x 6 = word (a 2).len) :
      meets code (acc a) 1 (K.follow finish (K.iterations action 8 (limit a) 0 s)) k pc t := by
    rw [atHead]
    exact loop s t k time sa (sh.trans mem.symm) pos ok lr p q r n m l
  simp [code,meets,step,State.set,put,load,clear x.1,clear y.1,clear z.1,isZero x.1]
  apply first <;> simp [put,sx,entry,eq_comm] <;> rfl
end Offsets
#print axioms Offsets.verified
