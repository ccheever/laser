-- The quoted commands are split at statement boundaries by definitional
-- equality. A single pixel lemma applies to all five copies in the source.
namespace Prefix
open Arm (Q)
variable {a : Input}

theorem append {s t : K.State} {xs : List K.Cmd} (ys : List K.Cmd)
    (h : K.seq xs s = some (.more t)) : K.seq (xs ++ ys) s = K.seq ys t := by
  induction xs generalizing s with
  | nil =>
    simp [K.seq] at h
    rw [h]; rfl
  | cons x xs ih =>
    simp only [List.cons_append,K.seq] at h ⊢
    cases hx : x s with
    | none => simp [hx,K.follow] at h
    | some r =>
      cases r with
      | done v => simp [hx,K.follow] at h
      | more u => simp [hx,K.follow] at h; exact ih h

structure Sums (s : K.State) (q : Q) : Prop where
  c0 : s.locals 3 = q.a.toNat
  c1 : s.locals 4 = q.b.toNat
  c2 : s.locals 5 = q.c.toNat
  c3 : s.locals 6 = q.d.toNat

structure Row (a : Input) (i : Nat) (s : K.State) : Prop where
  views : s.views = a.views
  heap : s.heap = output a i
  sums : Sums s (carry a i)

def accum (x : Nat) : List K.Cmd := [
  K.set 3 (K.plus (K.get 3) (K.mask (K.get x) (K.lit 255))),
  K.set 4 (K.plus (K.get 4) (K.mask (K.shr (K.get x) (K.lit 8)) (K.lit 255))),
  K.set 5 (K.plus (K.get 5) (K.mask (K.shr (K.get x) (K.lit 16)) (K.lit 255))),
  K.set 6 (K.plus (K.get 6) (K.shr (K.get x) (K.lit 24)))]

theorem update (s : K.State) (v : Q) (p : Word) (x : Nat)
    (hs : Sums s v) (hx : s.locals x = p.toNat) (high : 7 ≤ x) :
    ∃ t, K.seq (accum x) s = some (.more t) ∧ Sums t (push v p) ∧
      t.heap = s.heap ∧ t.views = s.views ∧ ∀ k, 7 ≤ k → t.locals k = s.locals k := by
  let q := push v p
  let t := (((s.set 3 q.a.toNat).set 4 q.b.toNat).set 5 q.c.toNat).set 6 q.d.toNat
  refine ⟨t,?_,⟨rfl,rfl,rfl,rfl⟩,rfl,rfl,?_⟩
  · have h3 : x ≠ 3 := by omega
    have h4 : x ≠ 4 := by omega
    have h5 : x ≠ 5 := by omega
    have shift (n : Nat) : BitVec.ofNat 32 (p.toNat >>> n) = p >>> n := by
      rw [← BitVec.toNat_ushiftRight];simp [-BitVec.toNat_ushiftRight]
    simp [accum,K.seq,K.set,K.follow,K.get,K.plus,K.binary,K.mask,K.lit,K.shr,
      K.State.set,h3,h4,h5,hx,hs.c0,hs.c1,hs.c2,hs.c3,t,q,push,add,channels,
      word,shift,-BitVec.toNat_add,-BitVec.toNat_and,-BitVec.toNat_ushiftRight]
  · intro k hk
    simp [t,K.State.set,show k ≠ 3 by omega,show k ≠ 4 by omega,
      show k ≠ 5 by omega,show k ≠ 6 by omega]

def commit (d j : Nat) : List K.Cmd := [
  K.read j 1 (K.get d),
  K.set (j+1) (K.get j),
  K.read (j+2) 1 (K.add (K.get d) (K.lit 1)),
  K.set (j+3) (K.get (j+2)),
  K.read (j+4) 1 (K.add (K.get d) (K.lit 2)),
  K.set (j+5) (K.get (j+4)),
  K.read (j+6) 1 (K.add (K.get d) (K.lit 3)),
  K.set (j+7) (K.get (j+6)),
  K.store 2 (K.get d) (K.plus (K.get (j+1)) (K.get 3)),
  K.store 2 (K.plus (K.get d) (K.lit 1)) (K.plus (K.get (j+3)) (K.get 4)),
  K.store 2 (K.plus (K.get d) (K.lit 2)) (K.plus (K.get (j+5)) (K.get 5)),
  K.store 2 (K.plus (K.get d) (K.lit 3)) (K.plus (K.get (j+7)) (K.get 6))]

theorem indexPlus (i k : Nat) (hi : i+k < limit) :
    (word i + word k).toNat = i+k := by
  rw [← BitVec.ofNat_add, BitVec.toNat_ofNat]
  exact Nat.mod_eq_of_lt hi

theorem storePixel (ctx : Ready a) (i d j : Nat) (s : K.State)
    (hi : i < (a.views 0).len) (hd : s.locals d = 4*i) (small : d < j) (big : 17 ≤ j)
    (hs : Sums s (carry a (i+1))) (hv : s.views = a.views) (hh : s.heap = output a i) :
    ∃ t, K.seq (commit d j) s = some (.more t) ∧ Row a (i+1) t ∧
      ∀ k, k < 17 → t.locals k = s.locals k := by
  let q := prev a i
  let u := (s.set j q.a.toNat).set (j+1) q.a.toNat
  let v := (u.set (j+2) q.b.toNat).set (j+3) q.b.toNat
  let w := (v.set (j+4) q.c.toNat).set (j+5) q.c.toNat
  let y := (w.set (j+6) q.d.toNat).set (j+7) q.d.toNat
  let t := {y with heap := output a (i+1)}
  have keep (k : Nat) (h : k < j) : t.locals k = s.locals k := by
    simp [t,y,w,v,u,K.State.set,show k ≠ j by omega,show k ≠ j+1 by omega,
      show k ≠ j+2 by omega,show k ≠ j+3 by omega,show k ≠ j+4 by omega,
      show k ≠ j+5 by omega,show k ≠ j+6 by omega,show k ≠ j+7 by omega]
  refine ⟨t,?_,⟨hv,rfl,⟨(keep 3 (by omega)).trans hs.c0,(keep 4 (by omega)).trans hs.c1,
    (keep 5 (by omega)).trans hs.c2,(keep 6 (by omega)).trans hs.c3⟩⟩,fun k _ => keep k (by omega)⟩
  have lens := lengths ctx
  have b (k : Nat) (hk : k < 4) : 4*i+k < limit := by unfold limit;omega
  have r (k : Nat) (hk : k < 4) : 4*i+k < (a.views 1).len := by omega
  have e (k : Nat) (hk : k < 4) := shared ctx i 1 (4*i+k) (by omega) (by decide) (r k hk)
  have e0 := e 0 (by decide)
  simp at e0
  have wrap (k : Nat) (hk : k < 4) := indexPlus (4*i) k (b k hk)
  have z (k : Nat) (hk : k < 4) : 4*i+k < (a.views 2).len := by omega
  have r0 : 4*i < (a.views 1).len := by omega
  have z0 : 4*i < (a.views 2).len := by omega
  have clean (k : Nat) (hk : k < j) (n : Nat) : k ≠ j+n := by omega
  have d0 : d ≠ j := by omega
  simp [commit,K.seq,K.read,K.store,K.follow,K.set,K.get,K.add,K.plus,K.lit,
    K.binary,K.State.set,K.bounded,hv,hh,hd,hs.c0,hs.c1,hs.c2,hs.c3,
    e0,e 1 (by decide),e 2 (by decide),e 3 (by decide),
    r0,r 1 (by decide),r 2 (by decide),r 3 (by decide),
    b 1 (by decide),b 2 (by decide),b 3 (by decide),
    z0,z 1 (by decide),z 2 (by decide),z 3 (by decide),
    d0,clean d small,
    wrap 1 (by decide),wrap 2 (by decide),wrap 3 (by decide),
    t,y,w,v,u,q,prev,Arm.fetch,addr,output,Arm.save,add,-BitVec.toNat_add]
  have left (k : Nat) (hk : k < 7) : j ≠ k := by omega
  have right (k : Nat) (hk : k < 7) : k ≠ j := by omega
  simp (disch := omega) [left,right,word,Nat.add_assoc,-BitVec.toNat_add]

def applyPixel (x d j : Nat) := accum x ++ commit d j
def kept (s t : K.State) := ∀ k, 7 ≤ k → k < 17 → t.locals k = s.locals k

theorem oneStep (ctx : Ready a) (i x d j : Nat) (s : K.State)
    (h : Row a i s) (hi : i < (a.views 0).len)
    (hp : s.locals x = (pixel a i).toNat) (hx : 7 ≤ x) (hd : s.locals d = 4*i)
    (low : 7 ≤ d) (small : d < j) (big : 17 ≤ j) :
    ∃ t, K.seq (applyPixel x d j) s = some (.more t) ∧ Row a (i+1) t ∧ kept s t := by
  obtain ⟨u,run,sums,mem,views,ku⟩ := update s _ _ _ h.sums hp hx
  obtain ⟨t,hc,ht,kt⟩ := storePixel ctx i d j u hi ((ku d low).trans hd) small big
    sums (views.trans h.views) (mem.trans h.heap)
  exact ⟨t,(append _ run).trans hc,ht,fun k l r => (kt k r).trans (ku k l)⟩

structure Cursor (a : Input) (i : Nat) (s : K.State) : Prop extends Row a i s where
  src : s.locals 7 = i
  dst : s.locals 8 = 4*i

def preload : List K.Cmd := [
  K.read 9 0 (K.get 7), K.set 10 (K.get 9),
  K.read 11 0 (K.add (K.get 7) (K.lit 1)), K.set 12 (K.get 11),
  K.read 13 0 (K.add (K.get 7) (K.lit 2)), K.set 14 (K.get 13),
  K.read 15 0 (K.add (K.get 7) (K.lit 3)), K.set 16 (K.get 15)]

structure Loaded (a : Input) (i : Nat) (s : K.State) : Prop where
  src : s.locals 7 = i
  dst : s.locals 8 = 4*i
  p : s.locals 10 = (pixel a i).toNat
  q : s.locals 12 = (pixel a (i+1)).toNat
  r : s.locals 14 = (pixel a (i+2)).toNat
  u : s.locals 16 = (pixel a (i+3)).toNat

theorem fetchPixels (ctx : Ready a) (i : Nat) (s : K.State) (c : Cursor a i s)
    (hi : i+4 ≤ (a.views 0).len) :
    ∃ t, K.seq preload s = some (.more t) ∧ Row a i t ∧ Loaded a i t := by
  let get := fun (u : K.State) j k =>
    (u.set j (pixel a k).toNat).set (j+1) (pixel a k).toNat
  let t := get (get (get (get s 9 i) 11 (i+1)) 13 (i+2)) 15 (i+3)
  refine ⟨t,?_,⟨c.views,c.heap,⟨c.sums.c0,c.sums.c1,c.sums.c2,c.sums.c3⟩⟩,
    ⟨c.src,c.dst,rfl,rfl,rfl,rfl⟩⟩
  have lens := lengths ctx
  have bound (k : Nat) (hk : k < 4) : i+k < limit := by unfold limit;omega
  have ok (k : Nat) (hk : k < 4) : i+k < (a.views 0).len := by omega
  have ok0 : i < (a.views 0).len := by omega
  have read (k : Nat) (hk : k < 4) := shared ctx i 0 (i+k) (by omega) (by decide) (ok k hk)
  have r0 := read 0 (by decide)
  simp at r0
  simp [preload,K.seq,K.follow,K.set,K.get,K.lit,K.read,K.add,K.binary,K.bounded,
    K.State.set,c.src,c.views,c.heap,t,get,pixel,ok0,ok 1 (by decide),ok 2 (by decide),
    ok 3 (by decide),bound 1 (by decide),bound 2 (by decide),bound 3 (by decide),
    r0,read 1 (by decide),read 2 (by decide),read 3 (by decide)]

def block (k x d : Nat) :=
  K.set d (K.add (K.get 8) (K.lit (4*k))) :: applyPixel x d (d+1)

theorem blockStep (ctx : Ready a) (i k x d : Nat) (s : K.State)
    (h : Row a (i+k) s) (l : Loaded a i s) (hi : i+k < (a.views 0).len)
    (hp : s.locals x = (pixel a (i+k)).toNat) (hx : 7 ≤ x) (hx' : x < 17) (hd : 17 ≤ d) :
    ∃ t, K.seq (block k x d) s = some (.more t) ∧ Row a (i+k+1) t ∧ Loaded a i t := by
  let u := s.set d (4*(i+k))
  have ku (m : Nat) (hm : m < 17) : u.locals m = s.locals m := by
    simp [u,K.State.set,show m ≠ d by omega]
  have hu : Row a (i+k) u := ⟨h.views,h.heap,⟨(ku 3 (by decide)).trans h.sums.c0,
    (ku 4 (by decide)).trans h.sums.c1,(ku 5 (by decide)).trans h.sums.c2,
    (ku 6 (by decide)).trans h.sums.c3⟩⟩
  obtain ⟨t,run,ht,kt⟩ := oneStep ctx (i+k) x d (d+1) u hu hi ((ku x hx').trans hp)
    hx (by simp [u,K.State.set]) (by omega) (by omega) (by omega)
  have keep (m : Nat) (lo : 7 ≤ m) (up : m < 17) := (kt m lo up).trans (ku m up)
  refine ⟨t,?_,ht,⟨(keep 7 (by decide) (by decide)).trans l.src,
    (keep 8 (by decide) (by decide)).trans l.dst,(keep 10 (by decide) (by decide)).trans l.p,
    (keep 12 (by decide) (by decide)).trans l.q,(keep 14 (by decide) (by decide)).trans l.r,
    (keep 16 (by decide) (by decide)).trans l.u⟩⟩
  have lens := lengths ctx
  have bound : 4*i+4*k < limit := by unfold limit;omega
  have next : K.set d (K.add (K.get 8) (K.lit (4*k))) s = some (.more u) := by
    simp [K.set,K.get,K.add,K.lit,K.binary,K.bounded,l.dst,bound,u,Nat.mul_add]
  simp only [block,K.seq,next,K.follow]
  exact run

def groups := preload ++ (block 0 10 17 ++ (block 1 12 26 ++ (block 2 14 35 ++
  (block 3 16 44 ++ [K.set 7 (K.plus (K.get 7) (K.lit 4)),K.set 8 (K.add (K.get 8) (K.lit 16))]))))

theorem fourPixels (ctx : Ready a) (i : Nat) (s : K.State) (c : Cursor a i s)
    (hi : i+4 ≤ (a.views 0).len) :
    ∃ t, K.seq groups s = some (.more t) ∧ Cursor a (i+4) t := by
  obtain ⟨s0,r0,h0,l0⟩ := fetchPixels ctx i s c hi
  obtain ⟨s1,r1,h1,l1⟩ := blockStep ctx i 0 10 17 s0 h0 l0 (by omega) l0.p
    (by decide) (by decide) (by decide)
  obtain ⟨s2,r2,h2,l2⟩ := blockStep ctx i 1 12 26 s1 h1 l1 (by omega) l1.q
    (by decide) (by decide) (by decide)
  obtain ⟨s3,r3,h3,l3⟩ := blockStep ctx i 2 14 35 s2 h2 l2 (by omega) l2.r
    (by decide) (by decide) (by decide)
  obtain ⟨s4,r4,h4,l4⟩ := blockStep ctx i 3 16 44 s3 h3 l3 (by omega) l3.u
    (by decide) (by decide) (by decide)
  let t := (s4.set 7 (i+4)).set 8 (4*(i+4))
  refine ⟨t,?_,⟨⟨h4.views,h4.heap,⟨h4.sums.c0,h4.sums.c1,h4.sums.c2,h4.sums.c3⟩⟩,rfl,rfl⟩⟩
  rw [groups,append _ r0,append _ r1,append _ r2,append _ r3,append _ r4]
  have lens := lengths ctx
  have b : 4*i+16 < limit := by unfold limit;omega
  have b' : i+4 < limit := by unfold limit;omega
  simp [K.seq,K.set,K.get,K.lit,K.add,K.plus,K.binary,K.follow,K.bounded,K.State.set,l4.src,l4.dst,
    b,indexPlus i 4 b',-BitVec.toNat_add,t,show 4*(i+4)=4*i+16 by omega]

def lastRead := [K.read 53 0 (K.get 7),K.set 54 (K.get 53),K.set 7 (K.plus (K.get 7) (K.lit 1))]
def tail := lastRead ++ (applyPixel 54 8 55 ++ [K.set 8 (K.add (K.get 8) (K.lit 4))])

theorem tailPixel (ctx : Ready a) (i : Nat) (s : K.State) (c : Cursor a i s)
    (hi : i < (a.views 0).len) :
    ∃ t, K.seq tail s = some (.more t) ∧ Cursor a (i+1) t := by
  have lens := lengths ctx
  have b : i+1 < limit := by unfold limit;omega
  have b' : 4*i+4 < limit := by unfold limit;omega
  let x := (pixel a i).toNat
  let u := ((s.set 53 x).set 54 x).set 7 (i+1)
  have hu : Row a i u := ⟨c.views,c.heap,⟨c.sums.c0,c.sums.c1,c.sums.c2,c.sums.c3⟩⟩
  have start : K.seq lastRead s = some (.more u) := by
    simp [lastRead,K.seq,K.read,K.get,K.lit,K.set,K.plus,K.binary,K.follow,K.State.set,
      c.views,c.heap,c.src,hi,shared ctx i 0 i (by omega) (by decide) hi,indexPlus i 1 b,
      -BitVec.toNat_add,u,x,pixel]
  obtain ⟨v,run,hv,kv⟩ := oneStep ctx i 54 8 55 u hu hi rfl (by decide) c.dst
    (by decide) (by decide) (by decide)
  have src : v.locals 7 = i+1 := kv 7 (by decide) (by decide)
  have dst : v.locals 8 = 4*i := (kv 8 (by decide) (by decide)).trans c.dst
  refine ⟨v.set 8 (4*(i+1)),?_,⟨⟨hv.views,hv.heap,⟨hv.sums.c0,hv.sums.c1,
    hv.sums.c2,hv.sums.c3⟩⟩,src,rfl⟩⟩
  rw [tail,append _ start,append _ run]
  simp [K.seq,K.get,K.set,K.lit,K.add,K.binary,K.follow,K.bounded,dst,b',
    show 4*(i+1)=4*i+4 by omega]

-- A single progress rule for both source loops. Fuel bounds iterations,
-- including the case where the last test is false at zero fuel.
theorem runLoop (limit stride : Nat) (p : K.Pred) (body : K.Cmd)
    (rel : Nat → K.State → Prop) (positive : 0 < stride)
    (guard : ∀ i s, rel i s → i ≤ limit → p s = some (decide (i+stride ≤ limit)))
    (step : ∀ i s, rel i s → i+stride ≤ limit →
      ∃ t, body s = some (.more t) ∧ rel (i+stride) t)
    (fuel i : Nat) (s : K.State) (ok : rel i s) (hi : i ≤ limit) (hf : limit-i ≤ fuel) :
    ∃ j t, K.loop p body fuel s = some (.more t) ∧ rel j t ∧ j ≤ limit ∧ limit < j+stride := by
  induction fuel generalizing i s with
  | zero =>
    have h : ¬ i+stride ≤ limit := by omega
    exact ⟨i,s,by simp [K.loop,K.branch,guard i s ok hi,h,K.seq],ok,hi,by omega⟩
  | succ fuel ih =>
    by_cases h : i+stride ≤ limit
    · obtain ⟨u,hu,rel'⟩ := step i s ok h
      obtain ⟨j,t,r,ht,hj,hend⟩ := ih _ u rel' h (by omega)
      exact ⟨j,t,by simp [K.loop,K.branch,guard i s ok hi,h,hu,K.follow,r],ht,hj,hend⟩
    · exact ⟨i,s,by simp [K.loop,K.branch,guard i s ok hi,h,K.seq],ok,hi,by omega⟩

def gp := K.conj (K.le (K.lit 16) (K.sub (K.len 2) (K.get 8)))
  (K.le (K.lit 4) (K.sub (K.len 0) (K.get 7)))
def tp := K.conj (K.le (K.lit 4) (K.sub (K.len 2) (K.get 8))) (K.lt (K.get 7) (K.len 0))
def gb := K.check [K.le (K.get 8) (K.len 2),K.le (K.get 7) (K.len 0)] (K.seq groups)
def tb := K.check [K.le (K.get 8) (K.len 2)] (K.seq tail)

theorem firstLoop (ctx : Ready a) :
    ∃ j t, K.loop gp gb (a.views 0).len (K.start a) = some (.more t) ∧
      Cursor a j t ∧ j ≤ (a.views 0).len ∧ (a.views 0).len < j+4 := by
  have lens := lengths ctx
  refine runLoop _ _ _ _ (Cursor a) (by decide) ?_ ?_ _ 0 _
    ⟨⟨rfl,rfl,⟨rfl,rfl,rfl,rfl⟩⟩,rfl,rfl⟩ (by omega) (by omega)
  · intro i s c hi
    have h : 4*i ≤ (a.views 2).len := by omega
    have e : 16 ≤ (a.views 2).len-4*i ↔ i+4 ≤ (a.views 0).len := by omega
    have e' : 4 ≤ (a.views 0).len-i ↔ i+4 ≤ (a.views 0).len := by omega
    by_cases take : i+4 ≤ (a.views 0).len <;>
      simp [gp,K.conj,K.le,K.cmp,K.sub,K.binary,K.lit,K.get,K.len,
        c.src,c.dst,c.views,h,hi,e,e',take]
  · intro i s c hi
    have h : 4*i ≤ (a.views 2).len := by omega
    have h' : i ≤ (a.views 0).len := by omega
    obtain ⟨t,r,ht⟩ := fourPixels ctx i s c hi
    exact ⟨t,by simp [gb,K.check,K.accepts,K.le,K.cmp,K.get,K.len,
      c.views,c.src,c.dst,h,h',r],ht⟩

theorem secondLoop (ctx : Ready a) (i : Nat) (s : K.State) (c : Cursor a i s)
    (hi : i ≤ (a.views 0).len) :
    ∃ t, K.loop tp tb (a.views 0).len s = some (.more t) ∧ Cursor a (a.views 0).len t := by
  have lens := lengths ctx
  have guard (j : Nat) (u : K.State) (d : Cursor a j u) (hj : j ≤ (a.views 0).len) :
      tp u = some (decide (j+1 ≤ (a.views 0).len)) := by
    have h : 4*j ≤ (a.views 2).len := by omega
    have e : 4 ≤ (a.views 2).len-4*j ↔ j < (a.views 0).len := by omega
    by_cases take : j < (a.views 0).len <;>
      simp [tp,K.conj,K.le,K.lt,K.cmp,K.sub,K.binary,K.lit,K.get,K.len,
        d.src,d.dst,d.views,h,e,take,Nat.succ_le_iff]
  have step (j : Nat) (u : K.State) (d : Cursor a j u) (hj : j+1 ≤ (a.views 0).len) :
      ∃ t, tb u = some (.more t) ∧ Cursor a (j+1) t := by
    have h : 4*j ≤ (a.views 2).len := by omega
    obtain ⟨t,r,ht⟩ := tailPixel ctx j u d hj
    exact ⟨t,by simp [tb,K.check,K.accepts,K.le,K.cmp,K.get,K.len,d.views,d.dst,h,r],ht⟩
  obtain ⟨j,t,r,ht,hj,hend⟩ := runLoop (a.views 0).len 1 tp tb (Cursor a) (by decide)
    guard step (a.views 0).len i s c hi (by omega)
  rw [show j = (a.views 0).len by omega] at ht
  exact ⟨t,r,ht⟩

def init := [K.set 3 (K.lit 0),K.set 4 (K.lit 0),K.set 5 (K.lit 0),
  K.set 6 (K.lit 0),K.set 7 (K.lit 0),K.set 8 (K.lit 0)]

-- Compare the command lists before evaluating them on an input. Otherwise
-- a changed source can force conversion to unfold both loops during replay.
theorem quoted (fuel : Nat) : Direct.trial.body fuel =
    K.seq (init ++ [K.loop gp gb fuel,K.loop tp tb fuel,K.ret (K.lit 1)]) := by
  simp only [Direct.trial,Direct.portable,init,gp,gb,tp,tb,groups,preload,block,tail,
    lastRead,applyPixel,commit,accum,List.cons_append,List.nil_append,Nat.reduceMul,Nat.reduceAdd]

theorem portable (ctx : Ready a) : ∃ fuel, Direct.trial.body fuel (K.start a) =
    some (.done (finish a)) := by
  obtain ⟨j,s,r,h,hi,_⟩ := firstLoop ctx
  obtain ⟨t,r',ht⟩ := secondLoop ctx j s h hi
  refine ⟨(a.views 0).len,?_⟩
  have reset : K.seq init (K.start a) = some (.more (K.start a)) := by
    simp [init,K.seq,K.follow,K.set,K.lit,K.State.set,K.start]
  rw [quoted,append _ reset]
  simp [K.seq,r,r',K.follow,K.ret,K.lit,finish,ht.heap]

theorem agrees (ctx : Ready a) : Direct.trial.agrees a (finish a) :=
  ⟨portable ctx,ops,decoded,machine ctx⟩

def expect (a : Input) : Answer := if shape a.views then finish a else ⟨0,a.heap⟩
theorem verified : Direct.ConnectedTo spec expect := by
  refine ⟨routes, ?_⟩
  intro a hv
  rw [forwarded]
  by_cases h : shape a.views
  · simp only [spec,expect,h,ite_true]
    exact agrees ⟨hv,h⟩
  · simp [spec,expect,h]

theorem equivalent : Direct.AllEdits := by
  have ok : Direct.trial.allows emptyInput := by
    have h := (routes.2.2 emptyInput (emptyValid _ (by decide))).2 rfl
    rwa [forwarded] at h
  refine ⟨by decide +kernel, ⟨emptyInput,ok⟩, ?_⟩
  intro a h
  refine ⟨finish a, agrees ⟨h.1, ?_⟩⟩
  have he := h.2
  simp [Direct.trial,K.accepts,K.start,K.lit,K.len,K.mul,K.binary,K.bounded,K.le,K.eq,K.cmp] at he
  unfold shape
  split at he <;> simp_all

-- A downstream proof can read a completed column without replaying any
-- instructions or opening the source loop.
theorem earlier (a : Input) (n p : Nat) (h : p < addr a 2 n) :
    output a (n+1) p = output a n p := by
  have ne (k : Nat) : p ≠ addr a 2 n + k := by omega
  have ne0 : p ≠ addr a 2 n := by omega
  simp [output,Arm.save,write,ne,ne0]

theorem column (a : Input) (i n : Nat) (h : i < n) :
    Arm.fetch (output a n) (addr a 2 i) = add (prev a i) (carry a (i+1)) := by
  induction n with
  | zero => omega
  | succ n ih =>
    by_cases e : i = n
    · subst i
      simp [output,Arm.save,Arm.fetch,write]
    have before (k : Nat) (hk : k < 4) : addr a 2 i + k < addr a 2 n := by
      unfold addr; omega
    have first : addr a 2 i < addr a 2 n := before 0 (by decide)
    rw [← ih (by omega)]
    simp only [Arm.fetch,earlier a n _ first,earlier a n _ (before 1 (by decide)),
      earlier a n _ (before 2 (by decide)),earlier a n _ (before 3 (by decide))]

theorem readResult (ctx : Ready a) (i : Nat) (h : i < (a.views 0).len) :
    Direct.trial.agrees a (expect a) ∧
    Arm.fetch (expect a).heap (addr a 2 i) = add (prev a i) (carry a (i+1)) := by
  simp only [expect,ctx.shape,ite_true]
  exact ⟨agrees ctx,column a i _ h⟩

#print axioms readResult
#print axioms equivalent
#print axioms verified
end Prefix
