import S6.ScanLine.RecordTransport.Values

/-!
[inferred] Source contexts may differ in record order while sharing all named
reads, descriptors, heap fields, reservations, and actual capability lists.
-- @ref LLP 0002.003.001#8-the-s6-pilot — extensional local context transport.
-/
namespace S6.ScanLine.RecordTransport
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
variable {left right : Surface.Context}

structure ContextRel (left right : Surface.Context) : Prop where
  locals : ∀ name, FieldRel (lookup left.locals name) (lookup right.locals name)
  buffers : left.buffers = right.buffers
  heap : left.heap = right.heap
  reservations : left.reservations = right.reservations

theorem context_refl : ContextRel context context := ⟨fun _ => option_refl,rfl,rfl,rfl⟩

theorem eval_bind (first : EvalRel R a b)
    (next : ∀ x y, R x y → EvalRel Q (f x) (g y)) : EvalRel Q (a >>= f) (b >>= g) := by
  cases first with
  | error error => exact .error error
  | ok related => exact next _ _ related

theorem eval_ok (related : EvalRel R (.ok x) result) : ∃ y, result = .ok y ∧ R x y := by
  cases related with | ok h => exact ⟨_,rfl,h⟩

def fromLookup (value : Option Val) (fallback : Surface.EvalM Val) : Surface.EvalM Val :=
  match value with | some v => .ok v | none => fallback

def permitRead (reservations : List (String × Bool)) (value : Val) : Surface.EvalM Val :=
  match value with
  | .buffer b => if reservations.any (fun r => r.1 == b.region && r.2) then .error (.trap "E_ACCESS_CONFLICT") else .ok value
  | _ => .ok value

theorem read_decompose (context : Surface.Context) (name : String) : context.read name = (do
    let value ← fromLookup (lookup context.locals name)
      (do pure (.buffer (← Surface.lift ((context.buffers.find? (·.name == name)).toExcept ("unknown source local: " ++ name)))))
    permitRead context.reservations value) := by
  cases found : context.locals.find? (·.1 == name) with
  | none =>
    simp only [Surface.Context.read,lookup,found,Option.map,fromLookup,permitRead]
    cases fetched : Surface.lift ((context.buffers.find? (·.name == name)).toExcept ("unknown source local: " ++ name)) <;> rfl
  | some pair =>
    rcases pair with ⟨key,value⟩
    simp only [Surface.Context.read,lookup,found,Option.map,fromLookup,Bind.bind,Except.bind,Pure.pure,Except.pure,permitRead]
    cases value <;> rfl

theorem lookup_fallback (related : FieldRel a b) : EvalRel ValueRel (fromLookup a fallback) (fromLookup b fallback) := by
  cases related with
  | none => exact eval_refl
  | some h => exact .ok h

theorem permit_read (related : ValueRel a b) : EvalRel ValueRel (permitRead reservations a) (permitRead reservations b) := by
  cases related with
  | same => exact eval_refl
  | record left right fields => exact .ok (.record left right fields)

theorem context_read (related : ContextRel left right) : EvalRel ValueRel (left.read name) (right.read name) := by
  rw [read_decompose,read_decompose,←related.buffers,←related.reservations]
  exact eval_bind (lookup_fallback (related.locals name)) (fun _ _ h => permit_read h)

theorem machine_read (related : ContextRel left right) :
    EvalRel ValueRel (machineRead left loans name) (machineRead right loans name) := by
  unfold machineRead
  split
  · exact .error _
  · exact context_read related

theorem eval_eq (related : EvalRel Eq a b) : a = b := by
  cases related with
  | error => rfl
  | ok h => cases h; rfl

theorem eval_eq_refl : EvalRel Eq value value := by cases value <;> constructor; rfl

theorem context_buffer (related : ContextRel left right) : left.buffer name = right.buffer name := by
  apply eval_eq
  unfold Surface.Context.buffer
  apply eval_bind (context_read related)
  intro x y h
  cases h with
  | same => exact eval_eq_refl
  | record => exact .error _

theorem context_set (related : ContextRel left right) (value : ValueRel a b) :
    ContextRel (left.set name a) (right.set name b) := by
  refine ⟨?_,related.buffers,related.heap,related.reservations⟩
  intro queried
  simp only [Surface.Context.set,lookup_cons,lookup_filter]
  by_cases same : name = queried
  · subst queried
    simp only [beq_self_eq_true,↓reduceIte]
    exact .some value
  · have different := Ne.symm same
    simp only [show (name == queried) = false from by simpa using same,
      show (queried == name) = false from by simpa using different,Bool.false_eq_true,↓reduceIte]
    exact related.locals queried

theorem context_heap (related : ContextRel left right) : ContextRel {left with heap := heap} {right with heap := heap} :=
  ⟨related.locals,related.buffers,rfl,related.reservations⟩

theorem context_reserve (related : ContextRel left right) :
    ContextRel {left with reservations := reservations} {right with reservations := reservations} :=
  ⟨related.locals,related.buffers,related.heap,rfl⟩

theorem context_filter (related : ContextRel left right) :
    ContextRel {left with locals := left.locals.filter (·.1 != name)} {right with locals := right.locals.filter (·.1 != name)} := by
  refine ⟨?_,related.buffers,related.heap,related.reservations⟩
  intro queried
  simp only [lookup_filter]
  split
  · exact .none
  · exact related.locals queried

theorem context_restore (related : ContextRel left right) (old : FieldRel a b) :
    ContextRel (restoreLocal left name a) (restoreLocal right name b) := by
  cases old with
  | none => exact context_filter related
  | some h => exact context_set related h

#print axioms context_read
#print axioms context_set
end S6.ScanLine.RecordTransport
