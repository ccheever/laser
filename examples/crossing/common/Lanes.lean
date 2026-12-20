-- @ref LLP 0049.017.014#carrying-a-vector-result
import Route

-- Symbolic, straight-line Arm64 lane terms. The first 128 inputs are
-- the incoming vector file (4 little-endian u32 lanes per register).
-- Later inputs are consecutive 32-bit cells at a common base.
namespace Lanes
open Route Return
inductive Kind | lower | upper deriving DecidableEq

inductive Expr
  | input (i : Nat)
  | zero
  | pair (op : Kind) (a b : Expr)

abbrev Values := Nat → Word

def pick (k : Kind) (x y : Word) :=
  match k with
  | .lower => if x < y then x else y
  | .upper => if x < y then y else x

def Expr.eval (v : Values) : Expr → Word
  | .input i => low (v i)
  | .zero => 0
  | .pair k a b => pick k (a.eval v) (b.eval v)

-- Only pure reductions certify an extremum. Exact contributing inputs
-- are independent of the physical shuffle and reduction order.
def Expr.mask (k : Kind) : Expr → Option Nat
  | .input i => some (2^i)
  | .zero => none
  | .pair op a b => do
      guard (op = k)
      return (← a.mask k) ||| (← b.mask k)

def Bounds (k : Kind) (x y : Word) : Prop :=
  match k with
  | .lower => x ≤ y
  | .upper => y ≤ x

structure Exact (k : Kind) (v : Values) (s : Nat) (value : Word) : Prop where
  bound : ∀ i, s.testBit i → Bounds k value (low (v i))
  taken : ∃ i, s.testBit i ∧ value = low (v i)

theorem weaken {k x y z} (h : Bounds k x z) : Bounds k (pick k x y) z := by
  cases k <;> simp only [pick, Bounds, BitVec.le_def, BitVec.lt_def] at *
  all_goals split <;> omega

theorem other {k x y z} (h : Bounds k y z) : Bounds k (pick k x y) z := by
  cases k <;> simp only [pick, Bounds, BitVec.le_def, BitVec.lt_def] at *
  all_goals split <;> omega

theorem combine {k v s t x y} (a : Exact k v s x) (b : Exact k v t y) :
    Exact k v (s ||| t) (pick k x y) := by
  constructor
  · intro i hi
    rw [Nat.testBit_or,Bool.or_eq_true] at hi
    exact hi.elim (fun h => weaken (a.bound i h)) (fun h => other (b.bound i h))
  · have choice : pick k x y = x ∨ pick k x y = y := by
      cases k <;> simp only [pick] <;> split <;> simp
    rcases choice with e|e
    · obtain ⟨i,mem,val⟩ := a.taken
      exact ⟨i,by simp [mem],e.trans val⟩
    · obtain ⟨i,mem,val⟩ := b.taken
      exact ⟨i,by simp [mem],e.trans val⟩

theorem sound (v : Values) {e : Expr} {s k} (pass : e.mask k = some s) :
    Exact k v s (e.eval v) := by
  induction e generalizing s with
  | zero => cases pass
  | input i =>
    simp only [Expr.mask,Option.some.injEq] at pass
    subst s
    refine ⟨?_,i,Nat.testBit_two_pow_self,rfl⟩
    intro j h
    rw [Nat.testBit_two_pow,decide_eq_true_eq] at h
    subst j
    cases k <;> exact Nat.le_refl _
  | pair op a b left right =>
    by_cases e : op = k
    · subst op
      cases ha : a.mask k <;> cases hb : b.mask k <;>
        simp [Expr.mask,guard,ha,hb] at pass
      subst s
      exact combine (left ha) (right hb)
    · simp [Expr.mask,guard,e] at pass
      cases pass

-- Register 31 is legal for vectors. This language excludes SP, XZR
-- and negative displacements on the addressing side.
inductive Op
  | loadPair (a b baseReg first : Nat)
  | merge (kind : Kind) (d a b : Nat)
  | reduce (kind : Kind) (d a : Nat)
  | copy (d a : Nat)
  deriving DecidableEq

def decode (w : Nat) : Option Op := do
  guard (w < 2^32)
  let d := dst w
  let n := base w
  let m := src w
  let t := w / 1024 % 32
  if w &&& 0xffe00000 == 0xad400000 && d != t && n != 31 then
    return .loadPair d t n (w / 32768 % 64 * 4)
  if w &&& 0xffe0fc00 == 0x6ea06400 then return .merge .upper d n m
  if w &&& 0xffe0fc00 == 0x6ea06c00 then return .merge .lower d n m
  if w &&& 0xfffffc00 == 0x6eb0a800 then return .reduce .upper d n
  if w &&& 0xfffffc00 == 0x6eb1a800 then return .reduce .lower d n
  if w &&& 0xfffffc00 == 0x1e260000 && d != 31 then return .copy d n
  none

abbrev Vec := Nat → Expr
def incoming (d : Nat) : Vec := fun i => .input (4*d+i)
def cells (off : Nat) : Vec := fun i => .input (128+off+i)

structure File where
  q : Nat → Vec := incoming
  x : Nat → Option Expr := fun _ => none
  chunks : List Nat := []
  touched : Nat := 0

def assign {α : Type} (reg : Nat → α) (d : Nat) (value : α) : Nat → α :=
  fun i => if i == d then value else reg i

def step (baseReg : Nat) (f : File) (op : Op) : Option File := do
  match op with
  | .loadPair a b n off =>
    guard (n == baseReg && (f.x n).isNone)
    return {f with q := assign (assign f.q a (cells off)) b (cells (off+4)),
                   chunks := off :: f.chunks, touched := f.touched ||| 2^a ||| 2^b}
  | .merge k d a b =>
    return {f with q := assign f.q d (fun i => .pair k (f.q a i) (f.q b i)), touched := f.touched ||| 2^d}
  | .reduce k d a =>
    let w := f.q a
    let out := Expr.pair k (.pair k (w 0) (w 1)) (.pair k (w 2) (w 3))
    return {f with q := assign f.q d (fun i => if i == 0 then out else .zero), touched := f.touched ||| 2^d}
  | .copy d a => return {f with x := assign f.x d (some (f.q a 0))}

def run (n : Nat) : List Nat → File → Option File
  | [], f => some f
  | w::ws, f => do run n ws (← step n f (← decode w))

def writes (f : File) := (List.range 32).filter (fun i => (f.x i).isSome)
def addresses (f : File) := f.chunks.reverse.flatMap (fun j => (List.range 8).map (j+·))
def sources (f : File) (r : Nat) (k : Kind) := (f.x r).bind (Expr.mask k)
def scalar (v : Values) (f : File) (r : Nat) (orig : Word) :=
  match f.x r with
  | none => orig
  | some e => e.eval v

theorem result {f : File} {r k s} (cert : sources f r k = some s) (v : Values) (old : Word) :
    Exact k v s (scalar v f r old) := by
  unfold sources at cert
  unfold scalar
  cases h : f.x r <;> simp [h] at cert ⊢
  exact sound v cert

-- A reflected reduction summary. Ordered access and register writes
-- are checked separately from the data dependence of the results.
structure Demand where
  pointer : Nat
  count : Nat
  changed : List Nat
  vectors : Nat
  results : List (Nat × Kind × Nat)

def accepts (d : Demand) (ws : List Nat) : Bool :=
  match run d.pointer ws {} with
  | none => false
  | some f =>
    addresses f == List.range d.count && writes f == d.changed && f.touched == d.vectors &&
      d.results.all (fun (r,k,s) => sources f r k == some s)

theorem evidence {d : Demand} {ws : List Nat} (cert : accepts d ws) :
    ∃ f, run d.pointer ws {} = some f ∧ addresses f = List.range d.count ∧
      writes f = d.changed ∧ f.touched = d.vectors ∧
      ∀ r k s, (r,k,s) ∈ d.results → ∀ v old, Exact k v s (scalar v f r old) := by
  unfold accepts at cert
  cases h : run d.pointer ws {} <;> simp only [h,Bool.and_eq_true,beq_iff_eq,List.all_eq_true] at cert
  · contradiction
  obtain ⟨⟨⟨a,b⟩,c⟩,e⟩ := cert
  refine ⟨_,rfl,a,b,c,?_⟩
  intro r k s mem
  exact result (e (r,k,s) mem)

def span (start len : Nat) := (2^len-1)*2^start
theorem span_mem (start len i : Nat) :
    (span start len).testBit i = true ↔ start ≤ i ∧ i < start+len := by
  unfold span
  rw [←Nat.shiftLeft_eq,Nat.testBit_shiftLeft]
  simp only [Nat.testBit_two_pow_sub_one, Bool.and_eq_true,decide_eq_true_eq]
  omega

end Lanes
