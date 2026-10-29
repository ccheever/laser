import SClean.PoolExpressions

/-!
[inferred] Frame allocation and scalar/inout cells commute with pool-address
relocation. The heap replacement is explicit and is not assumed to preserve
any memory access; those accesses need their own adapter.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport source frames without changing locals or root identities.
-/
namespace SClean.PoolFrames
open Validator Showcase.FragmentV1 PoolExpressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def heap (state : State) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access) : State :=
  {state with mem := memory, initialized := initialized, accesses := accesses}

theorem write (move : Addr → Addr) (f : Frame) (s : State) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access)
    (name : Name) (value : Value) :
    (frame move f).write (heap s memory initialized accesses) name value =
      (f.write s name value).map (fun next => heap next memory initialized accesses) := by
  simp only [Frame.write,PoolExpressions.binding]
  cases f.binding name with
  | error message => rfl
  | ok binding =>
    simp only [Bind.bind,Except.bind]
    by_cases accepts : binding.decl.ty.accepts value = true
    · simp only [accepts,↓reduceIte,Pure.pure,Except.pure,Except.map,State.setCell,heap]
    · simp [accepts,Except.map]; rfl

theorem allocate (move : Addr → Addr) (fn : Function) (s : State) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access) :
    allocateFrame fn (heap s memory initialized accesses) =
      (allocateFrame fn s).map (fun (f,next) => (frame move f,heap next memory initialized accesses)) := by
  simp only [allocateFrame,heap,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure]
  split
  · rfl
  · split
    · rfl
    · rfl

theorem rootBindings (move : Addr → Addr) (f : Frame) (names : List Name) :
    Showcase.FragmentV1.rootBindings (frame move f) names = Showcase.FragmentV1.rootBindings f names := rfl

theorem forward (move : Addr → Addr) (b : Buffer) (name : Name) (writable : Bool) :
    buffer move {b with name := name,writable := writable} = {buffer move b with name := name,writable := writable} := rfl

theorem names (move : Addr → Addr) (f : Frame) :
    ((frame move f).buffers.map (·.name)) = f.buffers.map (·.name) := by simp [frame,buffer,List.map_map]

theorem any_name (move : Addr → Addr) (f : Frame) (name : Name) :
    (frame move f).buffers.any (·.name == name) = f.buffers.any (·.name == name) := by simp [frame,buffer,List.any_map,Function.comp_def]

theorem constant_filter (move : Addr → Addr) (f : Frame) :
    (frame move f).buffers.filter (·.role == .constant) = (f.buffers.filter (·.role == .constant)).map (buffer move) := by
  simp [frame,buffer,List.filter_map,Function.comp_def]

theorem assignValues (move : Addr → Addr) (f : Frame) (s : State) (memory : Mem) (initialized : Addr → Bool)
    (accesses : List Access) (names : List Name) (values : List Value) :
    Showcase.FragmentV1.assignValues (frame move f) (heap s memory initialized accesses) names values =
      (Showcase.FragmentV1.assignValues f s names values).map (fun next => heap next memory initialized accesses) := by
  induction names generalizing s values with
  | nil => cases values <;> rfl
  | cons name names ih =>
    cases values with
    | nil => rfl
    | cons value values =>
      simp only [Showcase.FragmentV1.assignValues,write]
      cases f.write s name value with
      | error message => rfl
      | ok next => exact ih next values

#print axioms write
#print axioms assignValues
end SClean.PoolFrames
