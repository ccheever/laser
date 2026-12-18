-- @ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
import ArmEdit
import ClearSource
namespace Willow
open ArmBlock Laser.Dispatch Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 160000

def frame : Frame := ⟨gpr.contains,simd.contains,nzcv⟩
theorem layout : words.length = 19 ∧ frame.check words = true := by decide +kernel
theorem pc0 : fetch words 0 = some (.zero 1 17) := by decide +kernel
theorem pc1 : fetch words 1 = some (.act (.cmp 1 (.imm 65536))) := by decide +kernel
theorem pc2 : fetch words 2 = some (.branch .hi 17) := by decide +kernel
theorem pc3 : fetch words 3 = some (.act (.mov 3 31)) := by decide +kernel
theorem pc4 : fetch words 4 = some (.act (.and32 3 1 3)) := by decide +kernel
theorem pc5 : fetch words 5 = some (.nonzero 3 17) := by decide +kernel
theorem pc6 : fetch words 6 = some (.act (.dup 0 3)) := by decide +kernel
theorem pc7 : fetch words 7 = some (.pairStore 0 0 0 (.plus 0)) := by decide +kernel
theorem pc8 : fetch words 8 = some (.pairStore 0 0 0 (.plus 32)) := by decide +kernel
theorem pc9 : fetch words 9 = some (.pairStore 0 0 0 (.plus 64)) := by decide +kernel
theorem pc10 : fetch words 10 = some (.pairStore 0 0 0 (.plus 96)) := by decide +kernel
theorem pc11 : fetch words 11 = some (.act (.add true 0 0 (.imm 128))) := by decide +kernel
theorem pc12 : fetch words 12 = some (.act (.subs32 1 1 32)) := by decide +kernel
theorem pc13 : fetch words 13 = some (.branch .ne 7) := by decide +kernel
theorem pc14 : fetch words 14 = some (.act (.store 3 2 (.plus 0))) := by decide +kernel
theorem pc15 : fetch words 15 = some (.act (.mov 0 0)) := by decide +kernel
theorem pc16 : fetch words 16 = some (.ret) := by decide +kernel
theorem pc17 : fetch words 17 = some (.act (.mov 3 4294967295)) := by decide +kernel
theorem pc18 : fetch words 18 = some (.jump 14) := by decide +kernel

structure Ready (e : Env) (s : State) : Prop where
  empty : s.result = none
  slot : s.r 2 = e.output
  fits : e.output+4 ≤ 18446744073709551616

def Finishes (e : Env) (pc : Nat) (s : State) (w : Writes) (x : Nat) :=
  ∃ t, Edit.Runs words e pc s w 16 t ∧ t.r 0 = 0 ∧ t.result = some x

theorem plain {e pc s op k u w x}
    (f : fetch words pc = some op) (h : next e pc s op = some (k,u))
    (t : Finishes e k u w x) : Finishes e pc s w x := by
  obtain ⟨v,r,a,b⟩ := t
  exact ⟨v,.plain f h r,a,b⟩

theorem resultSlot (e s) (h : Ready e s) :
    Finishes e 14 s [] (s.low 3) := by
  let t := {s with result := some (s.low 3)}
  refine ⟨t.set 0 0,.plain pc14 (to:=15) (t:=t) ?_ (.plain pc15 rfl .same),rfl,rfl⟩
  have fit : X e.output = e.output := Nat.mod_eq_of_lt (by have := h.fits; omega)
  simp [t,next,exec,h.empty,Addr.get,h.slot,fit,guard]

theorem bad (e s) (h : Ready e s) : Finishes e 17 s [] 4294967295 :=
  plain pc17 (k:=18) (u:=s.set 3 4294967295) rfl
    (plain pc18 (k:=14) (u:=s.set 3 4294967295) rfl
      (resultSlot _ _ ⟨h.empty,h.slot,h.fits⟩))

theorem zeroPair {e pc s off p n} (f : fetch words pc = some (.pairStore 0 0 0 off))
    (ready : Ready e s) (zero : s.v 0 = ⟨0,0,0,0⟩)
    (address : off.get s (s.r 0) = p) (aligned : p%4 = 0)
    (bound : p+32 ≤ 18446744073709551616)
    (tail : ∀ env, Ready env s → Finishes env (pc+1) s (cells (p+32) 0 n) 0) :
    Finishes e pc s (cells p 0 (n+8)) 0 := by
  obtain ⟨t,r,a,b⟩ := tail (Edit.replay e (Edit.pair p (s.v 0) (s.v 0)))
    ⟨ready.empty,ready.slot,ready.fits⟩
  have run := Edit.Runs.store f ready.empty address aligned bound r
  rw [zero] at run
  exact ⟨t,run,a,b⟩

theorem tile {p k : Nat} {s : State} (e) (ready : Ready e s)
    (base : s.r 0 = p) (zero : s.v 0 = ⟨0,0,0,0⟩)
    (align : p%4 = 0) (extent : p+128 ≤ 18446744073709551616)
    (tail : ∀ env, Ready env s → Finishes env 11 s (cells (p+128) 0 k) 0) :
    Finishes e 7 s (cells p 0 (k+32)) 0 := by
  have addr (i) (b : i ≤ 96) : Addr.get s (s.r 0) (.plus i) = p+i := by
    rw [Addr.get,base]
    exact Nat.mod_eq_of_lt (by omega)
  refine zeroPair (n:=k+24) pc7 ready zero (addr 0 (by decide)) align (by omega) ?_
  intro e1 a
  refine zeroPair (n:=k+16) pc8 a zero (addr 32 (by decide)) (by omega) (by omega) ?_
  intro e2 b
  refine zeroPair (n:=k+8) pc9 b zero (addr 64 (by decide)) (by omega) (by omega) ?_
  intro e3 c
  exact zeroPair (n:=k) pc10 c zero (addr 96 (by decide)) (by omega) (by omega) tail

theorem remaining (n : Nat) (small : n+32 ≤ 65536) :
    W (n+32+4294967296-32) = n := by
  have h : n+32+4294967296-32 = n+4294967296 := by omega
  rw [h,W,Nat.add_mod_right]
  exact Nat.mod_eq_of_lt (by omega)

-- Factor the back edge out of the tile proof. The updated pointer
-- can wrap on the final iteration, when it is no longer dereferenced.
theorem advance (p n : Nat) (e s) (ready : Ready e s) (base : s.r 0 = p)
    (result : s.low 3 = 0) (len : s.low 1 = n+32) (small : n+32 ≤ 65536)
    (tail : ∀ u, Ready e u → u.r 0 = X (p+128) → u.low 1 = n → u.v 0 = s.v 0 → u.low 3 = 0 →
      n ≠ 0 → Finishes e 7 u (cells (p+128) 0 n) 0) :
    Finishes e 11 s (cells (p+128) 0 n) 0 := by
  let t := s.set 0 (X (p+128))
  refine plain pc11 (k:=12) (u:=t) (by simp [next,exec,clip,Operand.get,base,t]) ?_
  have count : t.low 1 = n+32 := len
  let u := (t.set 1 n).flags (compare32 (n+32) 32)
  refine plain pc12 (k:=13) (u:=u) ?_ ?_
  · rw [next,exec,count,remaining n small]
    rfl
  have state : Ready e u := ⟨ready.empty,ready.slot,ready.fits⟩
  have fl : u.f = compare32 (n+32) 32 := rfl
  have lower : u.low 1 = n := Nat.mod_eq_of_lt (by omega : n < 4294967296)
  by_cases h : n = 0
  · rw [h] at fl ⊢
    exact plain pc13 (k:=14) (u:=u)
      (by simp [next,fl,Flags.test,compare32]) (by
        have r := resultSlot e u state
        rw [show u.low 3 = 0 from result] at r
        exact r)
  · refine plain pc13 (k:=7) (u:=u) ?_ (tail u state rfl lower rfl result h)
    · simp [next,fl,Flags.test,compare32,h]


theorem machineLoop (n p : Nat) (e s) (ready : Ready e s)
    (base : s.r 0 = p) (len : s.low 1 = n) (ok : valid n) (result : s.low 3 = 0)
    (zero : s.v 0 = ⟨0,0,0,0⟩) (align : p%4 = 0)
    (extent : p+4*n ≤ 18446744073709551616) :
    Finishes e 7 s (cells p 0 n) 0 := by
  induction n using Nat.strongRecOn generalizing p e s with
  | ind n ih =>
    unfold valid at ok
    obtain ⟨m,rfl⟩ : ∃ m, n = m+32 := ⟨n-32,by omega⟩
    refine tile e ready base zero align (by omega) ?_
    intro env h
    refine advance p m env s h base result len ok.2.1 ?_
    intro u a addr b vec z nz
    rw [show X (p+128) = p+128 from Nat.mod_eq_of_lt (by omega)] at addr
    exact ih m (by omega) (p+128) env u a addr b ⟨nz,by omega,by omega⟩
      z (vec.trans zero) (by omega) (by omega)


theorem masked (e s) (h : Ready e s) (p n : Nat) (base : s.r 0 = p)
    (len : s.low 1 = n) (nz : n ≠ 0) (small : n ≤ 65536)
    (storage : valid n → p%4 = 0 ∧ p+4*n ≤ 18446744073709551616) :
    Finishes e 3 s (writes p n) (output n) := by
  let t := s.set 3 31
  refine plain pc3 (k:=4) (u:=t) rfl ?_
  let u := t.set 3 (n%32)
  have mask : n &&& 31 = n%32 := Nat.and_two_pow_sub_one_eq_mod n 5
  have size : t.low 1 = n := len
  have bits : t.low 3 = 31 := rfl
  refine plain pc4 (k:=5) (u:=u) ?_ ?_
  · rw [next,exec,size,bits,mask]; rfl
  have low : u.low 3 = n%32 := Nat.mod_eq_of_lt (by omega : n%32 < 4294967296)
  by_cases test : n%32 = 0
  · have ok : valid n := ⟨nz,small,test⟩
    rw [writes,output,ite_eq_left ok,ite_eq_left ok]
    refine plain pc5 (k:=6) (u:=u) (by simp [next,low,test]) ?_
    let v := u.vec 0 ⟨0,0,0,0⟩
    refine plain pc6 (k:=7) (u:=v) ?_ ?_
    · simp [next,exec,v,low,test]
    exact machineLoop n p e v ⟨h.empty,h.slot,h.fits⟩ base len ok (low.trans test) rfl
      (storage ok).1 (storage ok).2
  · have no : ¬valid n := fun ok => test ok.2.2
    rw [writes,output,ite_eq_right no,ite_eq_right no]
    exact plain pc5 (k:=17) (u:=u) (by simp [next,low,test])
      (bad e u ⟨h.empty,h.slot,h.fits⟩)

theorem machine (e s) (h : Ready e s) (p n : Nat) (base : s.r 0 = p)
    (len : s.low 1 = n)
    (storage : valid n → p%4 = 0 ∧ p+4*n ≤ 18446744073709551616) :
    Finishes e 0 s (writes p n) (output n) := by
  by_cases nz : n = 0
  · rw [nz]
    exact plain pc0 (k:=17) (u:=s) (by simp [next,len,nz]) (bad e s h)
  refine plain pc0 (k:=1) (u:=s) (by simp [next,len,nz]) ?_
  let t := s.flags (compare32 n 65536)
  refine plain pc1 (k:=2) (u:=t) ?_ ?_
  · rw [next,exec,len]; rfl
  have state : Ready e t := ⟨h.empty,h.slot,h.fits⟩
  by_cases small : n ≤ 65536
  · refine plain pc2 (k:=3) (u:=t) ?_ (masked e t state p n base len nz small storage)
    simp [next,t,State.flags,compare32,Flags.test]
    omega
  · have no : ¬valid n := fun ok => small ok.2.1
    rw [writes,output,ite_eq_right no,ite_eq_right no]
    refine plain pc2 (k:=17) (u:=t) ?_ (bad e t state)
    simp [next,t,State.flags,compare32,Flags.test]
    omega


-- The caller supplies an exclusive writable history loan and a distinct
-- live ABI slot in normal memory. Rejection needs no history access.
structure Placed (e : Env) (s : State) : Prop extends Ready e s where
  image : e.origin%32 = 0 ∧ e.origin+76 ≤ 18446744073709551616
  result : e.output%4 = 0
  apart : e.output+4 ≤ e.origin ∨ e.origin+76 ≤ e.output
  storage : valid (s.low 1) →
    s.r 0%4 = 0 ∧ s.r 0+4*s.low 1 ≤ 18446744073709551616 ∧
    (s.r 0+4*s.low 1 ≤ e.origin ∨ e.origin+76 ≤ s.r 0) ∧
    (s.r 0+4*s.low 1 ≤ e.output ∨ e.output+4 ≤ s.r 0)

def post (e : Env) (p n q : Nat) :=
  if valid n ∧ p ≤ q ∧ q < p+4*n ∧ q%4 = 0 then some 0 else e.read q

theorem safeSlot {e s} (h : Placed e s) : Edit.Slot e (writes (s.r 0) (s.low 1)) := by
  refine ⟨h.result,h.fits,?_⟩
  intro p v mem
  unfold writes at mem
  split at mem
  · rename_i ok
    have other := (h.storage ok).2.2.2
    have := Edit.within mem
    omega
  · contradiction

theorem clear (e s) (h : Placed e s) :
    Edit.Agrees e s 16 (allowance (s.low 1)) (writes (s.r 0) (s.low 1)) (output (s.low 1)) ∧
    (∀ q, (Edit.replay e (writes (s.r 0) (s.low 1))).read q = post e (s.r 0) (s.low 1) q) ∧
    (∀ q, (e.origin ≤ q ∧ q < e.origin+76) ∨ q = e.output →
      post e (s.r 0) (s.low 1) q = e.read q) := by
  refine ⟨Edit.connect (safeSlot h) signature.2.2 h.empty h.slot layout.2 pc16
    (portable e.read s.r rfl rfl)
    (machine e s h.toReady _ _ rfl rfl fun ok => ⟨(h.storage ok).1,(h.storage ok).2.1⟩),
    ?_,?_⟩
  · intro q
    by_cases ok : valid (s.low 1)
    · simp only [writes,ok,ite_true,post,true_and]
      exact Edit.footprint _ _ _ _ _ (h.storage ok).1
    · simp [writes,post,ok,Edit.replay,applyWrites]
  · intro q other
    unfold post
    split
    · rename_i inside
      have disjoint := (h.storage inside.1).2.2
      omega
    · rfl
#print axioms clear
end Willow
