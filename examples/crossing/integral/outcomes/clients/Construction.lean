open Laser.Edit
set_option maxRecDepth 8192
set_option maxHeartbeats 2400000

namespace Table
variable {d : Image}
structure Core (d : Image) (s : K.State) : Prop where
  width : s.locals 0 = d.w
  height : s.locals 1 = d.h
  stride : s.locals 5 = d.w*4
  source : s.views 2 = d.src
  dest : s.views 3 = d.dst
  frame : Frame d s.heap

theorem diff {a b : Nat} (e : b ≤ a) (f : a < limit) :
    (word a - word b).toNat = a-b := by
  have q : word a = word (a-b) + word b := by
    rw [← BitVec.ofNat_add,Nat.sub_add_cancel e]
  rw [q,BitVec.add_sub_cancel,BitVec.toNat_ofNat]
  exact Nat.mod_eq_of_lt (Nat.lt_of_le_of_lt (Nat.sub_le a b) f)

def step (d : Image) := Direct.client0Loop1 scan.invoke d.w

theorem stepRun (r : Ready d) {s : K.State} (v : Core d s)
    {y : Nat} (hy : y+1 < d.h) (old : Filled d s.heap (y+1)) :
    ∃ t, step d (s.set 18 (y+1)) = some (.more t) ∧
      Direct.trial.agrees (inputs d s.heap (y+1)) ⟨1,t.heap⟩ ∧
      Core d t ∧ Filled d t.heap (y+2) := by
  obtain ⟨a,inv,agree,frame,filled⟩ := advance r v.frame hy old
  have b := bounds r hy
  have z := r.bounds
  let i := (y+1)*d.w
  let k := i*4
  have ei : i = y*d.w+d.w := Nat.succ_mul y d.w
  have ek : k = y*d.w*4+d.w*4 := by unfold k; omega
  have a1 : i % limit = i := Nat.mod_eq_of_lt (by unfold i; omega)
  have a2 : k % limit = k := Nat.mod_eq_of_lt (by unfold k i; omega)
  have a3 : k ≤ d.dst.len := by unfold k i; omega
  have a4 : i ≤ d.src.len := by unfold i; omega
  have a5 : d.w ≤ d.src.len-i := by unfold i; omega
  have a6 : (word k - word (d.w*4)).toNat = y*d.w*4 := by
    rw [diff (by omega) (by omega)];omega
  have a7 : y*d.w*4 ≤ k := by omega
  have a8 : d.w*4 ≤ d.dst.len-k := by unfold k i; omega
  have a9 : k-y*d.w*4 = d.w*4 := by omega
  have pack (u : K.State) (e : u.heap = s.heap)
      (g : u.views 26 = ⟨d.src.base+i,d.w⟩)
      (h : u.views 27 = ⟨d.dst.base+y*d.w*4,d.w*4⟩)
      (j : u.views 28 = ⟨d.dst.base+k,d.w*4⟩) :
      scan.invoke (K.actual u [26,27,28]) = some ⟨1,a⟩ := by
    suffices K.actual u [26,27,28] = inputs d s.heap (y+1) by rw [this];exact inv
    unfold K.actual inputs
    congr 1
    · funext n
      match n with
      | 0 => exact g
      | 1 => exact h
      | 2 => exact j
      | n+3 => rfl
  dsimp only [k,i] at a1 a2 a3 a4 a5 a6 a7 a8 a9 pack
  simp [step,Direct.client0Loop1,Direct.client0Loop1Steps,
    K.check,K.accepts,K.seq,K.follow,K.set,K.State.set,K.part,K.State.bindView,K.aliasView,
    K.get,K.lit,K.times,K.minus,K.binary,
    v.width,v.stride,v.source,v.dest,a1,a2,a3,a4,a5,a6,a7,a8,a9,-BitVec.toNat_sub]
  unfold K.call
  rw [pack]
  · simp [K.branch,K.eq,K.cmp,K.State.set]
    refine ⟨_,rfl,agree,⟨v.width,v.height,v.stride,v.source,v.dest,frame⟩,filled⟩
  all_goals rfl

end Table

namespace Table
variable {d : Image} {s : K.State} {i : Nat}

def q (d : Image) (i : Nat) : Arm.Q :=
  Prefix.carry (inputs d d.initial 0) i

theorem value (r : Ready d) (hi : i ≤ d.w) (c : Nat) (hc : c < 4) :
    (q d i).get c = total d i 1 c := by
  have := r.bounds
  unfold q
  rw [row_sum r (fun _ _ => rfl) (by omega) _ _ hi hc]
  simp [total,sum]

structure Head (d : Image) (i : Nat) (s : K.State) : Prop extends Core d s where
  head : s.views 7 = ⟨d.dst.base,d.w*4⟩
  j : s.locals 12 = i
  size : s.locals 13 = d.w*4
  cursor : s.locals 14 = 4*i
  a : s.locals 8 = (q d i).a.toNat
  b : s.locals 9 = (q d i).b.toNat
  c : s.locals 10 = (q d i).c.toNat
  e : s.locals 11 = (q d i).d.toNat
  before : ∀ x, x < i → ∀ c, c < 4 → cell s.heap d.dst d.w x 0 c = total d (x+1) 1 c

def update (d : Image) (i : Nat) (s : K.State) :=
  Arm.save s.heap (d.dst.base+4*i) (q d (i+1))

theorem effect (r : Ready d) (h : Head d i s) (hi : i < d.w) :
    Frame d (update d i s) ∧
    ∀ x, x < i+1 → ∀ c, c < 4 → cell (update d i s) d.dst d.w x 0 c = total d (x+1) 1 c := by
  have := r.bounds
  have other (p : Nat) (hp : p < d.dst.base+4*i ∨ d.dst.base+4*i+4 ≤ p) :
      update d i s p = s.heap p := by
    simp [update,Arm.save,write,show p ≠ d.dst.base+4*i by omega,
      show p ≠ d.dst.base+4*i+1 by omega,show p ≠ d.dst.base+4*i+2 by omega,
      show p ≠ d.dst.base+4*i+3 by omega]
  constructor
  · intro p hp
    rw [other p (by omega)]
    exact h.frame p hp
  intro x hx c hc
  by_cases e : x = i
  · subst x
    rw [← value r hi c hc]
    match c with
    | 0 | 1 | 2 | 3 => simp [cell,update,Arm.save,write,Arm.Q.get,Nat.add_assoc]
    | _+4 => omega
  · unfold cell
    rw [other _ (by simp; omega)]
    exact h.before x (by omega) c hc

theorem firstStep (r : Ready d) (h : Head d i s) (hi : i < d.w) :
    ∃ t, Direct.client0Loop0 scan.invoke d.w s = some (.more t) ∧ Head d (i+1) t := by
  obtain ⟨frame,values⟩ := effect r h hi
  have := r.bounds
  have src : s.heap (d.src.base+i) = d.initial (d.src.base+i) := r.input h.frame (by omega)
  have shift (x : Word) (n : Nat) : BitVec.ofNat 32 (x.toNat >>> n) = x >>> n := by
    rw [← BitVec.toNat_ushiftRight];simp [-BitVec.toNat_ushiftRight]
  have plus (k : Nat) (hk : k < 4) := Prefix.indexPlus (4*i) k (by omega)
  have idx := Prefix.indexPlus i 1 (by omega)
  have b (k : Nat) (hk : k < 4) : 4*i+k < d.w*4 := by omega
  simp [Direct.client0Loop0,Direct.client0Loop0Steps,show 4*i ≤ d.w*4 by omega,show 4*i+4 < limit by omega,
    show i < d.src.len by omega,show 4*i < d.w*4 by omega,
    b 1 (by decide), b 2 (by decide), b 3 (by decide),K.check,K.accepts,K.seq,K.set,K.follow,
    K.cmp,K.le,K.read,K.store,K.get,K.plus,K.add,K.binary,K.mask,K.lit,K.shr,K.bounded,
    K.State.set,h.size,h.cursor,h.source,h.head,h.j,h.a,h.b,h.c,h.e,
    plus 1 (by decide),plus 2 (by decide),plus 3 (by decide),idx,src,-BitVec.toNat_add]
  refine ⟨⟨h.width,h.height,h.stride,h.source,h.dest,?_⟩,h.head,
    rfl,h.size,by change 4*i+4=4*(i+1); omega,?_,?_,?_,?_,?_⟩
  all_goals
    simp [q,Prefix.carry,Prefix.push,Prefix.pixel,Prefix.add,Prefix.channels,inputs,word,
      shift,-BitVec.toNat_add,-BitVec.toNat_and,-BitVec.toNat_ushiftRight,Nat.add_assoc,
      update,Arm.save] at frame values ⊢
  all_goals assumption
end Table

namespace Table
variable {d : Image} {s : K.State}

def cond := K.le (K.lit 4) (K.sub (K.get 13) (K.get 14))

theorem firstRow (r : Ready d) (h : Head d 0 s) :
    ∃ t, K.loop cond (Direct.client0Loop0 scan.invoke d.w) d.w s = some (.more t) ∧
      Core d t ∧ Filled d t.heap 1 := by
  have guard (i : Nat) (u : K.State) (ok : Head d i u) (hi : i ≤ d.w) :
      cond u = some (decide (i+1 ≤ d.w)) := by
    simp [cond,K.le,K.lit,K.get,K.sub,K.cmp,K.binary,ok.cursor,ok.size,
      show 4*i ≤ d.w*4 by omega]
    omega
  obtain ⟨j,t,exec,head,lo,hi⟩ :=
    Prefix.runLoop d.w 1 cond (Direct.client0Loop0 scan.invoke d.w)
      (Head d) (by decide) guard (fun _ _ ok hi => firstStep r ok hi)
      d.w 0 s h (by omega) (by omega)
  refine ⟨t,exec,head.toCore,?_⟩
  intro y hy x hx c hc
  have : y=0 := by omega
  subst y
  exact head.before x (by omega) c hc

-- Every step in this derivation witnesses the actual invocation and
-- its agreement on the whole heap. No step for the initial row.
inductive Chain (d : Image) : Nat → Nat → K.State → K.State → Prop where
  | stop (i : Nat) (s : K.State) : Chain d i 0 s s
  | next {i n : Nat} {s t u : K.State}
      (run : step d (s.set 18 i) = some (.more t))
      (agrees : Direct.trial.agrees (inputs d s.heap i) ⟨1,t.heap⟩)
      (more : Chain d (i+1) n t u) : Chain d i (n+1) s u

theorem rows (r : Ready d) (n i : Nat) (eq : i+n=d.h) (pos : 0<i)
    (v : Core d s) (old : Filled d s.heap i) :
    ∃ u, K.iterations 18 (step d) i n s = some (.more u) ∧
      Chain d i n s u ∧ Core d u ∧ Filled d u.heap d.h := by
  induction n generalizing i s with
  | zero =>
    rw [Nat.add_zero] at eq
    exact ⟨s,rfl,.stop i s,v,eq ▸ old⟩
  | succ n ih =>
    cases i with
    | zero => omega
    | succ y =>
      obtain ⟨t,e,a,g,f⟩ := stepRun r v (y:=y) (by omega) old
      obtain ⟨u,k,l,m,b⟩ := ih (y+2) (by omega) (by omega) g f
      exact ⟨u,by simp only [K.iterations,e,K.follow]; exact k,.next e a l,m,b⟩

def start (d : Image) : K.State :=
  ⟨fun i => if i=3 then d.dst else if i=2 then d.src else ⟨0,0⟩, d.initial,
    fun i => if i=0 then d.w else if i=1 then d.h else 0⟩

def code (d : Image) := Direct.client0Code scan.invoke d.w
def init (d : Image) := ((code d).drop 5).take 10

theorem headInit (r : Ready d) (s : K.State)
    (a : s.locals 0=d.w) (b : s.locals 1=d.h)
    (v : s.views=(start d).views) (m : s.heap=d.initial) :
    ∃ t, K.seq (init d) s = some (.more t) ∧ Head d 0 t := by
  have := r.bounds
  have e : d.w*4 % limit = d.w*4 := Nat.mod_eq_of_lt (by omega)
  simp [init,code,Direct.client0Code,K.seq,K.follow,K.lit,K.get,K.times,K.binary,K.set,
    K.State.set,K.part,K.aliasView,K.State.bindView,K.len,a,v,start,e,show d.w*4 ≤ d.dst.len by omega]
  exact ⟨⟨a,b,rfl,rfl,rfl,fun p _ => congrFun m p⟩,rfl,rfl,rfl,rfl,rfl,rfl,rfl,rfl,by
    intro x hx; omega⟩
end Table

namespace Table
variable {d : Image}

theorem splice (xs ys : List K.Cmd) (s : K.State) :
    K.seq (xs ++ ys) s = K.follow (K.seq ys) (K.seq xs s) := by
  induction xs generalizing s with
  | nil => rfl
  | cons x xs ih =>
    simp only [List.cons_append,K.seq]
    cases x s with
    | none => rfl
    | some r => cases r with
      | done => rfl
      | more u => exact ih u

def gate (j bad : Nat) : List K.Cmd := [
  K.putFlag j (K.eq (K.get 0) (K.lit 0)),
  K.branch (K.invert (K.flag j)) (K.seq [K.putFlag j (K.eq (K.get 1) (K.lit 0))]) (K.seq []),
  K.branch (K.invert (K.flag j)) (K.seq [K.putFlag j
    (K.lt (K.lit 1073741823) (K.wideTimes (K.get 0) (K.get 1)))]) (K.seq []),
  K.branch (K.flag j) (K.seq [K.ret (K.lit bad)]) (K.seq [])]

theorem dimensions (s : K.State) (j bad : Nat) (hj : 1<j)
    (a : s.locals 0 < limit) (b : s.locals 1 < limit) :
    K.seq (gate j bad) s = if 0<s.locals 0 ∧ 0<s.locals 1 ∧ s.locals 0*s.locals 1 ≤ 1073741823
      then some (.more (s.set j 0)) else some (.done ⟨bad,s.heap⟩) := by
  have l : 0 ≠ j := by omega
  have m : 1 ≠ j := by omega
  simp [gate,K.seq,K.branch,K.follow,K.putFlag,K.eq,K.cmp,K.get,K.lit,K.invert,K.ret,
    K.flag,K.wideTimes,K.binary,K.lt,K.State.set]
  by_cases x : s.locals 0=0
  · simp [x]
  by_cases y : s.locals 1=0
  · simp [x,y]
  have w : 0<s.locals 0 := by omega
  have h : 0<s.locals 1 := by omega
  by_cases z : 1073741823 < s.locals 0*s.locals 1
  · simp [x,y,w,h,l,m,wide a b,z,Nat.not_le_of_lt z]
  · simp [x,y,w,h,l,m,wide a b,z,Nat.le_of_not_lt z]
    funext i; split <;> simp_all

def after (d : Image) : List K.Cmd := [K.loop cond (Direct.client0Loop0 scan.invoke d.w) d.w,
  K.counted 18 (K.lit 1) (K.get 1) (step d),K.ret (K.lit 1)]

def checkSize (d : Image) := ((code d).drop 4).take 1

theorem layout (d : Image) : code d =
    gate 4 0 ++ (checkSize d ++ (init d ++ after d)) := by rfl

def Reached (d : Image) (a : Heap) :=
  ∃ u s t, K.seq (init d) ((start d).set 4 0) = some (.more u) ∧
    K.loop cond (Direct.client0Loop0 scan.invoke d.w) d.w u = some (.more s) ∧
    Chain d 1 (d.h-1) s t ∧ Filled d s.heap 1 ∧ t.heap=a

theorem complete (r : Ready d) :
    ∃ a, K.seq (init d ++ after d) ((start d).set 4 0) = some (.done ⟨1,a⟩) ∧
      Reached d a ∧ Frame d a ∧ Filled d a d.h := by
  obtain ⟨t,e,g⟩ := headInit r ((start d).set 4 0) rfl rfl rfl rfl
  obtain ⟨s,loopDone,v,first⟩ := firstRow r g
  have := r.bounds
  obtain ⟨u,it,c,f,b⟩ := rows r (d.h-1) 1 (by omega) (by decide) v first
  refine ⟨u.heap,?_,⟨t,s,u,e,loopDone,c,first,rfl⟩,f.frame,b⟩
  rw [Prefix.append _ e]
  simp only [after,K.seq,loopDone,K.follow]
  simp [K.counted,K.get,K.lit,v.height,it,K.ret]

-- Factor the quoted program with only one supplied hook, in the
-- counted loop. Close every other potential call with a failing hook.
def absent : K.Hook := fun _ => none
theorem oneSite (h : K.Hook) (fuel : Nat) :
    Direct.client0Code h fuel =
      (Direct.client0Code absent fuel).take 16 ++ [
        K.counted 18 (K.lit 1) (K.get 1) (Direct.client0Loop1 h fuel),
        K.ret (K.lit 1)] ∧
    Direct.client0Loop1Steps h fuel =
      (Direct.client0Loop1Steps absent fuel).take 10 ++
        [K.call h 29 [26,27,28]] ++ (Direct.client0Loop1Steps absent fuel).drop 11 ∧
    Direct.client0Loop1 h fuel = K.check [] (K.seq (Direct.client0Loop1Steps h fuel)) ∧
    Direct.client1Code h fuel = Direct.client1Code absent fuel :=
  ⟨rfl,rfl,rfl,rfl⟩

theorem makerArgs (d : Image) :
    Direct.client0.start [.scalar d.w,.scalar d.h,.read d.src,.edit d.dst] d.initial =
      some (start d) := by
  unfold K.Client.start start
  simp only [show [K.Arg.scalar d.w,.scalar d.h,.read d.src,.edit d.dst].map K.Arg.mode ==
    Direct.client0.params from rfl,ite_true,Option.some.injEq,K.State.mk.injEq,true_and]
  constructor <;> funext i <;> match i with
    | 0 | 1 | 2 | 3 | _+4 => rfl

def construct (d : Image) := Direct.client0.run scan d.w (start d)

theorem build (z : ABI d) :
    (shape d → ∃ a, construct d = some (.done ⟨1,a⟩) ∧
      Reached d a ∧ Frame d a ∧ Filled d a d.h) ∧
    (¬shape d → construct d = some (.done ⟨0,d.initial⟩)) := by
  change (shape d → ∃ a, K.seq (code d) (start d) = _ ∧ _) ∧
    (¬shape d → K.seq (code d) (start d) = _)
  rw [layout,splice,dimensions _ _ _ (by decide) z.w z.h]
  change (shape d → _) ∧ (¬shape d → _)
  by_cases h : dims d.w d.h
  · have e : d.w*d.h%limit = d.w*d.h := Nat.mod_eq_of_lt (by
      have := h.2.2;unfold limit;omega)
    have p : d.src.len*4 % limit = d.src.len*4 ∨ d.src.len≠d.w*d.h := by
      by_cases hn : d.src.len=d.w*d.h
      · left; exact Nat.mod_eq_of_lt (by have := h.2.2;unfold limit;omega)
      · exact .inr hn
    have g : 0<(start d).locals 0 ∧ 0<(start d).locals 1 ∧
        (start d).locals 0*(start d).locals 1 ≤ 1073741823 := h
    rw [ite_eq_left g,K.follow,splice]
    by_cases hs : d.src.len=d.w*d.h
    · have m := p.resolve_right (fun q => q hs)
      by_cases ht : d.dst.len=d.src.len*4
      · have ok : shape d := ⟨h,hs,ht⟩
        refine ⟨fun _ => ?_,fun bad => False.elim (bad ok)⟩
        have pass : K.seq (checkSize d) ((start d).set 4 0) = some (.more ((start d).set 4 0)) := by
          simp [checkSize,code,Direct.client0Code,K.seq,K.follow,K.branch,K.disj,K.ne,
            K.get,K.len,K.lit,K.cmp,K.binary,K.times,K.State.set,start,e,hs,ht,hs ▸ m]
        rw [pass,K.follow]
        exact complete ⟨z,ok⟩
      · simp [shape,checkSize,code,Direct.client0Code,K.seq,K.follow,K.branch,K.disj,K.ne,
          K.get,K.len,K.cmp,K.binary,K.times,K.State.set,start,e,K.ret,K.lit,hs,hs ▸ m,hs ▸ ht]
    · simp [shape,hs,checkSize,code,Direct.client0Code,K.seq,K.follow,K.branch,K.disj,K.ne,
        K.get,K.len,K.cmp,K.binary,K.times,K.State.set,start,e,K.ret,K.lit]
  · have g : ¬ (0<(start d).locals 0 ∧ 0<(start d).locals 1 ∧
        (start d).locals 0*(start d).locals 1 ≤ 1073741823) := h
    rw [ite_eq_right g]
    simp [K.follow,shape,h,start]
end Table
