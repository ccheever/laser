open Laser.Edit
set_option maxRecDepth 8192
set_option maxHeartbeats 2400000

namespace Table
-- @ref LLP 0049.014.003#revision — word-addressed ABI and a specification
-- using only original bytes. Rectangle sums always wrap at 32 bits.
structure Image where
  w : Nat
  h : Nat
  src : View
  dst : View
  initial : Heap

def Fits (v : View) := v.len < limit ∧ v.base + v.len < 2^62
structure ABI (d : Image) : Prop where
  w : d.w < limit
  h : d.h < limit
  src : Fits d.src
  dst : Fits d.dst
  sep : d.src.len = 0 ∨ d.dst.len = 0 ∨
    d.src.base + d.src.len ≤ d.dst.base ∨ d.dst.base+d.dst.len ≤ d.src.base

def dims (w h : Nat) := 0 < w ∧ 0 < h ∧ w*h ≤ 1073741823
def shape (d : Image) := dims d.w d.h ∧ d.src.len=d.w*d.h ∧ d.dst.len=d.src.len*4
structure Ready (d : Image) : Prop extends ABI d where
  ok : shape d

def byte (d : Image) (y x c : Nat) : Word :=
  (d.initial (d.src.base+(y*d.w+x)) >>> (8*c)) &&& 255

def sum (f : Nat → Word) : Nat → Word
  | 0 => 0
  | i+1 => sum f i + f i
def row (d : Image) (y x c : Nat) := sum (fun i => byte d y i c) x
def total (d : Image) (x y c : Nat) := sum (fun j => row d j x c) y
def rect (d : Image) (l t r b c : Nat) :=
  sum (fun j => sum (fun i => byte d (t+j) (l+i) c) (r-l)) (b-t)

def cell (a : Heap) (v : View) (w x y c : Nat) := a (v.base + 4*(y*w+x)+c)
def Filled (d : Image) (a : Heap) (n : Nat) :=
  ∀ y, y < n → ∀ x, x < d.w → ∀ c, c < 4 →
    cell a d.dst d.w x y c = total d (x+1) (y+1) c

def Frame (d : Image) (a : Heap) :=
  ∀ p, p < d.dst.base ∨ d.dst.base+d.dst.len ≤ p → a p = d.initial p

theorem wide {w h : Nat} (a : w < limit) (b : h < limit) : (w*h)%(2^64) = w*h :=
  Nat.mod_eq_of_lt (show w*h < limit*limit by
    exact Nat.lt_of_le_of_lt (Nat.mul_le_mul_right h (Nat.le_of_lt a))
      (Nat.mul_lt_mul_of_pos_left b (by decide)))

theorem Ready.bounds {d : Image} (r : Ready d) :
    0 < d.w ∧ 0 < d.h ∧ d.w*d.h ≤ 1073741823 ∧ d.w ≤ d.src.len ∧
    d.src.len=d.w*d.h ∧ d.dst.len=d.src.len*4 ∧ d.dst.len < limit := by
  obtain ⟨⟨w,h,p⟩,s,t⟩ := r.ok
  exact ⟨w,h,p,s ▸ Nat.le_mul_of_pos_right _ h,s,t,r.dst.1⟩

theorem Ready.input {d : Image} {a : Heap} (r : Ready d) (f : Frame d a)
    {i : Nat} (hi : i < d.src.len) :
    a (d.src.base+i) = d.initial (d.src.base+i) := by
  have := r.sep
  have := r.bounds
  apply f
  omega

theorem split (f : Nat → Word) (i n : Nat) :
    sum f (i+n) = sum f i + sum (fun j => f (i+j)) n := by
  induction n with
  | zero => simp [sum]
  | succ n ih => rw [← Nat.add_assoc]; simp only [sum,ih,BitVec.add_assoc]

theorem difference (f g : Nat → Word) (n : Nat) :
    sum f n - sum g n = sum (fun i => f i - g i) n := by
  induction n with
  | zero => simp [sum]
  | succ n ih =>
    simp only [sum];rw [← ih]
    simp only [BitVec.sub_eq_add_neg,BitVec.neg_add]
    ac_rfl

theorem inclusion (d : Image) (l t r b c : Nat) (x : l ≤ r) (y : t ≤ b) :
    total d r b c - total d l b c - total d r t c + total d l t c = rect d l t r b c := by
  have width (j : Nat) : row d j r c - row d j l c =
      sum (fun i => byte d j (l+i) c) (r-l) := by
    have h := split (fun i => byte d j i c) l (r-l)
    rw [Nat.add_sub_of_le x] at h
    unfold row
    rw [h,BitVec.add_comm,BitVec.add_sub_cancel]
  have bands (z : Nat) : total d r z c - total d l z c =
      sum (fun j => sum (fun i => byte d j (l+i) c) (r-l)) z := by
    simp only [total,difference,width]
  rw [show ∀ a b c : Word, a-b+c = a-(b-c) from by
         intros; simp only [BitVec.sub_eq_add_neg,BitVec.neg_add,BitVec.neg_neg];ac_rfl,
      bands,bands]
  have h := split (fun j => sum (fun i => byte d j (l+i) c) (r-l)) t (b-t)
  rw [Nat.add_sub_of_le y] at h
  rw [h,BitVec.add_comm,BitVec.add_sub_cancel]
  rfl
end Table

namespace Table
open Prefix
variable {d : Image}

def scan := Prefix.verified.service

theorem getChannel (p : Word) (c : Nat) (hc : c < 4) :
    (channels p).get c = (p >>> (8*c)) &&& 255 := by
  match c with
  | 0 | 1 | 2 => simp [channels,Arm.Q.get]
  | 3 =>
    change p >>> 24 = (p >>> 24) &&& 255
    symm
    apply BitVec.eq_of_toNat_eq
    rw [BitVec.toNat_and]
    exact Nat.and_two_pow_sub_one_of_lt_two_pow (n:=8) (BitVec.toNat_ushiftRight_lt p 24 (by decide))
  | _+4 => omega

theorem getAdd (a b : Arm.Q) (c : Nat) : (add a b).get c = a.get c + b.get c := by
  match c with | 0 | 1 | 2 | _+3 => rfl
theorem fetchAt (a : Heap) (p c : Nat) (hc : c < 4) :
    (Arm.fetch a p).get c = a (p+c) := by
  match c with | 0 | 1 | 2 | 3 => rfl | _+4 => omega

def inputs (d : Image) (a : Heap) (y : Nat) : Input :=
  ⟨(fun i => match i with
    | 0 => ⟨d.src.base+y*d.w,d.w⟩
    | 1 => ⟨d.dst.base+((y-1)*d.w)*4,d.w*4⟩
    | 2 => ⟨d.dst.base+y*d.w*4,d.w*4⟩
    | _ => ⟨0,0⟩),a⟩

theorem bounds (r : Ready d) {y : Nat} (hy : y < d.h) :
    y*d.w+d.w ≤ d.src.len ∧ y*d.w*4+d.w*4 ≤ d.dst.len := by
  have h := Nat.mul_le_mul_right d.w hy
  rw [Nat.succ_mul,Nat.mul_comm d.h] at h
  have := r.bounds
  omega

theorem safe (r : Ready d) (a : Heap) (y : Nat) (hy : y+1 < d.h) :
    Prefix.Ready (inputs d a (y+1)) := by
  have span := bounds r hy
  rw [Nat.succ_mul] at span
  have := r.bounds
  have := r.src
  have := r.dst
  have := r.sep
  unfold Fits limit at *
  refine ⟨⟨by decide,?_,?_⟩,by simp [Prefix.shape,inputs]⟩
  · intro i hi
    change i < 3 at hi
    match i with
    | 0 | 1 | 2 => simp [inputs,Nat.succ_mul,limit] <;> omega
    | _+3 => omega
  · intro i hi ne
    change i < 3 at hi
    change i ≠ 2 at ne
    change _ ∨ (inputs d a (y+1) |>.views 2).len = 0 ∨
      _ ≤ (inputs d a (y+1) |>.views 2).base ∨
      (inputs d a (y+1) |>.views 2).base + (inputs d a (y+1) |>.views 2).len ≤ _
    match i with
    | 0 | 1 => simp [inputs,Nat.succ_mul] <;> omega
    | _+2 => omega

theorem row_sum (r : Ready d) {a : Heap} (f : Frame d a) {y : Nat} (hy : y < d.h)
    (x c : Nat) (hx : x ≤ d.w) (hc : c < 4) :
    (carry (inputs d a y) x).get c = row d y x c := by
  induction x with
  | zero => cases c with
    | zero => rfl
    | succ c => match c with | 0 | 1 | _+2 => rfl
  | succ x ih =>
    have := bounds r hy
    have read := r.input f (i:=y*d.w+x) (by omega)
    unfold row at *
    rw [carry,push,getAdd,ih (by omega),getChannel _ _ hc]
    simp [pixel,inputs,byte,sum,Nat.add_assoc,read]

theorem advance (r : Ready d) {a : Heap} (f : Frame d a) {y : Nat} (hy : y+1 < d.h)
    (old : Filled d a (y+1)) :
    ∃ t, scan.invoke (inputs d a (y+1)) = some ⟨1,t⟩ ∧
      Direct.trial.agrees (inputs d a (y+1)) ⟨1,t⟩ ∧
      Frame d t ∧ Filled d t (y+2) := by
  let u := inputs d a (y+1)
  have v := safe r a y hy
  have proof := Prefix.verified.invoke u v.valid
  have eq : expect u = ⟨1,output u d.w⟩ := by
    have ok : Prefix.shape u.views := v.shape
    simp only [expect,ok,ite_true]; rfl
  rw [eq] at proof
  have clean (p : Nat) (hp : p < d.dst.base+(y+1)*d.w*4 ∨
        d.dst.base+(y+1)*d.w*4+4*d.w ≤ p) : output u d.w p = a p :=
    outside u _ p hp
  have := bounds r hy
  refine ⟨_,proof,agrees v,?_,?_⟩
  · intro p hp
    rw [clean p (by omega)]
    exact f p hp
  intro j hj x hx c hc
  by_cases e : j = y+1
  · subst j
    have z := (readResult v x hx).2
    change Arm.fetch (expect u).heap (addr u 2 x) = add (prev u x) (carry u (x+1)) at z
    rw [eq] at z
    have zz := congrArg (fun q : Arm.Q => q.get c) z
    dsimp only at zz
    rw [fetchAt _ _ _ hc,getAdd,prev,fetchAt _ _ _ hc,row_sum r f hy _ _ hx hc] at zz
    have prior := old y (by omega) x hx c hc
    simp only [cell] at prior ⊢
    simp only [addr,u,inputs,Nat.add_sub_cancel] at zz
    rw [show d.dst.base+4*((y+1)*d.w+x)+c = d.dst.base+(y+1)*d.w*4+4*x+c by omega]
    rw [show d.dst.base+4*(y*d.w+x)+c = d.dst.base+y*d.w*4+4*x+c by omega] at prior
    simp only [u,inputs,Nat.add_sub_cancel]
    rw [zz,prior]
    rfl
  · have hj' : j < y+1 := by omega
    have b := Nat.mul_le_mul_right d.w hj'
    rw [Nat.succ_mul] at b
    unfold cell
    rw [clean _ (by omega)]
    exact old j hj' x hx c hc
end Table
