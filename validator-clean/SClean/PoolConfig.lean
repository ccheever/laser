import SClean.PoolCalls

/-!
[inferred] Relocate current and suspended IR frames while retaining control,
locals, and borrow identity. Returning to a suspended caller commutes with
this transformation, including actual result assignments.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport call stacks rather than assuming root-only pool independence.
-/
namespace SClean.PoolConfig
open Validator Showcase.FragmentV1 PoolExpressions PoolFrames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def caller (move : Addr → Addr) (c : Caller) : Caller := {c with frame := frame move c.frame}

def config (move : Addr → Addr) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access) (c : Config) : Config :=
  {c with state := heap c.state memory initialized accesses,frame := frame move c.frame,callers := c.callers.map (caller move)}

def transition (move : Addr → Addr) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access) : Transition → Transition
  | .next c => .next (config move memory initialized accesses c)
  | .halt outcome c => .halt outcome (config move memory initialized accesses c)

theorem returns (move : Addr → Addr) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access)
    (c : Config) (values : List Value) :
    returnValues (config move memory initialized accesses c) values =
      (returnValues c values).map (transition move memory initialized accesses) := by
  simp only [returnValues,config,frame]
  split
  · rename_i invalid
    simp only [invalid,↓reduceIte,Except.map,Bind.bind,Except.bind]
    rfl
  · rename_i valid
    cases callers : c.callers with
    | nil => simp only [List.map_nil,Pure.pure,Except.pure,Except.map,transition,config,frame,callers]
    | cons first rest =>
      simp only [callers,List.map_cons,caller,PoolFrames.assignValues]
      cases assigned : assignValues first.frame c.state first.destinations values with
      | error message => rfl
      | ok next => rfl

theorem collisions (move : Addr → Addr) (left right : List Buffer) :
    (left.map (buffer move)).any (fun b => (right.map (buffer move)).any (fun other => other.name == b.name)) =
      left.any (fun b => right.any (fun other => other.name == b.name)) := by
  simp [List.any_map,Function.comp_def,buffer]

#print axioms returns
end SClean.PoolConfig
