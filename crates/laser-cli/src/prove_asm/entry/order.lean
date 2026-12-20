-- @ref LLP 0049.017.010.003#operand-order-in-public-entries
-- The order chooses representatives only. Soundness below quantifies
-- over all such choices. Neither program nor its execution is rewritten.
def MathOp.commutative : MathOp → Bool
  | .plus | .bxor | .band | .bor | .times => true
  | .minus => false

def E.order : E → E → Ordering
  | .arg i, .arg j | .lit i, .lit j | .sample i, .sample j => compare i j
  | .clip a, .clip b => a.order b
  | .choose v a b, .choose w c d =>
    match v.order w with
    | .eq => match a.order c with
      | .eq => b.order d
      | o => o
    | o => o
  | .calc op a b, .calc op' c d =>
    match compare op.ctorIdx op'.ctorIdx with
    | .eq => match a.order c with
      | .eq => b.order d
      | o => o
    | o => o
  | a, b => compare a.ctorIdx b.ctorIdx

abbrev Cmp := E → E → Ordering

-- @ref LLP 0049.017.012.000#selecting-values-across-decisions
-- A selected contribution can leave an accumulator unchanged. Reduce
-- only proven identities. In particular 0 - x and x & 0 are not x.
def MathOp.rightZeroIdentity : MathOp → Bool
  | .plus | .minus | .bxor | .bor => true
  | .band | .times => false

-- @ref LLP 0049.017.013.015#checked-arithmetic
-- Apply the same identities on the specification and machine side.
def E.product (x y : E) : E :=
  if x = .lit 0 then x else if y = .lit 0 then y else
  if x = .lit 1 then y else if y = .lit 1 then x else .calc .times x y

theorem E.product_eval (x y : E) (a m : Inputs) :
    (x.product y).eval a m = x.eval a m * y.eval a m := by
  unfold product
  split
  · subst x; exact BitVec.zero_mul.symm
  split
  · subst y; exact BitVec.mul_zero.symm
  split
  · subst x; exact (BitVec.one_mul _).symm
  split
  · subst y; exact (BitVec.mul_one _).symm
  rfl

def E.combine (op : MathOp) (a b : E) : E :=
  if b = .lit 0 ∧ op.rightZeroIdentity then a
  else if a = .lit 0 ∧ op.rightZeroIdentity ∧ op.commutative then b
  else if op = .times then a.product b else .calc op a b

theorem E.combine_eval (op : MathOp) (a b : E) (args samples : Inputs) :
    (combine op a b).eval args samples =
      operate op (a.eval args samples) (b.eval args samples) := by
  unfold combine
  split
  · rename_i h
    rw [h.1, eval]
    cases op <;> simp_all [operate, MathOp.rightZeroIdentity]
  · split
    · rename_i h
      rw [h.1, eval]
      cases op <;> simp_all [operate, MathOp.rightZeroIdentity, MathOp.commutative]
    · split
      · subst op; exact product_eval ..
      · rfl

-- @ref LLP 0049.017.012.000#pure-conditional-values
-- Factor a common word before substituting a previous iteration. This
-- avoids copying the entire accumulator into both arms of each choice.
def E.extra (x : E) : E → Option (MathOp × E)
  | .calc op a b =>
    if x = a ∧ op.rightZeroIdentity then some (op, b)
    else if x = b ∧ op.rightZeroIdentity ∧ op.commutative then some (op, a)
    else none
  | _ => none

theorem E.extra_eval {x y t : E} {op : MathOp} (h : extra x y = some (op,t)) (a s : Inputs) :
    y.eval a s = operate op (x.eval a s) (t.eval a s) ∧
      operate op (x.eval a s) 0 = x.eval a s := by
  unfold extra at h
  split at h
  · rename_i bin lhs rhs
    split at h
    · rename_i eq
      simp only [Option.some.injEq, Prod.mk.injEq] at h
      obtain ⟨rfl,rfl⟩ := h
      rw [eq.1, eval]
      exact ⟨rfl, by cases bin <;> simp_all [MathOp.rightZeroIdentity, operate]⟩
    · split at h
      · rename_i eq
        simp only [Option.some.injEq, Prod.mk.injEq] at h
        obtain ⟨rfl,rfl⟩ := h
        rw [eq.1, eval]
        cases bin <;> simp_all [MathOp.rightZeroIdentity, MathOp.commutative, operate,
          BitVec.add_comm, BitVec.xor_comm, BitVec.or_comm]
      · contradiction
  · contradiction

def E.pick (v y z : E) : E :=
  if y = z then y else
    match extra y z with
    | some (op,t) => .calc op y (.choose v (.lit 0) t)
    | none => match extra z y with
      | some (op,t) => .calc op z (.choose v t (.lit 0))
      | none => .choose v y z

theorem E.pick_eval (v y z : E) (a s : Inputs) :
    (pick v y z).eval a s = if v.eval a s = 0 then y.eval a s else z.eval a s := by
  unfold pick
  split
  · simp_all
  split
  · rename_i h
    rw [eval, eval, (extra_eval h a s).1]
    split
    · exact (extra_eval h a s).2
    · rfl
  split
  · rename_i h
    rw [eval, eval, (extra_eval h a s).1]
    split
    · rfl
    · exact (extra_eval h a s).2
  · rfl

def E.arrange (cmp : Cmp) : E → E
  | .clip x => .clip (x.arrange cmp)
  | .choose v y z => pick (v.arrange cmp) (y.arrange cmp) (z.arrange cmp)
  | .calc op x y =>
    let a := x.arrange cmp
    let b := y.arrange cmp
    if op.commutative ∧ cmp a b = .gt then combine op b a else combine op a b
  | x => x

theorem E.arrange_eval (cmp : Cmp) (e : E) (args samples : Inputs) :
    (e.arrange cmp).eval args samples = e.eval args samples := by
  induction e with
  | arg | lit | sample => rfl
  | clip _ ih => exact ih
  | choose v y z hv hy hz => rw [arrange, pick_eval, hv, hy, hz, eval]
  | «calc» op x y ih jh =>
    simp only [arrange]
    split
    · rename_i h
      rw [combine_eval, ih, jh, eval]
      cases op with
      | minus => exact nomatch h.1
      | plus => exact BitVec.add_comm _ _
      | bxor => exact BitVec.xor_comm _ _
      | band => exact BitVec.and_comm _ _
      | bor => exact BitVec.or_comm _ _
      | times => exact BitVec.mul_comm _ _
    · rw [combine_eval, ih, jh, eval]

def Trace.arrange (cmp : Cmp) : Trace → Trace
  | .done s v => .done (s.arrange cmp) (v.arrange cmp)
  | .read r i k => .read r i (k.arrange cmp)
  | .write r i v k => .write r i (v.arrange cmp) (k.arrange cmp)
  | .zero v y z => .zero (v.arrange cmp) (y.arrange cmp) (z.arrange cmp)

theorem Trace.arrange_run (cmp : Cmp) (t : Trace) (args : Inputs)
    (mem : Memory) (samples : Inputs) (n : Nat) :
    (t.arrange cmp).run args mem samples n = t.run args mem samples n := by
  induction t generalizing mem samples n <;> simp_all only [arrange, run, E.arrange_eval]

def canonical := Trace.arrange E.order
