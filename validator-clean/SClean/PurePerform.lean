import SClean.PureMemory

/-!
[inferred] Include empty continuation stacks in pure interpreter transport.
Falling through an empty-result helper resumes its real suspended caller;
other fallthrough diagnostics are preserved exactly.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — cover every non-memory interpreter control configuration.
-/
namespace SClean.PurePerform
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolExpressions PoolFrames PoolConfig
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def supported (c : Config) : Bool :=
  match c.todo with | [] => true | item::_ => PureTasks.supported item

theorem empty (move : Addr → Addr) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access)
    (p : Program) (c : Config) (todo : c.todo = []) :
    perform p (config move memory initialized accesses c) =
      (perform p c).map (transition move memory initialized accesses) := by
  have todoMoved : (config move memory initialized accesses c).todo = c.todo := rfl
  have resultsMoved : (config move memory initialized accesses c).frame.results.isEmpty = c.frame.results.isEmpty := rfl
  have callersMoved : (config move memory initialized accesses c).callers.isEmpty = c.callers.isEmpty := by
    change (c.callers.map (caller move)).isEmpty = c.callers.isEmpty
    cases c.callers <;> rfl
  unfold perform
  rw [todoMoved,todo,resultsMoved,callersMoved]
  cases results : c.frame.results.isEmpty with
  | false => rfl
  | true =>
    cases emptyCallers : c.callers.isEmpty with
    | true => rfl
    | false => exact PoolConfig.returns move memory initialized accesses c []

theorem transport (move : Addr → Addr) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access)
    (p : Program) (c : Config) (eligible : supported c = true) :
    perform p (config move memory initialized accesses c) =
      (perform p c).map (transition move memory initialized accesses) := by
  cases todo : c.todo with
  | nil => exact empty move memory initialized accesses p c todo
  | cons item rest =>
    have known : PureTasks.supported item = true := by simpa only [supported,todo] using eligible
    have rebuild : {c with todo := item::rest} = c := by cases c; simp_all
    have result := PureTasks.task move memory initialized accesses p {c with todo := rest} item known
    simpa only [rebuild] using result

theorem next_memory (p : Program) (c next : Config) (eligible : supported c = true)
    (performed : perform p c = .ok (.next next)) :
    next.state.mem = c.state.mem ∧ next.state.initialized = c.state.initialized ∧ next.state.accesses = c.state.accesses := by
  have transported := transport id c.state.mem c.state.initialized c.state.accesses p c eligible
  rw [PoolIdentity.config,performed] at transported
  have fixed : next = config id c.state.mem c.state.initialized c.state.accesses next :=
    Transition.next.inj (Except.ok.inj transported)
  exact PureMemory.framed c next fixed

theorem halt_memory (p : Program) (c final : Config) (outcome : Outcome) (eligible : supported c = true)
    (performed : perform p c = .ok (.halt outcome final)) :
    final.state.mem = c.state.mem ∧ final.state.initialized = c.state.initialized ∧ final.state.accesses = c.state.accesses := by
  have transported := transport id c.state.mem c.state.initialized c.state.accesses p c eligible
  rw [PoolIdentity.config,performed] at transported
  have fixed : final = config id c.state.mem c.state.initialized c.state.accesses final :=
    (Transition.halt.inj (Except.ok.inj transported)).2
  exact PureMemory.framed c final fixed

#print axioms transport
#print axioms next_memory
end SClean.PurePerform
