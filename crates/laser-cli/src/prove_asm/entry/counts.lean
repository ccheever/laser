-- @ref LLP 0049.017.013.011#revision-for-the-trial
namespace Batch
namespace Counts

def compute (op : MathOp) (x y : E) : E :=
  match x,y with
  | .lit i,.lit j => .lit (operate op (BitVec.ofNat 32 i) (BitVec.ofNat 32 j)).toNat
  | _,_ => .calc op x y

theorem computed (op : MathOp) (x y : E) (a m : Inputs) :
    (compute op x y).eval a m = operate op (x.eval a m) (y.eval a m) := by
  unfold compute
  split
  · simp [E.eval, BitVec.ofNat_toNat]
  · rfl

def select (x y z : E) : E :=
  match x with
  | .lit k => if BitVec.ofNat 32 k = 0 then y else z
  | _ => .choose x y z

theorem selected (x y z : E) (a m : Inputs) :
    (select x y z).eval a m = if x.eval a m = 0 then y.eval a m else z.eval a m := by
  unfold select
  split
  · simp only [E.eval]; split <;> simp_all
  · rfl

-- Argument 1 is the original remaining count at this point, never
-- the current contents of a physical register. Keep every sample.
-- @ref LLP 0049.017.013.012#known-bits
-- Closed arithmetic does not require a counted block. Substituting
-- the original argument for itself still folds literal subtrees.
def normalize (count : E) : E → E
  | .arg 1 => count
  | .clip x => normalize count x
  | .calc op x y => compute op (normalize count x) (normalize count y)
  | .choose x y z => select (normalize count x) (normalize count y) (normalize count z)
  | x => x

theorem normalized {count : E} {a m : Inputs} (h : count.eval a m = a 1) (x : E) :
    (normalize count x).eval a m = x.eval a m := by
  induction x with
  | arg i =>
    by_cases eq : i = 1
    · subst i; exact h
    · simp [normalize,eq]
  | «calc» op x y hx hy => rw [normalize,computed,hx,hy,E.eval]
  | choose x y z hx hy hz => rw [normalize,selected,hx,hy,hz,E.eval]
  | clip x hx => exact hx
  | _ => rfl

def reduce (n : Nat) := normalize (.lit n)

theorem reduced {n : Nat} {a : Inputs} (m : Inputs) (h : a 1 = BitVec.ofNat 32 n) (x : E) :
    (reduce n x).eval a m = x.eval a m :=
  normalized (count := .lit n) h.symm x

def constant (count : Option Nat) (x : E) : Option Nat := do
  let .lit k := normalize (match count with | some n => .lit n | none => .arg 1) x | none
  return k

def fold (count : Option Nat) (x : E) := match count with
  | some n => reduce n x
  | none => x

-- A UXTW operand is a word even if the original input had high bits.
def index (count : Option Nat) (x : E) (j width : Nat) : Option Nat := do
  let .lit raw := fold count x | none
  let k := j + (BitVec.ofNat 32 raw).toNat
  guard (k ≤ width)
  return k

theorem position {count : Option Nat} {x : E} {j width k : Nat} (a m : Inputs)
    (h : ∀ n, count = some n → a 1 = BitVec.ofNat 32 n)
    (ok : index count x j width = some k) :
    k = j + (x.eval a m).toNat ∧ k ≤ width := by
  have eq : (fold count x).eval a m = x.eval a m := by
    cases count with
    | none => rfl
    | some n => exact reduced m (h n rfl) x
  unfold index at ok
  split at ok
  · rename_i raw found
    rw [found,E.eval] at eq
    simp [guard,Option.bind_eq_some_iff,eq] at ok
    exact ⟨ok.2.symm,ok.2 ▸ ok.1⟩
  · contradiction

-- The graph already proves that the activated width fits. Apply
-- the same bound to a cursor that was previously moved within it.
theorem address {r : Wide} {b i j width k : Nat} {x : Word}
    (sum : k = j+x.toNat) (limit : k ≤ width)
    (room : i+width ≤ (low r (b+1)).toNat)
    (endOK : Local.Final.address r b (low r (b+1)).toNat < 2^64) :
    (BitVec.ofNat 64 (Local.Final.address r b (i+j)) +
      BitVec.ofNat 64 (4*x.toNat)).toNat = Local.Final.address r b (i+k) := by
  simp only [BitVec.toNat_add,BitVec.toNat_ofNat]
  unfold Local.Final.address at *
  omega

-- Logical cases only. No new instructions or branch targets.
def join (lo : Nat) (first : Flow) : List Flow → Flow
  | [] => first
  | f::fs => .branch (.arg 1) (lo+1) first (join (lo+1) f fs)

theorem chosen {a : Inputs} (m : Inputs) {n : Nat} (h : a 1 = BitVec.ofNat 32 n)
    (fits : n < 2^32) (lo : Nat) (f : Flow) (fs : List Flow) (i : Nat) (body : Flow)
    (here : n = lo+i) (got : (f::fs)[i]? = some body) :
    (join lo f fs).pick a m n = body.pick a m n := by
  induction fs generalizing lo f i with
  | nil => cases i <;> simp_all [join]
  | cons g gs ih =>
    simp only [join,Flow.pick,E.eval,h,BitVec.toNat_ofNat,Nat.mod_eq_of_lt fits]
    cases i with
    | zero =>
      simp only [List.getElem?_cons_zero,Option.some.injEq] at got
      rw [ite_eq_left (by omega),got]
    | succ i =>
      rw [ite_eq_right (by omega)]
      exact ih (lo+1) g i (by omega) (by simpa using got)

end Counts
end Batch
