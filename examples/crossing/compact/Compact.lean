-- @ref LLP 0049.007#candidate-changes — the same relation for a
-- public entry, a private entry, and an out-of-line increment.
namespace Compact
open Proof Laser.Values Arm
set_option maxHeartbeats 6000000
set_option maxRecDepth 6000

inductive Shape where
  | direct | helper | copies

def code : Shape → List Op
  | .direct => [.narrow 1 1,.mov 0 0,.cbz 1 9,.load 4 2 true,.cbz 4 7,.store 4 3,
      .addImm 0 0 1,.dec 1 1,.cond false 3,.ret]
  | .helper => [.narrow 1 1,.mov 0 0,.cbz 1 11,.load 4 2 true,.cbz 4 9,.store 4 3,
      .save,.call 12,.restore,.dec 1 1,.cond false 3,.ret,.addImm 0 0 1,.ret]
  | .copies => [.narrow 1 1,.addImm 2 0 0,.addImm 3 0 0,.mov 0 0,.cbz 1 11,
      .load 4 2 true,.cbz 4 9,.store 4 3,.addImm 0 0 1,.dec 1 1,.cond false 5,.ret]

def entry (g : Shape) (a : Args) (i : Nat) := Link.target
  (if i = (a 0).len then match g with | .direct => 9 | _ => 11
   else match g with | .copies => 5 | _ => 3)

def action := K.seq [K.read 3 0 (K.var 2), K.set 4 (K.var 3),
    K.branch (K.ne (K.var 4) (K.lit 0)) (K.seq [K.store 0 (K.var 1) (K.var 4),
    K.add32 1 (K.var 1) (K.lit 1)]) (K.seq [])]
def finish := K.seq [K.ret (K.widen (K.var 1))]
def acc (a : Args) := allowed [.edit] a

def corresponds (g : Shape) (a : Args) (i : Nat) (rest : K.Cmd) :=
  ∀ (s : K.State) (t : State) fuel k,
    10*((a 0).len-i)+1 ≤ fuel → k ≤ i →
    s.args = a → s.h = t.h → s.x 1 = word k → t.x 0 = word k →
    t.x 1 = word ((a 0).len-i) → t.x 2 = word ((a 0).addr i) →
    t.x 3 = word ((a 0).addr k) → t.ok → t.lr = .outside →
    meets (code g) (acc a) 0 (K.follow finish (rest s)) fuel (entry g a i) t

theorem exhausted (g : Shape) (a : Args) (v : (a 0).valid) :
    corresponds g a (a 0).len K.Result.more := by
  intro s t fuel k time bound args heap pos count n p q ok lr
  obtain ⟨f,hf⟩ := Nat.exists_eq_add_of_le (show 1 ≤ fuel by omega)
  rw [Nat.add_comm] at hf
  rw [hf]
  have widen : Arm.narrow (word k) = word k := by
    have := v.1
    apply BitVec.eq_of_toNat_eq
    simp only [Arm.narrow,BitVec.toNat_setWidth,word,BitVec.toNat_ofNat]
    omega
  cases g <;> simp [entry,finish,K.seq,K.follow,K.ret,K.widen,K.var,meets,code,step,lr,ok,pos,heap,count]
    <;> exact widen

theorem row (g : Shape) (a : Args) (v : (a 0).valid)
    (i : Nat) (hi : i < (a 0).len) (rest : K.Cmd) (known : corresponds g a (i+1) rest) :
    corresponds g a i (fun s => K.follow rest (action (s.set 2 (word i)))) := by
  intro s t fuel k time bound args heap pos count n p q ok lr
  have cap := v.1
  have hk : k < (a 0).len := by omega
  have ip := addr v (Nat.le_of_lt hi)
  have iq := addr v (Nat.le_of_lt hk)
  have canX : acc a false ((a 0).addr i) := permit a false (j:=0) rfl hi
  have canY : acc a true ((a 0).addr k) := permit a true (j:=0) rfl hk
  have sub : word ((a 0).len-i) - 1#64 = word ((a 0).len-(i+1)) := by
    rw [← dec ((a 0).len-(i+1)),show (a 0).len-(i+1)+1 = (a 0).len-i by omega]
  have again : word ((a 0).len-(i+1)) = 0#64 ↔ i+1 = (a 0).len := by
    rw [isZero (by omega)]
    omega
  have si := small (show i < 2^32 by omega)
  have sk := small (show k < 2^32 by omega)
  have safe : k+1 < 2^32 := by omega
  have succ : word k + word 1 = word (k+1) := (BitVec.ofNat_add _ _).symm
  have one : (word 1).toNat = 1 := rfl
  have zero : word 0 = 0#64 := rfl
  by_cases empty : t.h.atByte ((a 0).addr i) = 0#64
  all_goals cases g
  case' pos.direct | pos.helper | pos.copies =>
    obtain ⟨f,hf⟩ := Nat.exists_eq_add_of_le (show 4 ≤ fuel by omega)
    rw [Nat.add_comm] at hf
    rw [hf]
  case' neg.helper =>
    obtain ⟨f,hf⟩ := Nat.exists_eq_add_of_le (show 10 ≤ fuel by omega)
    rw [Nat.add_comm] at hf
    rw [hf]
  case' neg.direct | neg.copies =>
    obtain ⟨f,hf⟩ := Nat.exists_eq_add_of_le (show 6 ≤ fuel by omega)
    rw [Nat.add_comm] at hf
    rw [hf]
  all_goals
    simp [entry,Nat.ne_of_lt hi,code,meets,step,State.set,put,ok,p,q,n,count,
      ip,iq,canX,canY,sub,again,advance,lr,action,K.seq,K.follow,K.State.set,K.read,
      K.store,K.set,K.var,K.branch,K.ne,K.lit,K.add32,args,heap,pos,si,sk,hi,hk,
      safe,succ,one,zero,empty]
  all_goals
    first | (apply known _ _ _ k <;> first | omega | solve | simp [put,pos,count,q])
          | (apply known _ _ _ (k+1) <;> first | omega | solve | simp [put])

def bindings : Shape → Entry
  | .copies => [(0,.base 0),(1,.count 0)]
  | _ => [(2,.base 0),(3,.base 0),(1,.count 0)]

def problem (g : Shape) (ws : List Nat) : Problem :=
  ⟨[.edit],bindings g,0,ws,K.seq [K.set 1 (K.lit 0),
    K.counted 2 (K.lit 0) (K.len 0) action,K.ret (K.widen (K.var 1))]⟩

theorem verified (g : Shape) (ws : List Nat) (decodes : decode ws = some (code g)) :
    Claim (problem g ws) .all := by
  refine ⟨?_,code g,decodes,?_⟩
  · cases g <;> rfl
  intro a good h file flag
  have v := good.1 0 (.inl rfl)
  have loop := K.countedFrom action 2 (a 0).len (corresponds g a)
    (exhausted g a v) (row g a v)
  let s : K.State := ⟨a,put (fun i => (a i).value) 1 (word 0),h⟩
  have source : (problem g ws).source ⟨a,fun i => (a i).value,h⟩ =
      K.follow finish (K.iterations action 2 (a 0).len 0 s) := by
    simp [problem,K.seq,K.follow,K.set,K.lit,K.counted,K.len,K.State.set,small v.1,show (word 0).toNat = 0 from rfl]
    rfl
  rw [source]
  have first (t : State) (pc : Link) (f : Nat) (atHead : pc = entry g a 0)
      (time : 10*((a 0).len-0)+1 ≤ f) (mem : t.h = h) (ok : t.ok) (lr : t.lr = .outside)
      (count : t.x 0 = word 0) (n : t.x 1 = word (a 0).len)
      (p : t.x 2 = word (a 0).base) (q : t.x 3 = word (a 0).base) :
      meets (code g) (acc a) 0 (K.follow finish (K.iterations action 2 (a 0).len 0 s)) f pc t := by
    rw [atHead]
    exact loop s t f 0 time (by omega) rfl mem.symm rfl count n p q ok lr
  obtain ⟨f,hf⟩ := Nat.exists_eq_add_of_le
    (show 5 ≤ budget [.edit] a by simp [budget])
  rw [Nat.add_comm] at hf
  have time : 10*((a 0).len-0)+1 ≤ f := by
    simp [budget,show (Mode.edit == Mode.scalar) = false from rfl] at hf
    omega
  simp only [problem]
  cases g
  case' direct | helper =>
    generalize hy : budget [.edit] a = y
    obtain ⟨j,hj⟩ := Nat.exists_eq_add_of_le (show 3 ≤ y by omega)
    rw [Nat.add_comm] at hj
    rw [hj]
  case' copies => rw [hf]
  all_goals
    simp [bindings,code,meets,step,State.set,put,load,clear v.1,isZero v.1,
      show word 0 = 0#64 from rfl]
  all_goals apply first <;> first | rfl | omega | simp [entry,eq_comm]

theorem nonzeroTest : K.lt (K.lit 0) (K.var 4) = K.ne (K.var 4) (K.lit 0) := by
  funext s
  simp [K.lt,K.ne,K.lit,K.var,show word 0 = 0#64 from rfl,BitVec.lt_def,
    Nat.pos_iff_ne_zero]
  apply Bool.eq_iff_iff.mpr
  simp only [decide_eq_true_eq,beq_iff_eq]
  change (s.x 4).toNat = (0#64).toNat ↔ s.x 4 = 0#64
  exact BitVec.toNat_inj
end Compact
