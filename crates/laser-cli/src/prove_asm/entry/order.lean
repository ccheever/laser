-- @ref LLP 0049.017.010.003#operand-order-in-public-entries
-- The order chooses representatives only. Soundness below quantifies
-- over all such choices. Neither program nor its execution is rewritten.
def MathOp.commutative : MathOp → Bool
  | .plus | .bxor | .band | .bor => true
  | .minus => false

def E.order : E → E → Ordering
  | .arg i, .arg j | .lit i, .lit j | .sample i, .sample j => compare i j
  | .clip a, .clip b => a.order b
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
  | .band => false

def E.combine (op : MathOp) (a b : E) : E :=
  if b = .lit 0 ∧ op.rightZeroIdentity then a
  else if a = .lit 0 ∧ op.rightZeroIdentity ∧ op.commutative then b
  else .calc op a b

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
    · rfl

def E.arrange (cmp : Cmp) : E → E
  | .clip x => .clip (x.arrange cmp)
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
