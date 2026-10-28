import S6.ScanLine.CallScope

/-!
[inferred] Record order is absent from named field operations. This relation
retains every scalar constructor/kind and relates record fields by their first
lookup. It supplies a local adapter to the frozen ordered-state entry contract.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic record-order transport.
-/
namespace S6.ScanLine.RecordTransport
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def lookup (fields : List (String × Val)) (name : String) : Option Val :=
  (fields.find? (·.1 == name)).map Prod.snd

mutual
  inductive ValueRel : Val → Val → Prop where
    | same (value : Val) : ValueRel value value
    | record (left right : List (String × Val))
        (fields : ∀ name, FieldRel (lookup left name) (lookup right name)) :
        ValueRel (.record left) (.record right)
  inductive FieldRel : Option Val → Option Val → Prop where
    | none : FieldRel none none
    | some (related : ValueRel x y) : FieldRel (some x) (some y)
end

inductive ListRel (R : α → β → Prop) : List α → List β → Prop where
  | nil : ListRel R [] []
  | cons (head : R x y) (tail : ListRel R xs ys) : ListRel R (x::xs) (y::ys)

theorem list_append (left : ListRel R xs ys) (right : ListRel R as bs) : ListRel R (xs++as) (ys++bs) := by
  induction left with
  | nil => exact right
  | cons h t ih => exact .cons h ih

inductive EvalRel (R : α → β → Prop) : Surface.EvalM α → Surface.EvalM β → Prop where
  | error (error : Surface.Error) : EvalRel R (.error error) (.error error)
  | ok (related : R x y) : EvalRel R (.ok x) (.ok y)

variable {x y : Val}

theorem option_refl : FieldRel value value := by cases value <;> constructor; exact .same _
theorem eval_refl : EvalRel ValueRel value value := by cases value <;> constructor; exact .same _

theorem as_nat (related : ValueRel x y) : x.asNat = y.asNat := by cases related <;> rfl
theorem as_bool (related : ValueRel x y) : x.asBool = y.asBool := by cases related <;> rfl
theorem as_int (related : ValueRel x y) : x.asInt = y.asInt := by cases related <;> rfl

theorem scalar_exact (related : ValueRel (.scalar kind raw) y) : y = .scalar kind raw := by cases related; rfl
theorem bool_exact (related : ValueRel (.bool flag) y) : y = .bool flag := by cases related; rfl
theorem buffer_exact (related : ValueRel (.buffer buffer) y) : y = .buffer buffer := by cases related; rfl

theorem record_lookup (related : ValueRel (.record left) (.record right)) :
    FieldRel (lookup left name) (lookup right name) := by
  cases related with
  | same => exact option_refl
  | record _ _ fields => exact fields name

theorem field_evaluate (related : FieldRel first last) :
    EvalRel ValueRel (Surface.lift (first.toExcept error)) (Surface.lift (last.toExcept error)) := by
  cases related with
  | none => exact .error _
  | some h => exact .ok h

theorem get_field (related : ValueRel x y) : EvalRel ValueRel (getField x name) (getField y name) := by
  cases related with
  | same => exact eval_refl
  | record left right fields =>
    change EvalRel ValueRel (Surface.lift ((lookup left name).toExcept _)) (Surface.lift ((lookup right name).toExcept _))
    exact field_evaluate (fields name)

theorem lookup_cons : lookup ((name,value)::fields) queried =
    if name == queried then some value else lookup fields queried := by
  by_cases h : name = queried <;> simp [lookup,List.find?_cons,h]

theorem lookup_filter : lookup (fields.filter (·.1 != removed)) queried =
    if queried == removed then none else lookup fields queried := by
  induction fields with
  | nil => simp [lookup]
  | cons pair rest ih =>
    rcases pair with ⟨name,value⟩
    by_cases nr : name = removed <;> by_cases nq : name = queried <;> by_cases qr : queried = removed <;>
      simp_all [List.filter_cons,lookup_cons]

theorem record_set (related : ValueRel (.record left) (.record right)) (value : ValueRel x y) :
    ValueRel (.record ((name,x)::left.filter (·.1 != name)))
      (.record ((name,y)::right.filter (·.1 != name))) := by
  apply ValueRel.record
  intro queried
  by_cases same : name = queried
  · subst queried
    simp only [lookup_cons,beq_self_eq_true,↓reduceIte]
    exact .some value
  · have distinct : queried ≠ name := Ne.symm same
    simp only [lookup_cons,show (name == queried) = false from by simpa using same,Bool.false_eq_true,↓reduceIte,
      lookup_filter,show (queried == name) = false from by simpa using distinct]
    exact record_lookup related

#print axioms record_set
end S6.ScanLine.RecordTransport
