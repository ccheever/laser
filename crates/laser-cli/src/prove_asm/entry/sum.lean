-- @ref LLP 0049.017.012.000#several-source-steps-per-visit
-- Canonical word sums. A sort can only change order, never lose an
-- operand. All the arithmetic here is modulo the same word width.
namespace Sums

def insert (x : E) : List E → List E
  | [] => [x]
  | y :: ys => if x.order y = .gt then y :: insert x ys else x :: y :: ys

def plus (k : E) : List E → E
  | [] => k
  | x :: xs => .calc .plus x (plus k xs)

theorem inserted (x k : E) (xs : List E) (a s : Inputs) :
    (plus k (insert x xs)).eval a s = x.eval a s + (plus k xs).eval a s := by
  induction xs with
  | nil => rfl
  | cons y ys ih =>
    simp only [insert]
    split
    · simp only [plus, E.eval, operate, ih]
      rw [← BitVec.add_assoc, BitVec.add_comm (y.eval a s), BitVec.add_assoc]
    · rfl

structure Sum where
  num : Word
  terms : List E

def collect (v : Sum) : E → Sum
  | .calc .plus x y => collect (collect v y) x
  | .lit k => {v with num := BitVec.ofNat 32 k + v.num}
  | x => {v with terms := insert x v.terms}

def Sum.expr (v : Sum) := plus (.lit v.num.toNat) v.terms

theorem shifted (xs : List E) (k : Word) (v : Word) (a s : Inputs) :
    (plus (.lit (k+v).toNat) xs).eval a s = k + (plus (.lit v.toNat) xs).eval a s := by
  induction xs with
  | nil => simp only [plus, E.eval, BitVec.ofNat_toNat, BitVec.setWidth_eq]
  | cons y ys ih =>
    simp only [plus, E.eval, operate, ih]
    rw [← BitVec.add_assoc, BitVec.add_comm (y.eval a s), BitVec.add_assoc]

theorem collected (v : Sum) (x : E) (a s : Inputs) :
    (collect v x).expr.eval a s = x.eval a s + v.expr.eval a s := by
  induction x generalizing v with
  | lit => exact shifted ..
  | «calc» op x y ih jh =>
    cases op
    · rw [collect, ih, jh, E.eval, operate, BitVec.add_assoc]
    all_goals exact inserted ..
  | _ => exact inserted ..

def simplify (v : E) := (collect ⟨0, []⟩ v).expr

theorem simplified (v : E) (a s : Inputs) :
    (simplify v).eval a s = v.eval a s := by
  rw [simplify, collected]
  exact BitVec.add_zero _

def binary : MathOp → E → E → E
  | .plus, x, y => simplify (.calc .plus x y)
  | .minus, x, .lit n => simplify (.calc .plus x (.lit (-(BitVec.ofNat 32 n)).toNat))
  | op, x, y => .calc op x y

theorem binary_eval (op : MathOp) (x y : E) (a s : Inputs) :
    (binary op x y).eval a s = operate op (x.eval a s) (y.eval a s) := by
  cases op
  · exact simplified ..
  · cases y <;> try rfl
    rw [binary, simplified]
    simp only [E.eval, operate, BitVec.ofNat_toNat, BitVec.setWidth_eq, BitVec.sub_eq_add_neg]
  all_goals rfl

def reduce : E → E
  | .clip v => reduce v
  | .choose v y z => .choose (reduce v) (reduce y) (reduce z)
  | .calc op x y => binary op (reduce x) (reduce y)
  | x => x

theorem reduced (x : E) (a s : Inputs) : (reduce x).eval a s = x.eval a s := by
  induction x <;> simp_all only [reduce, E.eval, binary_eval]

-- Remove identities inside terms before sorting the terms themselves.
def canonical (x : E) := (reduce (norm x)).arrange E.order

theorem sound (v : E) (a s : Inputs) : (canonical v).eval a s = v.eval a s := by
  rw [canonical, E.arrange_eval, reduced]
  exact (wordValue a v s).symm

end Sums
