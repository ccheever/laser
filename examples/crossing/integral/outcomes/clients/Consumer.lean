open Laser.Edit
set_option maxRecDepth 8192
set_option maxHeartbeats 2400000

namespace Table
variable {d : Image}

structure Request where
  l : Nat
  t : Nat
  r : Nat
  b : Nat
  c : Nat

def inRange (d : Image) (p : Request) :=
  dims d.w d.h ∧ d.dst.len = d.w*d.h*4 ∧ p.c < 4 ∧
    p.l ≤ p.r ∧ p.r ≤ d.w ∧ p.t ≤ p.b ∧ p.b ≤ d.h

structure Live (d : Image) (p : Request) : Prop where
  valid : inRange d p
  x : p.l < p.r
  y : p.t < p.b

def pos (d : Image) (x y c : Nat) := ((y-1)*d.w+x-1)*4+c
def edge (d : Image) (a : Heap) (x y c : Nat) :=
  if x=0 ∨ y=0 then (0 : Word) else a (d.dst.base+pos d x y c)
def lookup (d : Image) (a : Heap) (p : Request) :=
  edge d a p.r p.b p.c - edge d a p.l p.b p.c -
  edge d a p.r p.t p.c + edge d a p.l p.t p.c

theorem edgeValue {a : Heap} (f : Filled d a d.h) (x y c : Nat)
    (w : x ≤ d.w) (h : y ≤ d.h) (k : c < 4) : edge d a x y c = total d x y c := by
  cases y with
  | zero => simp [edge,total,sum]
  | succ y =>
    cases x with
    | zero =>
      have empty (z : Nat) : total d 0 z c = 0 := by
        induction z with
        | zero => rfl
        | succ n ih =>
          unfold total at *
          rw [sum,ih];rfl
      simp [edge,empty]
    | succ x =>
      have := f y h x w c k
      unfold cell at this
      simp only [edge,pos,Nat.add_sub_cancel,Nat.succ_ne_zero,or_self,ite_false,
        ← Nat.add_assoc]
      rw [show d.dst.base + (y*d.w+x)*4 + c = d.dst.base + 4*(y*d.w+x)+c by omega]
      exact this

theorem rectangle {a : Heap} (f : Filled d a d.h) {p : Request} (v : inRange d p) :
    lookup d a p = rect d p.l p.t p.r p.b p.c := by
  obtain ⟨_,_,hc,x,w,y,h⟩ := v
  unfold lookup
  rw [edgeValue f _ _ _ w h hc,edgeValue f _ _ _ (Nat.le_trans x w) h hc,
      edgeValue f _ _ _ w (Nat.le_trans y h) hc,
      edgeValue f _ _ _ (Nat.le_trans x w) (Nat.le_trans y h) hc,
      inclusion d _ _ _ _ _ x y]

theorem bound {x y c : Nat} (hx : 0<x) (w : x ≤ d.w) (hy : 0<y)
    (h : y ≤ d.h) (k : c < 4) (e : d.dst.len=d.w*d.h*4) :
    pos d x y c < d.dst.len ∧ (y-1)*d.w+x ≤ d.w*d.h := by
  have l := Nat.mul_le_mul_right d.w (show (y-1)+1 ≤ d.h by omega)
  rw [Nat.succ_mul,Nat.mul_comm d.h] at l
  unfold pos
  omega

theorem across {x y u c : Nat} (hx : 0<x) (hu : x≤u) :
    pos d u y c - (u-x)*4 = pos d x y c ∧ (u-x)*4 ≤ pos d u y c := by
  unfold pos
  omega

theorem upward {x y v c : Nat} (hx : 0<x) (hy : 0<y) (hv : y≤v) :
    pos d x v c - (v-y)*d.w*4 = pos d x y c ∧ (v-y)*d.w*4 ≤ pos d x v c := by
  have e : (v-1)*d.w = (y-1)*d.w+(v-y)*d.w := by
    rw [← Nat.add_mul,show y-1+(v-y)=v-1 by omega]
  unfold pos
  omega

def readAt (d : Image) (a : Heap) (p : Request) : K.State :=
  ⟨fun i => if i=2 then d.dst else ⟨0,0⟩,a,fun i => match i with
    | 0 => d.w | 1 => d.h | 3 => p.l | 4 => p.t | 5 => p.r | 6 => p.b | 7 => p.c | _ => 0⟩

def bad := 18446744073709551615
def lines := Direct.client1Code scan.invoke 0
def sizeTest := (lines.drop 4).take 1
def boundTest := (lines.drop 5).take 1
def emptyTest := (lines.drop 6).take 1
def corners := lines.drop 7
theorem readLayout : lines = gate 8 bad ++ (sizeTest ++ (boundTest ++ (emptyTest ++ corners))) := rfl
end Table

namespace Table
variable {d : Image} {p : Request}
theorem coords (v : Live d p) :
    0 < p.r ∧ 0 < p.b ∧ p.r < limit ∧ p.b < limit ∧ d.dst.len < limit := by
  obtain ⟨⟨w,h,n⟩,e,_,_,x,_,y⟩ := v.valid
  have := Nat.le_mul_of_pos_right d.w h
  have := Nat.le_mul_of_pos_left d.h w
  have := v.x
  have := v.y
  unfold limit
  omega

def Hor (p : Request) := (p.r-p.l)*4
def Ver (d : Image) (p : Request) := (p.b-p.t)*d.w*4
def Index (d : Image) (p : Request) := pos d p.r p.b p.c
def atCorner (d : Image) (a : Heap) (p : Request) :=
  (((readAt d a p).set 8 0).set 9 (Index d p)).set 10 (Hor p)

theorem indices (v : Live d p) (a : Heap) :
    K.seq (corners.take 2) ((readAt d a p).set 8 0) =
      some (.more (atCorner d a p)) := by
  obtain ⟨⟨w,h,n⟩,e,hc,lx,x,_,y⟩ := v.valid
  obtain ⟨hr,hb,lr,lb,ld⟩ := coords v
  obtain ⟨z,k⟩ := bound hr x hb y hc e
  unfold pos at z
  have := Nat.le_mul_of_pos_right d.w h
  have a1 := diff hb lb
  have a2 : (p.b-1)*d.w%limit=(p.b-1)*d.w := Nat.mod_eq_of_lt (by omega)
  have a3 := Prefix.indexPlus ((p.b-1)*d.w) p.r (by omega)
  have a4 := diff (show 1≤(p.b-1)*d.w+p.r by omega) (by omega)
  have a5 : ((p.b-1)*d.w+p.r-1)*4%limit = ((p.b-1)*d.w+p.r-1)*4 := Nat.mod_eq_of_lt (by omega)
  have a6 := Prefix.indexPlus (((p.b-1)*d.w+p.r-1)*4) p.c (by omega)
  have a7 := diff lx lr
  have a8 : (p.r-p.l)*4%limit=(p.r-p.l)*4 := Nat.mod_eq_of_lt (by omega)
  simp [corners,lines,Direct.client1Code,K.seq,K.set,K.follow,K.get,K.lit,K.plus,K.minus,
    K.times,K.binary,K.State.set,readAt,a1,a2,a3,a4,a5,a6,a7,a8,-BitVec.toNat_add,
    -BitVec.toNat_sub,atCorner,Index,pos,Hor]

theorem left (v : Live d p) (hl : 0<p.l) :
    (word (Index d p) - word (Hor p)).toNat = pos d p.l p.b p.c ∧
      pos d p.l p.b p.c < d.dst.len := by
  obtain ⟨_,e,k,l,w,_,h⟩ := v.valid
  obtain ⟨x,y,_,_,b⟩ := coords v
  have a := (bound x w y h k e).1
  have g := across (d:=d) (y:=p.b) (c:=p.c) hl l
  unfold Index Hor
  rw [diff g.2 (by omega)]
  exact ⟨g.1,by omega⟩

theorem top (v : Live d p) (ht : 0<p.t) :
    (word (Index d p) - word (Ver d p)).toNat = pos d p.r p.t p.c ∧
      pos d p.r p.t p.c < d.dst.len ∧
      ((p.b-p.t)*d.w)%limit=(p.b-p.t)*d.w ∧ Ver d p%limit=Ver d p := by
  obtain ⟨_,e,k,_,w,t,h⟩ := v.valid
  obtain ⟨x,y,_,_,b⟩ := coords v
  have a := (bound x w y h k e).1
  have g := upward (d:=d) (c:=p.c) x ht t
  unfold Index Ver
  rw [diff g.2 (by omega)]
  exact ⟨g.1,by omega,Nat.mod_eq_of_lt (by omega),Nat.mod_eq_of_lt (by omega)⟩

theorem diagonal (v : Live d p) (hl : 0<p.l) (ht : 0<p.t) :
    (word (pos d p.r p.t p.c) - word (Hor p)).toNat = pos d p.l p.t p.c ∧
      pos d p.l p.t p.c < d.dst.len := by
  have a := (top v ht).2.1
  have := coords v
  have g := across (d:=d) (y:=p.t) (c:=p.c) hl v.valid.2.2.2.1
  unfold Hor
  rw [diff g.2 (by omega)]
  exact ⟨g.1,by omega⟩
end Table

namespace Table
variable {d : Image} {p : Request}

theorem evaluate (v : Live d p) (a : Heap) :
    K.seq corners ((readAt d a p).set 8 0) = some (.done ⟨(lookup d a p).toNat,a⟩) := by
  obtain ⟨_,e,hc,_,w,t,h⟩ := v.valid
  obtain ⟨x,y,_,b,_⟩ := coords v
  have base := (bound x w y h hc e).1
  have nx : p.r ≠ 0 := by omega
  have ny : p.b ≠ 0 := by omega
  have i : Index d p < d.dst.len := base
  rw [show corners = corners.take 2 ++ corners.drop 2 by rfl,Prefix.append _ (indices v a)]
  simp [corners,lines,Direct.client1Code,atCorner,K.seq,K.get,K.lit,K.read,K.set,K.ret,
    K.follow,K.branch,K.ne,K.cmp,K.minus,K.times,K.plus,K.binary,K.State.set,readAt,i,
    -BitVec.toNat_add,-BitVec.toNat_sub]
  by_cases l : p.l = 0 <;> by_cases z : p.t = 0
  · simp [l,z,lookup,edge,nx,ny,Index]
  · have u := top v (by omega)
    unfold Ver at u
    simp [l,z,lookup,edge,nx,ny,diff t b,u.2.2.2,u.1,u.2.1,word,
      -BitVec.toNat_sub,-BitVec.toNat_add]
    rfl
  · have g := left v (by omega)
    simp [l,z,lookup,edge,nx,ny,g.1,g.2,word,-BitVec.toNat_sub,-BitVec.toNat_add]
    rfl
  · have g := left v (by omega)
    have u := top v (by omega)
    have k := diagonal v (by omega) (by omega)
    unfold Ver at u
    simp [l,z,lookup,edge,nx,ny,g.1,g.2,diff t b,u.2.2.2,u.1,u.2.1,k.1,k.2,word,
      -BitVec.toNat_sub,-BitVec.toNat_add]
    rfl
end Table

namespace Table
variable {d : Image} {p : Request}

def Offset (d : Image) (p : Request) := d.dst.len=d.w*d.h*4 ∧ p.c < 4
def Area (d : Image) (p : Request) := p.l ≤ p.r ∧ p.r ≤ d.w ∧ p.t ≤ p.b ∧ p.b ≤ d.h

def entry (d : Image) (a : Heap) (p : Request) := (readAt d a p).set 8 0
def stop (a : Heap) (n : Nat) := some (K.Result.done ⟨n,a⟩)

theorem sizeResult (a : Heap) (h : dims d.w d.h) :
    (Offset d p → K.seq sizeTest (entry d a p) = some (.more (entry d a p))) ∧
    (¬Offset d p → K.seq sizeTest (entry d a p) = stop a bad) := by
  have := h.2.2
  have e : d.w*d.h%limit = d.w*d.h := Nat.mod_eq_of_lt (by unfold limit;omega)
  have m : d.w*d.h*4%limit = d.w*d.h*4 := Nat.mod_eq_of_lt (by unfold limit;omega)
  simp [sizeTest,lines,Direct.client1Code,K.seq,K.follow,K.branch,K.disj,K.ne,K.lt,
    K.len,K.get,K.lit,K.cmp,K.times,K.binary,K.ret,entry,readAt,K.State.set,e,m,Offset,stop,bad]
  by_cases f : d.dst.len=d.w*d.h*4 <;> by_cases z : 3<p.c <;> simp [f,z] <;> omega

theorem areaResult (d : Image) (p : Request) (a : Heap) :
    (Area d p → K.seq boundTest (entry d a p) = some (.more (entry d a p))) ∧
    (¬Area d p → K.seq boundTest (entry d a p) = stop a bad) := by
  simp [boundTest,lines,Direct.client1Code,K.seq,K.follow,K.branch,K.disj,K.lt,
    K.get,K.lit,K.cmp,K.ret,entry,readAt,K.State.set,Area,stop,bad]
  by_cases a : p.r < p.l <;> by_cases b : d.w < p.r <;> by_cases c : p.b < p.t <;>
    by_cases e : d.h < p.b <;> simp [a,b,c,e] <;> omega

theorem last (v : inRange d p) (a : Heap) :
    K.seq (emptyTest ++ corners) (entry d a p) = stop a (lookup d a p).toNat := by
  rw [splice]
  have t : p.l = p.r ∨ p.t=p.b → lookup d a p=0 := by
    have neg (w : Word) : -w+w=0 := by
      simpa using BitVec.sub_add_cancel (0 : Word) w
    intro z
    cases z with
    | inl x => simp [lookup,x,neg]
    | inr y => unfold lookup;rw [y,BitVec.sub_eq_add_neg,BitVec.sub_eq_add_neg,
        BitVec.add_comm (edge d a p.r p.b p.c),BitVec.add_assoc _ (edge d a p.r p.b p.c) (-edge d a p.r p.b p.c),
        BitVec.add_comm _ (-edge d a p.r p.b p.c),neg];simp [neg]
  by_cases x : p.l=p.r
  · rw [t (.inl x)]
    simp [emptyTest,lines,Direct.client1Code,entry,K.seq,K.branch,K.follow,K.disj,K.eq,K.ret,
      K.get,K.lit,K.cmp,K.State.set,readAt,x,stop]
  by_cases y : p.t=p.b
  · rw [t (.inr y)]
    simp [emptyTest,lines,Direct.client1Code,entry,K.seq,K.branch,K.follow,K.disj,K.eq,K.ret,
      K.get,K.lit,K.cmp,K.State.set,readAt,y,stop]
  have pass : K.seq emptyTest (entry d a p) = some (.more (entry d a p)) := by
    simp [emptyTest,lines,Direct.client1Code,entry,K.seq,K.branch,K.follow,K.disj,K.eq,
      K.get,K.cmp,K.State.set,readAt,x,y]
  rw [pass,K.follow]
  have l := v.2.2.2.1
  have u := v.2.2.2.2.2.1
  exact evaluate ⟨v,by omega,by omega⟩ a

theorem readerArgs (d : Image) (a : Heap) (p : Request) :
    Direct.client1.start [.scalar d.w,.scalar d.h,.read d.dst,.scalar p.l,
      .scalar p.t,.scalar p.r,.scalar p.b,.scalar p.c] a = some (readAt d a p) := by
  unfold K.Client.start readAt
  simp only [show [K.Arg.scalar d.w,.scalar d.h,.read d.dst,.scalar p.l,.scalar p.t,
    .scalar p.r,.scalar p.b,.scalar p.c].map K.Arg.mode == Direct.client1.params from rfl,
    ite_true,Option.some.injEq,K.State.mk.injEq,true_and]
  constructor <;> funext i <;> match i with
    | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | _+8 => rfl

def query (d : Image) (a : Heap) (p : Request) := Direct.client1.run scan 0 (readAt d a p)

theorem inspect (w : d.w < limit) (hgt : d.h < limit) (a : Heap) (p : Request) :
    (inRange d p → query d a p = stop a (lookup d a p).toNat) ∧
    (¬inRange d p → query d a p = stop a bad) := by
  change (inRange d p → K.seq lines (readAt d a p) = _) ∧
    (¬inRange d p → K.seq lines (readAt d a p) = _)
  rw [readLayout,splice,dimensions _ _ _ (by decide) w hgt]
  by_cases h : dims d.w d.h
  · have g : 0<(readAt d a p).locals 0 ∧ 0<(readAt d a p).locals 1 ∧
        (readAt d a p).locals 0*(readAt d a p).locals 1 ≤ 1073741823 := h
    rw [ite_eq_left g,K.follow,splice]
    rw [show (readAt d a p).set 8 0 = entry d a p by rfl]
    by_cases m : Offset d p
    · rw [(sizeResult a h).1 m,K.follow,splice]
      by_cases b : Area d p
      · have v : inRange d p := ⟨h,m.1,m.2,b⟩
        rw [(areaResult d p a).1 b,K.follow]
        exact ⟨fun _ => last v a,fun n => False.elim (n v)⟩
      · rw [(areaResult d p a).2 b]
        exact ⟨fun v => False.elim (b v.2.2.2),fun _ => rfl⟩
    · rw [(sizeResult a h).2 m]
      exact ⟨fun v => False.elim (m ⟨v.2.1,v.2.2.1⟩),fun _ => rfl⟩
  · have g : ¬ (0<(readAt d a p).locals 0 ∧ 0<(readAt d a p).locals 1 ∧
        (readAt d a p).locals 0*(readAt d a p).locals 1 ≤ 1073741823) := h
    rw [ite_eq_right g]
    exact ⟨fun v => False.elim (h v.1),fun _ => rfl⟩
end Table

namespace Table
variable {d : Image}

-- Only table words must survive between the two public calls.
def retains (d : Image) (a b : Heap) :=
  ∀ i, i < d.dst.len → b (d.dst.base+i) = a (d.dst.base+i)

theorem replace (r : Ready d) {a b : Heap} (f : Filled d a d.h) (g : retains d a b) :
    Filled d b d.h := by
  intro y hy x hx c hc
  have := bounds r hy
  rw [← f y hy x hx c hc]
  unfold cell
  rw [Nat.add_assoc, g _ (by omega)]

theorem through (r : Ready d) :
    ∃ a, construct d = stop a 1 ∧ Frame d a ∧ Filled d a d.h ∧ Reached d a ∧
      ∀ b, retains d a b → ∀ p,
        (inRange d p → query d b p = stop b (rect d p.l p.t p.r p.b p.c).toNat) ∧
        (¬inRange d p → query d b p = stop b bad) := by
  obtain ⟨a,ok,reach,frame,data⟩ := (build r.toABI).1 r.ok
  refine ⟨a,ok,frame,data,reach,?_⟩
  intro b g p
  have result := inspect r.w r.h b p
  exact ⟨fun v => (result.1 v).trans (by rw [rectangle (replace r data g) v]),result.2⟩

-- The same statement through the mode-checked public argument packets.
-- A different total implementation must justify the very same outputs.
def maker (d : Image) := [K.Arg.scalar d.w,.scalar d.h,.read d.src,.edit d.dst]
def reader (d : Image) (p : Request) := [K.Arg.scalar d.w,.scalar d.h,.read d.dst,
  .scalar p.l,.scalar p.t,.scalar p.r,.scalar p.b,.scalar p.c]

theorem application (z : ABI d) (svc : Service Direct.trial Direct.caller) (ht : svc.Total) :
    let make := Direct.client0.apply svc d.w (maker d) d.initial
    (¬shape d → make = stop d.initial 0) ∧
    (shape d → ∃ a, make = stop a 1 ∧ Frame d a ∧ Filled d a d.h ∧ Reached d a ∧
      ∀ b, retains d a b → ∀ p,
        let get := Direct.client1.apply svc 0 (reader d p) b
        (inRange d p → get = stop b (rect d p.l p.t p.r p.b p.c).toNat) ∧
        (¬inRange d p → get = stop b bad)) := by
  rw [K.Client.substitute _ Prefix.verified svc ht,K.Client.substitute _ Prefix.verified svc ht]
  simp only [K.Client.apply,maker,reader,makerArgs,readerArgs]
  exact ⟨(build z).2,fun ok => through ⟨z,ok⟩⟩

theorem inhabited : scan.Total := by
  intro a h
  exact ⟨_,Prefix.verified.invoke a h⟩

-- Check parameter profiles separately from interpreting commands.
theorem profiles :
    Direct.client0.params = [.scalar,.scalar,.read,.edit] ∧ Direct.client0.wide = false ∧
    Direct.client1.params = [.scalar,.scalar,.read,.scalar,.scalar,.scalar,.scalar,.scalar] ∧
    Direct.client1.wide = true := by decide +kernel

-- Five pixels force a four-pixel group and one tail per machine call.
def mixed : Image :=
  ⟨5,3,⟨2,15⟩,⟨20,60⟩,fun i => if 2 ≤ i ∧ i < 17 then word (0x01020300+i-1) else 99⟩
example : Ready mixed := by
  constructor
  · constructor <;> simp only [mixed,Fits,limit] <;> decide +kernel
  · unfold shape dims; decide +kernel
def sample (d : Image) (p : Request) : Option Nat := do
  let .done out ← construct d | none
  if out.status != 1 then none else
    let .done ans ← query d (fun i => if i < d.dst.base then 0 else out.heap i) p | none
    return ans.status
#guard sample mixed ⟨0,0,1,1,0⟩ == some 1
#guard sample mixed ⟨2,1,5,3,0⟩ == some 69
#guard sample mixed ⟨0,0,5,3,1⟩ == some 45
#guard sample mixed ⟨0,0,0,3,1⟩ == some 0
#guard sample mixed ⟨1,1,6,2,0⟩ == some bad
#print axioms Table.oneSite
#print axioms Table.makerArgs
#print axioms Table.readerArgs
#print axioms Table.build
#print axioms Table.inspect
#print axioms Table.through
#print axioms Table.application
#print axioms Table.inhabited
#print axioms Table.profiles
end Table
