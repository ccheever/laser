import SClean.PoolFrames

/-!
[inferred] Argument preparation retains scalar cells and borrow identities
while forwarding relocated pool descriptors. This proves the call preparation
part of IR transport, independently of field/lane memory transport.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — carry readonly pool placement through real source calls.
-/
namespace SClean.PoolCalls
open Validator Showcase.FragmentV1 PoolExpressions PoolFrames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def prepared (move : Addr → Addr) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access) (acc : Prepared) : Prepared :=
  {acc with callee := frame move acc.callee, state := heap acc.state memory initialized accesses}

theorem value (move : Addr → Addr) (caller : Frame) (acc : Prepared) (memory : Mem) (initialized : Addr → Bool)
    (accesses : List Access) (destination : Name) (expr : Expr) :
    prepareArg (frame move caller) (prepared move memory initialized accesses acc) (.value destination) (.value expr) =
      (prepareArg caller acc (.value destination) (.value expr)).map (prepared move memory initialized accesses) := by
  simp only [prepareArg,prepared,PoolExpressions.roots,
    PoolExpressions.expression move caller acc.state (heap acc.state memory initialized accesses) rfl expr,PoolFrames.write]
  cases reads : Showcase.FragmentV1.reads caller expr with
  | error message => rfl
  | ok roots =>
    simp only [reads,Bind.bind,Except.bind]
    split
    · rfl
    · split
      · rfl
      · cases evaluated : eval caller acc.state expr with
        | error message => rfl
        | ok value =>
          simp only [evaluated,Bind.bind,Except.bind]
          cases acc.callee.write acc.state destination value <;> rfl

theorem inout (move : Addr → Addr) (caller : Frame) (acc : Prepared) (memory : Mem) (initialized : Addr → Bool)
    (accesses : List Access) (destinations names : List Name) :
    prepareArg (frame move caller) (prepared move memory initialized accesses acc) (.inout destinations) (.inout names) =
      (prepareArg caller acc (.inout destinations) (.inout names)).map (prepared move memory initialized accesses) := by
  simp only [prepareArg,prepared,PoolFrames.rootBindings]
  cases source : Showcase.FragmentV1.rootBindings caller names with
  | error message => rfl
  | ok sources =>
    simp only [source,Bind.bind,Except.bind]
    cases target : Showcase.FragmentV1.rootBindings acc.callee destinations with
    | error message => rfl
    | ok targets =>
      simp only [target,Bind.bind,Except.bind]
      split
      · rfl
      · cases first : sources.head?.toExcept "empty inout" with
        | error message => rfl
        | ok first =>
          simp only [first,Bind.bind,Except.bind]
          split
          · rfl
          · split
            · rfl
            · split
              · rfl
              · rfl

theorem bufferArg (move : Addr → Addr) (caller : Frame) (acc : Prepared) (memory : Mem) (initialized : Addr → Bool)
    (accesses : List Access) (spec : BufferParam) (name : Name) :
    prepareArg (frame move caller) (prepared move memory initialized accesses acc) (.buffer spec) (.buffer name) =
      (prepareArg caller acc (.buffer spec) (.buffer name)).map (prepared move memory initialized accesses) := by
  simp only [prepareArg,prepared,PoolExpressions.lookup,PoolFrames.any_name]
  cases found : caller.buffer name with
  | error message => rfl
  | ok descriptor =>
    simp only [found,Except.map,Bind.bind,Except.bind,buffer]
    split
    · rfl
    · split
      · rfl
      · split
        · rfl
        · simp only [Pure.pure,Except.pure,prepared,frame,List.map_append,List.map_cons,List.map_nil,buffer]

theorem arg (move : Addr → Addr) (caller : Frame) (acc : Prepared) (memory : Mem) (initialized : Addr → Bool)
    (accesses : List Access) (param : Param) (argument : CallArg) :
    prepareArg (frame move caller) (prepared move memory initialized accesses acc) param argument =
      (prepareArg caller acc param argument).map (prepared move memory initialized accesses) := by
  cases param <;> cases argument
  all_goals first
    | exact value move caller acc memory initialized accesses _ _
    | exact inout move caller acc memory initialized accesses _ _
    | exact bufferArg move caller acc memory initialized accesses _ _
    | rfl

theorem args (move : Addr → Addr) (caller : Frame) (acc : Prepared) (memory : Mem) (initialized : Addr → Bool)
    (accesses : List Access) (params : List Param) (arguments : List CallArg) :
    prepareArgs (frame move caller) (prepared move memory initialized accesses acc) params arguments =
      (prepareArgs caller acc params arguments).map (prepared move memory initialized accesses) := by
  induction params generalizing acc arguments with
  | nil => cases arguments <;> rfl
  | cons param params ih =>
    cases arguments with
    | nil => rfl
    | cons argument arguments =>
      simp only [prepareArgs,arg]
      cases actual : prepareArg caller acc param argument with
      | error message => rfl
      | ok next =>
        simpa only [Except.map,Bind.bind,Except.bind] using ih next arguments

#print axioms value
#print axioms inout
#print axioms bufferArg
end SClean.PoolCalls
