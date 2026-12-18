-- The reference consumes one pixel at a time, adding all four independent
-- channel sums to the previous row. No grouping or vector loads in this definition.
namespace Prefix
open Arm (Q)
def zeros : Q := ⟨0,0,0,0⟩
def channels (x : Word) : Q :=
  ⟨x &&& 255,(x >>> 8) &&& 255,(x >>> 16) &&& 255,x >>> 24⟩
def add (p q : Q) : Q := ⟨p.a+q.a,p.b+q.b,p.c+q.c,p.d+q.d⟩
def push (p : Q) (x : Word) := add p (channels x)
def pixel (a : Input) (i : Nat) := a.heap ((a.views 0).base+i)
def addr (a : Input) (j i : Nat) := (a.views j).base+4*i
def prev (a : Input) (i : Nat) := Arm.fetch a.heap (addr a 1 i)
def carry (a : Input) : Nat → Q
  | 0 => zeros
  | i+1 => push (carry a i) (pixel a i)
def output (a : Input) : Nat → Heap
  | 0 => a.heap
  | i+1 => Arm.save (output a i) (addr a 2 i) (add (prev a i) (carry a (i+1)))

def low (p : Q) := Arm.combine p (Arm.window zeros p 12) 8 false false
def high (p : Q) := Arm.modular (Arm.combine p (Arm.window zeros p 12) 8 true false)
  (low p) 16 false
def partialSum (q : Q) (upper : Bool) := Arm.combine zeros q 16 upper true

private theorem bits (x : Word) :
    (x &&& 255) ||| (((x >>> 8) &&& 255) <<< 8) |||
       (((x >>> 16) &&& 255) <<< 16) ||| (((x >>> 24) &&& 255) <<< 24) = x := by
  apply BitVec.eq_of_getLsbD_eq
  intro i h
  match i with
  | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 | 31 => simp
  | _+32 => omega

private theorem lo (x y : Word) :
    ((x &&& 65535) ||| (y <<< 16)) &&& 65535 = x &&& 65535 := by
  apply BitVec.eq_of_getLsbD_eq
  intro i h
  match i with
  | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 | 31 => simp
  | _+32 => omega

private theorem hi (x y : Word) :
    (((x &&& 65535) ||| (y <<< 16)) >>> 16) &&& 65535 = y &&& 65535 := by
  apply BitVec.eq_of_getLsbD_eq
  intro i h
  match i with
  | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 | 31 => simp
  | _+32 => omega

private theorem prevWord (p : Q) : Arm.window zeros p 12 = ⟨0,p.a,p.b,p.c⟩ := by
  simp [Arm.window,Arm.pack,Arm.Q.byte,Arm.Q.get,zeros]
  exact ⟨bits _,bits _,bits _⟩

private theorem small (x : Word) (h : x.toNat < 65536) : x &&& 65535 = x := by
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_and]
  exact Nat.and_two_pow_sub_one_of_lt_two_pow (n:=16) h

private theorem byteBound (x : Word) : (x &&& 255).toNat ≤ 255 := by
  rw [BitVec.toNat_and]
  exact Nat.and_le_right (m:=255)

private theorem top (x : Word) : (x >>> 24) &&& 255 = x >>> 24 := by
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_and]
  exact Nat.and_two_pow_sub_one_of_lt_two_pow (n:=8) (BitVec.toNat_ushiftRight_lt x 24 (by decide))
private theorem one (x : Word) : (x &&& 255) &&& 65535 = x &&& 255 :=
  small _ (by have := byteBound x; omega)
private theorem two (x y : Word) :
    ((x &&& 255) + (y &&& 255)) &&& 65535 = (x &&& 255) + (y &&& 255) :=
  small _ (by have := byteBound x; have := byteBound y; simp only [BitVec.toNat_add] <;> omega)
private theorem three (x y z : Word) :
    ((x &&& 255) + (y &&& 255) + (z &&& 255)) &&& 65535 =
    (x &&& 255) + (y &&& 255) + (z &&& 255) :=
  small _ (by have := byteBound x; have := byteBound y; have := byteBound z; simp only [BitVec.toNat_add] <;> omega)
private theorem four (x y z w : Word) :
    ((x &&& 255) + (y &&& 255) + ((z &&& 255) + (w &&& 255))) &&& 65535 =
    (x &&& 255) + (y &&& 255) + ((z &&& 255) + (w &&& 255)) :=
  small _ (by have := byteBound x; have := byteBound y; have := byteBound z; have := byteBound w; simp only [BitVec.toNat_add] <;> omega)
theorem partials (p : Q) :
    partialSum (low p) false = channels p.a ∧
    partialSum (low p) true = push (channels p.a) p.b ∧
    partialSum (high p) false = push (push (channels p.a) p.b) p.c ∧
    partialSum (high p) true = push (push (push (channels p.a) p.b) p.c) p.d := by
  obtain ⟨a,b,c,d⟩ := p
  simp only [partialSum,low,high,prevWord]
  have l := lo
  have h := hi
  simp at l h
  simp [-BitVec.shiftLeft_add_distrib,channels,push,add,Arm.combine,l,h,
        Arm.modular,Arm.halves,Arm.pack,Arm.Q.get,Arm.Q.byte,Arm.Q.half,zeros]
  have m := one
  have n := two
  have o := three
  have p := four
  have t := top
  simp at m n o p t
  simp only [m,n,o,p]
  simp only [t]
  repeat' first | constructor | ac_rfl

theorem lastPixel (x : Word) (p : Q) :
    partialSum (Arm.combine ⟨x,0,p.c,p.d⟩ zeros 8 false false) false = channels x := by
  have l := lo
  have h := hi
  simp at l h
  simp [partialSum,channels,l,h,zeros,Arm.combine,Arm.halves,Arm.pack,Arm.Q.get,Arm.Q.byte,Arm.Q.half]
  have m := one
  have t := top
  simp at m t
  simp only [m,true_and]
  exact t x
end Prefix
#print axioms Prefix.partials
#print axioms Prefix.lastPixel
