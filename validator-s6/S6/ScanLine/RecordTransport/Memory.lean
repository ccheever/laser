import S6.ScanLine.RecordTransport.Operations

/-!
[inferred] Identical descriptors and complete heap equality give identical
shared-memory operations. Local record updates preserve field correspondence.
-- @ref LLP 0002.003.001#8-the-s6-pilot — full memory and local-target transport.
-/
namespace S6.ScanLine.RecordTransport
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
variable {layouts : List Layout}
variable {left right : Surface.Context} {target : Target} {x y a b : Val}

theorem address_eq (related : ContextRel left right) :
    Surface.address layouts left name index field write = Surface.address layouts right name index field write := by
  simp only [Surface.address,context_buffer related,related.heap]

theorem read_field_eq (related : ContextRel left right) :
    readField layouts left name index field = readField layouts right name index field := by
  simp only [readField,address_eq related,related.heap]

theorem read_record_eq (related : ContextRel left right) :
    readRecord layouts left name index = readRecord layouts right name index := by
  simp only [readRecord,context_buffer related]
  congr 1
  funext descriptor
  congr 1
  funext layout
  have reads : (fun fld : Field => do pure (fld.name,← readField layouts left name index fld.name)) =
      (fun fld : Field => do pure (fld.name,← readField layouts right name index fld.name)) := by
    funext field
    rw [read_field_eq related]
  rw [reads]

theorem target_read (related : ContextRel left right) :
    EvalRel ValueRel (target.read left) (target.read right) := by
  cases target with
  | «local» name => exact context_read related
  | field name field => exact eval_bind (context_read related) (fun _ _ h => get_field h)
  | memory buffer field address => rw [Target.read,Target.read,related.heap]; exact eval_refl

def writeRecord (context : Surface.Context) (name field : String) (value record : Val) : Surface.EvalM Surface.Context :=
  match record with
  | .record fields => pure (context.set name (.record ((field,value)::fields.filter (·.1 != field))))
  | _ => throw (.invalid "expected source record")

theorem write_record (related : ContextRel left right) (value : ValueRel x y) (record : ValueRel a b) :
    EvalRel ContextRel (writeRecord left name field x a) (writeRecord right name field y b) := by
  cases record with
  | same =>
    cases a
    all_goals first | exact .error _ | exact .ok (context_set related (record_set (.same _) value))
  | record fields fields' h => exact .ok (context_set related (record_set (.record fields fields' h) value))

theorem target_write (related : ContextRel left right) (value : ValueRel x y) :
    EvalRel ContextRel (target.write left x) (target.write right y) := by
  cases target with
  | «local» name => exact .ok (context_set related value)
  | field name field => exact eval_bind (context_read related) (fun _ _ h => write_record (name := name) (field := field) related value h)
  | memory buffer field address =>
    cases value with
    | same =>
      cases x <;> simp only [Target.write]
      all_goals repeat' first
        | (solve | exact .error _)
        | (solve | rw [←related.heap]; exact .ok (context_heap related))
        | split
    | record => exact .error _

#print axioms target_write
end S6.ScanLine.RecordTransport
