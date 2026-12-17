-- @ref LLP 0049.004#revision — a different recurrence after freezing
-- the compiler. Pair one iteration directly with six decoded instructions.
namespace Integrate
open Proof Laser.Values Arm
set_option maxHeartbeats 5000000
set_option maxRecDepth 5000

def code (p : Pins) : List Op :=
  [.mov p.a 0,.mov p.b 0,.narrow 3 3,.cbz 3 10,
   .load 5 0 false,.add p.a p.a 5,.add p.b p.b p.a,.store p.b 0,.dec 3 3,.cond false 4,
   .ret]

def body := K.seq [K.read 4 0 (K.var 3), K.set 5 (K.var 4),
  K.set 6 (K.call (K.plus (K.var 0) (K.var 1)) [K.var 1,K.var 5]),
  K.set 1 (K.var 6), K.set 2 (K.plus (K.var 2) (K.var 1)), K.store 0 (K.var 3) (K.var 2)]

def want (n i : Nat) (s : K.State) :=
  K.follow (K.seq [K.ret (K.var 2)]) (K.iterations body 3 n i s)

def head (n : Nat) : Link := .target (if n = 0 then 10 else 4)
abbrev access (a : Args) := allowed [.edit] a

-- @ref LLP 0049.005#revision — the same rule discharges the
-- induction for both this one-stream scan and the three-view loop.
def tracks (p : Pins) (a : Args) (i : Nat) (rest : K.Cmd) :=
  ∀ n fuel (s : K.State) (t : Arm.State),
    i+n = (a 0).len → 6*n+3 ≤ fuel → t.lr = .outside → t.ok →
    t.x 0 = word ((a 0).addr i) → t.x 3 = word n →
    s.args = a → s.h = t.h → s.x 1 = t.x p.a → s.x 2 = t.x p.b →
    meets (code p) (access a) p.b (K.follow (K.seq [K.ret (K.var 2)]) (rest s)) fuel (head n) t

theorem loop (p : Pins) (a : Args) (lv : (a 0).valid) :
    tracks p a 0 (K.iterations body 3 (a 0).len 0) := by
  apply K.countedFrom
  · intro n fuel s t len time lr ok ptr count args heap x y
    have zero : n = 0 := by omega
    obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le (show 3 ≤ fuel by omega)
    rw [Nat.add_comm] at hk
    rw [hk]
    simp [head,code,meets,step,lr,ok,zero,K.seq,K.follow,K.ret,K.var,heap,y]
  · intro i hi rest ih n fuel s t len time lr ok ptr count args heap x y
    obtain ⟨m,rfl⟩ := Nat.exists_eq_succ_of_ne_zero (show n ≠ 0 by omega)
    have fit := lv.1
    have lp := addr lv (Nat.le_of_lt hi)
    have valid : ∀ w, access a w ((a 0).addr i) := fun w => permit a w (j:=0) rfl hi
    obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le (show 6 ≤ fuel by omega)
    rw [Nat.add_comm] at hk
    rw [hk]
    have hn := isZero (n:=m) (by omega)
    have si := small (show i < 2^32 by omega)
    simp [head,code,meets,step,State.set,put,p.separate,ok,ptr,count,lp,valid,dec,advance,hn,
      body,K.seq,K.follow,K.read,K.store,K.call,K.plus,K.set,K.State.set,K.var,hi,si,args,heap,x,y]
    apply ih m k <;> first | omega | simp [put,p.separate]

theorem prove (p : Pins) (out : Direct.trial.output = p.b) (image : decode Direct.trial.words = some (code p)) :
    Direct.AllInputs := by
  refine ⟨by decide +kernel, code p, image, ?_⟩
  intro a good heap x z
  have lv := good.1 0 (.inl rfl)
  have fit := lv.1
  let s : K.State := ⟨a,put (put (fun i => (a i).value) 1 (word 0)) 2 (word 0),heap⟩
  have init : Direct.portable ⟨a,fun i => (a i).value,heap⟩ = want (a 0).len 0 s := by
    have zero : (word 0).toNat = 0 := rfl
    simp [Direct.portable,K.seq,K.follow,K.counted,K.len,K.lit,K.set,K.State.set,
      zero,small fit,want,body,s]
  obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le (show 4 ≤ budget [.edit] a by simp [budget])
  rw [Nat.add_comm] at hk
  rw [out]
  simp only [Direct.trial]
  rw [init,hk]
  change (a 0).len*16+32 = k+4 at hk
  have hz := isZero fit
  simp [code,meets,step,State.set,load,put,p.separate,clear fit,hz]
  apply loop p a lv (a 0).len k s <;> first | omega | simp [s,put,p.separate,Arg.addr]

end Integrate
