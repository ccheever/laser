import Laser.Shallow

namespace Laser.Shallow
-- @ref LLP 0002.000#p4-obligations-are-generated-modular-over-a-shallow-pure-embedding-and-composed-honestly — source terms and named entry assumptions
/-- A typed entry observation also says the read leaves its store unchanged. -/
def returns (a : EvalM α) (s : Store) (v : α) : Prop := a.run.run s = (.ok v, s)
def holds (a : Action) (s : Store) : Prop := (a.run.run s).1 = .ok (.bool true)
def clausesHold (clauses : List Action) (s : Store) : Prop := ∀ a ∈ clauses, holds a s
theorem clauses_cons (a : Action) (as : List Action) (s : Store) :
    clausesHold (a :: as) s ↔ holds a s ∧ clausesHold as s := by simp [clausesHold]
theorem clauses_nil (s : Store) : clausesHold [] s := by simp [clausesHold]
/-- Allocation/host length bounds are explicit proof-profile premises. -/
def bytesTyped (xs : List Value) : Prop := ∀ v ∈ xs, ∃ n, v = .int .u8 n ∧ inBounds .u8 n
/-- Referenced cells are disjoint and have no overlapping foreign/iteration
loans. Unrelated bindings, cells and loans are permitted. -/
def frame (ids : List Nat) (s : Store) : Prop :=
  ∃ ps : List Place, ps.length = ids.length ∧
    (∀ (id : Nat) (p : Place), (id, p) ∈ ids.zip ps → (lookup id).run.run s = (.ok p, s)) ∧
    ps.Pairwise (fun a b => overlaps a b = false) ∧
    ∀ p ∈ ps, ∀ l ∈ s.loans, overlaps p l.place = true → l.iteration = false ∧ (l.exclusive = true → l.owner = s.owner)

def observedNonnegative (a : Observation) (s : Store) : Prop :=
  ∃ k n vs, (a.run.run s).1 = .ok (.int k n, vs) ∧ 0 ≤ n

def observedBelow (a : Observation) (previous : Int) (s : Store) : Prop :=
  ∃ k n vs, (a.run.run s).1 = .ok (.int k n, vs) ∧ 0 ≤ n ∧ n < previous

def nonnegative (a : Action) (s : Store) : Prop := ∃ k n, (a.run.run s).1 = .ok (.int k n) ∧ 0 ≤ n
def descending (a : Action) (before after : Store) : Prop :=
  ∃ k n k' n', (a.run.run before).1 = .ok (.int k n) ∧
    (a.run.run after).1 = .ok (.int k' n') ∧ 0 ≤ n' ∧ n' < n

/-- Loop bodies may leave through any jump; exhaustion is partial correctness. -/
def controlSafe : Except Outcome Value → Prop
  | .error (.breakE _) | .error .continueE
  | .error (.breakTo _ _) | .error (.continueTo _) => True
  | result => safe result

@[simp] theorem run_bind (a : EvalM α) (f : α → EvalM β) (s : Store) :
    ((a >>= f).run.run s) = match a.run.run s with
      | (.ok v, s') => (f v).run.run s'
      | (.error e, s') => (.error e, s') := by
  simp only [ExceptT.run_bind, StateT.run_bind]
  cases h : a.run.run s with
  | mk res st => cases res <;> rfl
@[simp] theorem run_pure (v : α) (s : Store) : ((pure v : EvalM α).run.run s) = (.ok v, s) := rfl
@[simp] theorem run_throw (e : Outcome) (s : Store) : ((throw e : EvalM α).run.run s) = (.error e, s) := rfl
@[simp] theorem run_lift (v : Except Outcome α) (s : Store) : ((liftResult v).run.run s) = (v, s) := by cases v <;> rfl

theorem checked_nonnegative (k : IntKind) (n : Int) :
    (∃ k' n', checked k n = .ok (.int k' n') ∧ 0 ≤ n') ↔ inBounds k n ∧ 0 ≤ n := by
  unfold checked
  split
  · rename_i h
    simp only [Bool.and_eq_true, decide_eq_true_eq] at h
    constructor
    · rintro ⟨k', n', e, hn⟩
      cases e
      exact ⟨h, hn⟩
    · rintro ⟨_, hn⟩
      exact ⟨k, n, rfl, hn⟩
  · rename_i h
    simp only [Bool.and_eq_true, decide_eq_true_eq] at h
    constructor
    · rintro ⟨_, _, e, _⟩; cases e
    · rintro ⟨hb, _⟩; exact False.elim (h hb)

theorem run_lit_int (k : IntKind) (n : Int) (s : Store) (h : inBounds k n) :
    (lit (.int k n)).run.run s = (.ok (.int k n), s) := by
  have h' := h
  simp only [inBounds] at h'
  simp [lit, literal, checked, h'.1, h'.2]

theorem checked_result (k : IntKind) (n : Int) (h : inBounds k n) :
    checked k n = .ok (.int k n) := by
  simp [checked, h.1, h.2]

theorem run_builtin_one (name : String) (a : Action) (s : Store) :
    (builtin name [a]).run.run s = match a.run.run s with
      | (.ok v, s') => (primitive name [v], s')
      | (.error e, s') => (.error e, s') := by
  simp [builtin, items, List.mapM, List.mapM.loop]
  cases h : a.run.run s with
  | mk result st => cases result <;> simp [h]

theorem primitive_length (vs : List Value) :
    primitive "list.len" [.list vs] = .ok (.int .size vs.length) := by rfl

-- Reduction rules expose real program fragments, not isolated interval claims.
theorem bin_result (op : BinOp) (a b : Action) (s : Store) (x y : Value)
    (ha : returns a s x) (hb : returns b s y) (h_and : (op == .and) = false) (h_or : (op == .or) = false) :
    (bin op a b).run.run s = (binary op x y, s) := by
  simp only [returns] at ha hb
  simp [bin, h_and, h_or, ha, hb]
/-- The source observation and ordinary binary action have the same result
and store; operand capture changes only the diagnostic payload. -/
theorem operands_result (op : BinOp) (a b : Action) (s : Store)
    (h_and : (op == .and) = false) (h_or : (op == .or) = false) :
    ((operands op a b).run.run s).map (fun r => r.map Prod.fst) id =
      (bin op a b).run.run s := by
  simp only [operands, bin, h_and, h_or, Bool.false_eq_true, ite_false, run_bind]
  cases ha : a.run.run s with
  | mk ra sa =>
    cases ra with
    | error e => rfl
    | ok x =>
      simp only [run_bind]
      cases hb : b.run.run sa with
      | mk rb sb =>
        cases rb with
        | error e => rfl
        | ok y =>
          cases hc : binary op x y <;> simp [run_bind, run_lift, run_pure, hc, Except.map] <;> rfl

theorem observedNonnegative_iff (a : Observation) (s : Store) :
    observedNonnegative a s ↔ ∃ k n, (a.run.run s).1.map Prod.fst = .ok (.int k n) ∧ 0 ≤ n := by
  cases ha : a.run.run s with
  | mk ra sa =>
    cases ra with
    | error e => simp [observedNonnegative, ha, Except.map]
    | ok v =>
      obtain ⟨v, vs⟩ := v
      simp [observedNonnegative, ha, Except.map]

theorem operands_nonnegative (op : BinOp) (a b : Action) (s : Store)
    (h_and : (op == .and) = false) (h_or : (op == .or) = false) :
    observedNonnegative (operands op a b) s ↔ nonnegative (bin op a b) s := by
  rw [observedNonnegative_iff]
  have h := congrArg Prod.fst (operands_result op a b s h_and h_or)
  change ((operands op a b).run.run s).1.map Prod.fst = ((bin op a b).run.run s).1 at h
  rw [h]
  rfl

theorem equalValue_int (k k' : IntKind) (a b : Int) :
    equalValue (.int k a) (.int k' b) = decide (a = b) := by
  change ((compare a b) == .eq) = decide (a = b)
  by_cases h : a < b <;> by_cases e : a = b <;>
    simp [compare, compareOfLessAndEq, h, e] <;> omega

theorem binary_eq (k k' : IntKind) (a b : Int) :
    binary .eq (.int k a) (.int k' b) = .ok (.bool (a = b)) := by
  simp [binary, BEq.beq, instBEqBinOp.beq, equalValue_int]
  rfl

theorem binary_lt (k k' : IntKind) (a b : Int) :
    binary .lt (.int k a) (.int k' b) = .ok (.bool (a < b)) := by
  change Except.ok (Value.bool ((compare a b) == .lt)) = _
  by_cases h : a < b <;> by_cases e : a = b <;>
    simp [compare, compareOfLessAndEq, h, e] <;> omega
theorem binary_le (k k' : IntKind) (a b : Int) :
    binary .le (.int k a) (.int k' b) = .ok (.bool (a ≤ b)) := by
  change Except.ok (Value.bool ((compare a b) != .gt)) = _
  by_cases h : a < b <;> by_cases e : a = b <;> by_cases l : a ≤ b <;>
    simp [compare, compareOfLessAndEq, h, e, l] <;> omega
end Laser.Shallow
