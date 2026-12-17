-- @ref LLP 0049.006#proposal — validate a mixed three-view
-- projection, including a store between two loads.
namespace Offsets
open Proof Laser.Values Arm
set_option maxHeartbeats 6000000
set_option maxRecDepth 6000

def code : List Op := [
  .mov 8 0,.add 1 7 8,.narrow 4 4,.cbz 4 11,
  .load 5 0 true,.store 1 2,.load 6 3 true,.add 8 5 6,.add 1 1 8,
  .dec 4 4,.cond false 4,.ret]

def entry (a : Args) (i : Nat) := Link.target (if i = limit a then 11 else 4)

def corresponds (a : Args) (i : Nat) (rest : K.Cmd) :=
  ∀ (s : K.State) (t : State) fuel,
    7*(limit a-i)+3 ≤ fuel →
    s.args = a → s.h = t.h → s.x 6 = t.x 1 → t.ok → t.lr = .outside →
    t.x 0 = word ((a 0).addr i) → t.x 2 = word ((a 1).addr i) →
    t.x 3 = word ((a 2).addr i) →
    t.x 4 = word (limit a-i) →
    meets code (acc a) 1 (K.follow finish (rest s)) fuel (entry a i) t

theorem exhausted (a : Args) : corresponds a (limit a) K.Result.more := by
  intro s t fuel time args heap pos ok lr p q r n
  obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le (show 1 ≤ fuel by omega)
  rw [Nat.add_comm] at hk
  rw [hk]
  simp [entry,finish,K.seq,K.follow,K.ret,K.var,meets,code,step,lr,ok,pos,heap]

theorem advanceRow (a : Args) (x : (a 0).valid) (y : (a 1).valid) (z : (a 2).valid)
    (i : Nat) (next : i < limit a) (rest : K.Cmd) (known : corresponds a (i+1) rest) :
    corresponds a i (fun s => K.follow rest (action (s.set 8 (word i)))) := by
  intro s t fuel time args heap pos ok lr p q r n
  have lx := x.1
  have ly := y.1
  have lz := z.1
  obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le (show 7 ≤ fuel by omega)
  rw [Nat.add_comm] at hk
  rw [hk]
  have enough : 7*(limit a-(i+1))+3 ≤ k := by omega
  have smallLimit : limit a < 2^32 := by unfold limit; omega
  have stepOK := Nat.ne_of_lt next
  have left := next
  unfold limit at left
  have ix : i < (a 0).len := by omega
  have iy : i < (a 1).len := by omega
  have iz : i < (a 2).len := by omega
  have ip := addr x (Nat.le_of_lt ix)
  have iq := addr y (Nat.le_of_lt iy)
  have ir := addr z (Nat.le_of_lt iz)
  have canX : acc a false ((a 0).addr i) := ⟨0,i,.inr ⟨rfl,rfl⟩,ix,rfl⟩
  have canY : acc a true ((a 1).addr i) := permit a true (j:=1) rfl iy
  have canZ : acc a false ((a 2).addr i) := ⟨2,i,.inr ⟨rfl,rfl⟩,iz,rfl⟩
  have sub : word (limit a-i) - 1#64 = word (limit a-(i+1)) := by
    rw [← dec (limit a-(i+1)),show limit a-(i+1)+1 = limit a-i by omega]
  have again : word (limit a-(i+1)) = 0#64 ↔ i+1 = limit a := by
    rw [isZero (by omega)]
    omega
  have si := small (show i < 2^32 by omega)
  simp [entry,stepOK,code,meets,step,State.set,put,ok,p,q,r,n,
    ip,iq,ir,canX,canY,canZ,sub,again,advance,
    action,K.seq,K.follow,K.State.set,K.read,K.store,K.set,K.var,K.plus,args,heap,pos,si,ix,iy,iz]
  apply known _ _ k enough <;> simp [put,lr]

theorem verified : Direct.AllInputs := by
  refine ⟨by decide +kernel, code, by decide +kernel, ?_⟩
  intro a good h file flag
  have x := good.1 0 (.inr rfl)
  have y := good.1 1 (.inl rfl)
  have z := good.1 2 (.inr rfl)
  have loop := K.countedFrom action 8 (limit a) (corresponds a)
    (exhausted a) (advanceRow a x y z)
  obtain ⟨s,sa,sh,sx,portable⟩ := header a h x y z
  simp only [Direct.trial,portable]
  obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le
    (show 4 ≤ budget [.read,.edit,.read,.scalar] a by simp [budget])
  rw [Nat.add_comm] at hk
  rw [hk]
  have time : 7*(limit a-0)+3 ≤ k := by
    simp [budget, show (Mode.read == Mode.scalar) = false from rfl,
      show (Mode.edit == Mode.scalar) = false from rfl,
      show (Mode.scalar == Mode.scalar) = true from rfl] at hk
    unfold limit
    omega
  have first (t : State) (pc : Link) (atHead : pc = entry a 0)
      (mem : t.h = h) (ok : t.ok) (lr : t.lr = .outside) (pos : s.x 6 = t.x 1)
      (p : t.x 0 = word (a 0).base) (q : t.x 2 = word (a 1).base)
      (r : t.x 3 = word (a 2).base) (n : t.x 4 = word (limit a)) :
      meets code (acc a) 1 (K.follow finish (K.iterations action 8 (limit a) 0 s)) k pc t := by
    rw [atHead]
    exact loop s t k time sa (sh.trans mem.symm) pos ok lr p q r n
  have smallLimit : min (a 0).len (min (a 1).len (a 2).len) < 2^32 := by have := x.1; omega
  have cap : min (a 2).len (2^32-1) = (a 2).len := Nat.min_eq_left (by have := z.1; omega)
  simp [code,meets,step,State.set,put,load,cap,clear smallLimit,isZero smallLimit]
  apply first <;> simp [put,sx,entry,limit,eq_comm] <;> try rfl
  change _ = if 0 = min (a 0).len (min (a 1).len (a 2).len) then 11 else 4
  split <;> split <;> omega
end Offsets
#print axioms Offsets.verified
