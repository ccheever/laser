import S4Shape.V2.Root.ProgressReplay
import Validator.Lower.FragmentV1.Simulation.Frames.Setup
import Validator.Lower.FragmentV1.Simulation.Frames.Source

/-!
[inferred] Lift a scope-local helper refinement through the real call and
return transitions. The root body is never inserted below a continuation.
-- @ref LLP 0002.003#118-s4-the-route — reuse emit/scan segments as actual replay chunks.
-/
namespace S4Shape.V2.RootProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation.Frames

def ReplayPrefix.single (a : EntryInput) (c d : Config)
    (step : Showcase.FragmentV1.step shapeProgram c = .next d)
    (safe : SafeTransition shapeProgram a c.state d.state)
    (immutable : ImmutablePreserved shapeProgram a c.state.mem d.state.mem) :
    ReplayPrefix a c d where
  count := 1
  steps := Steps.single step
  safe := by simp only [AccessSafe,step]; exact ⟨safe,True.intro⟩
  immutable := immutable

theorem segment_prefix (a : EntryInput) (body : Stmt) (callee stopped : Config)
    (values : List Value) (count : Nat) (todo : callee.todo = [.stmt body])
    (segment : Segment shapeProgram body { callee with todo := [] } .returned values stopped count)
    (safe : AccessSafe shapeProgram a count callee)
    (immutable : ImmutablePreserved shapeProgram a callee.state.mem stopped.state.mem) :
    Nonempty (ReplayPrefix a callee stopped) := by
  have restored : { { callee with todo := [] } with todo := [.stmt body] } = callee := by
    cases callee
    simp_all
  exact ⟨⟨count,restored ▸ segment.path,safe,immutable⟩⟩

theorem returning_prefix (a : EntryInput) (body : Stmt) (callee stopped resumed : Config)
    (values : List Value) (count : Nat)
    (segment : Segment shapeProgram body { callee with todo := [] } .returned values stopped count)
    (returned : returnValues stopped values = .ok (.next resumed)) :
    Nonempty (ReplayPrefix a stopped resumed) := by
  cases segment with
  | returned path pending scope evaluated =>
    have next : step shapeProgram stopped = .next resumed :=
      step_pending_return ⟨_,_,pending,evaluated⟩ returned
    have effect := returnValues_preserves stopped resumed values returned
    exact ⟨.single a stopped resumed next (Or.inl effect.2.2.1)
      (fun _ _ _ addr _ => congrFun effect.1 addr)⟩

theorem call_segment_prefix (a : EntryInput) (caller callee stopped resumed : Config)
    (destinations : List Name) (name : Name) (args : List CallArg) (site : Site)
    (rest : List Task) (body : Stmt) (values : List Value) (count : Nat)
    (todo : caller.todo = .stmt (.call destinations name args site) :: rest)
    (prepared : prepareCall shapeProgram { caller with todo := rest } destinations name args = .ok callee)
    (calleeTodo : callee.todo = [.stmt body])
    (segment : Segment shapeProgram body { callee with todo := [] } .returned values stopped count)
    (safe : AccessSafe shapeProgram a count callee)
    (immutable : ImmutablePreserved shapeProgram a callee.state.mem stopped.state.mem)
    (returned : returnValues stopped values = .ok (.next resumed)) :
    Nonempty (ReplayPrefix a caller resumed) := by
  have start : step shapeProgram caller = .next callee := by
    have h := step_call shapeProgram { caller with todo := rest } callee destinations name args site prepared
    have restored : { caller with todo := .stmt (.call destinations name args site) :: rest } = caller := by
      cases caller
      simp_all
    exact restored ▸ h
  have preparedEffect := prepareCall_preserves shapeProgram { caller with todo := rest }
    callee destinations name args prepared
  let first : ReplayPrefix a caller callee := .single a caller callee start
    (Or.inl preparedEffect.2.2.1) (fun _ _ _ addr _ => congrFun preparedEffect.1 addr)
  obtain ⟨bodyPrefix⟩ := segment_prefix a body callee stopped values count calleeTodo segment safe immutable
  obtain ⟨last⟩ := returning_prefix a body callee stopped resumed values count segment returned
  exact ⟨(first.trans bodyPrefix).trans last⟩

#print axioms segment_prefix
#print axioms returning_prefix
#print axioms call_segment_prefix
end S4Shape.V2.RootProgress
