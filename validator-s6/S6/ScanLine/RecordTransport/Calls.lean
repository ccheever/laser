import S6.ScanLine.RecordTransport.Memory

/-!
[inferred] Argument borrowing, parameter binding and ordered copy-out preserve
record lookup correspondence without changing any actual permission list.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic source call transport.
-/
namespace S6.ScanLine.RecordTransport
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def NamedRel (left right : String × Val) : Prop := left.1 = right.1 ∧ ValueRel left.2 right.2
abbrev BindingsRel := ListRel NamedRel

theorem bindings_refl : BindingsRel bindings bindings := by
  induction bindings with
  | nil => exact .nil
  | cons pair rest ih => exact .cons ⟨rfl,.same _⟩ ih

theorem bindings_lookup (related : BindingsRel left right) : FieldRel (lookup left name) (lookup right name) := by
  induction related with
  | nil => exact .none
  | @cons a b left right h tail ih =>
    rcases a with ⟨key,value⟩
    rcases b with ⟨key',value'⟩
    obtain ⟨rfl,values⟩ := h
    simp only [lookup_cons]
    split
    · exact .some values
    · exact ih

theorem bindings_append (related : BindingsRel left right) (value : ValueRel x y) :
    BindingsRel (left++[(name,x)]) (right++[(name,y)]) :=
  list_append related (.cons ⟨rfl,value⟩ .nil)

theorem record_value (related : BindingsRel left right) : ValueRel (.record left) (.record right) :=
  .record left right (fun _ => bindings_lookup related)

theorem call_entry (contexts : ContextRel left right) (bindings : BindingsRel actuals actuals') :
    ContextRel (callEntry left actuals) (callEntry right actuals') :=
  ⟨fun _ => bindings_lookup bindings,rfl,contexts.heap,contexts.reservations⟩

def PreparedRel (a b : Val × Option String × List (String × Bool) × List String) : Prop :=
  ValueRel a.1 b.1 ∧ a.2 = b.2

theorem prepared_refl : EvalRel PreparedRel value value := by
  cases value with
  | error error => exact .error error
  | ok tuple => exact .ok ⟨.same _,rfl⟩

theorem prepare_argument (contexts : ContextRel left right) (value : ValueRel x y) :
    EvalRel PreparedRel (prepareArgument left loans readonly param actual x)
      (prepareArgument right loans readonly param actual y) := by
  cases value with
  | same =>
    unfold prepareArgument
    rw [contexts.reservations]
    exact prepared_refl
  | record a b fields =>
    simp only [prepareArgument,←contexts.reservations]
    repeat' first
      | (solve | exact .error _)
      | (solve | exact .ok ⟨.record a b fields,rfl⟩)
      | split

theorem call_exit (callers : ContextRel left right) (callees : ContextRel a b) :
    ContextRel (callExit left a) (callExit right b) :=
  ⟨callers.locals,callers.buffers,callees.heap,callers.reservations⟩

theorem copy_fold (callers : ContextRel left right) (callees : ContextRel a b) (copies : List (String × String)) :
    EvalRel ContextRel
      (copies.foldlM (fun c (param,root) => do pure (c.set root (← a.read param))) left)
      (copies.foldlM (fun c (param,root) => do pure (c.set root (← b.read param))) right) := by
  induction copies generalizing left right with
  | nil => exact .ok callers
  | cons pair rest ih =>
    rcases pair with ⟨param,root⟩
    simp only [List.foldlM]
    have reads := context_read (name := param) callees
    apply eval_bind (eval_bind reads (fun _ _ h => EvalRel.ok (context_set callers h)))
    intro x y h
    exact ih h

theorem copy_out (callers : ContextRel left right) (callees : ContextRel a b) :
    EvalRel ContextRel (copyOut left a copies) (copyOut right b copies) :=
  copy_fold (call_exit callers callees) callees copies

#print axioms copy_out
#print axioms prepare_argument
end S6.ScanLine.RecordTransport
