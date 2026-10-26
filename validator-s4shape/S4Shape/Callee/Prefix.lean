import S4Shape.Callee.Local
import S4Shape.V2.ScanValueTransport
import Validator.Lower.FragmentV1.Simulation.Frames.Setup
import Validator.Lower.FragmentV1.Simulation.Frames.Source

-- @ref LLP 0002.003#118-s4-the-route — lift actual local callee executions through call entry and checked return, at arbitrary q.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation.Frames

structure Prefix (q : Program) (a : EntryInput) (before after : Config) where
  count : Nat
  steps : Steps q count before after
  safe : AccessSafe q a count before
  immutable : ImmutablePreserved q a before.state.mem after.state.mem

namespace Prefix

def refl (q : Program) (a : EntryInput) (c : Config) : Prefix q a c c :=
  ⟨0,.refl c,True.intro,fun _ _ _ _ _ => rfl⟩

def trans (first : Prefix q a c d) (second : Prefix q a d e) : Prefix q a c e :=
  ⟨first.count+second.count,first.steps.trans second.steps,
    access_safe_append first.steps first.safe second.safe,
    immutable_trans first.immutable second.immutable⟩

def single (q : Program) (a : EntryInput) (c d : Config)
    (next : step q c = .next d) (safe : SafeTransition q a c.state d.state)
    (immutable : ImmutablePreserved q a c.state.mem d.state.mem) : Prefix q a c d :=
  ⟨1,.single next,by simp only [AccessSafe,next]; exact ⟨safe,True.intro⟩,immutable⟩

end Prefix

theorem SameInterface.regions (h : SameInterface q) (a : EntryInput) :
    entryRegions q a = entryRegions lexerS3 a := by
  simp only [entryRegions,privateFrameRegion,poolRegions,h.entry,h.constants]

theorem SameInterface.contract (h : SameInterface q) (a : EntryInput) (m : Mem) :
    InputContract q a m = InputContract lexerS3 a m := by
  simp only [InputContract,poolsMatch,h.entry,h.constants,h.regions]

theorem call_segment_prefix (q : Program) (a : EntryInput)
    (caller callee stopped resumed : Config)
    (destinations : List Name) (name : Name) (args : List CallArg) (site : Site)
    (rest : List Task) (body : Stmt) (values : List Value) (count : Nat)
    (todo : caller.todo = .stmt (.call destinations name args site) :: rest)
    (prepared : prepareCall q {caller with todo := rest} destinations name args = .ok callee)
    (calleeTodo : callee.todo = [.stmt body])
    (segment : Segment q body {callee with todo := []} .returned values stopped count)
    (safe : AccessSafe q a count callee)
    (immutable : ImmutablePreserved q a callee.state.mem stopped.state.mem)
    (returned : returnValues stopped values = .ok (.next resumed)) :
    Nonempty (Prefix q a caller resumed) := by
  have start : step q caller = .next callee := by
    have h := step_call q {caller with todo := rest} callee destinations name args site prepared
    have restored : {caller with todo := .stmt (.call destinations name args site) :: rest} = caller := by
      cases caller
      simp_all
    exact restored ▸ h
  have preparedEffect := prepareCall_preserves q {caller with todo := rest}
    callee destinations name args prepared
  let first : Prefix q a caller callee := .single q a caller callee start
    (Or.inl preparedEffect.2.2.1) (fun _ _ _ addr _ => congrFun preparedEffect.1 addr)
  have restored : {{callee with todo := []} with todo := [.stmt body]} = callee := by
    cases callee
    simp_all
  let middle : Prefix q a callee stopped :=
    ⟨count,restored ▸ segment.path,safe,immutable⟩
  cases segment with
  | returned path pending scope evaluated =>
    have lastStep : step q stopped = .next resumed :=
      step_pending_return ⟨_,_,pending,evaluated⟩ returned
    have returnedEffect := returnValues_preserves stopped resumed values returned
    let last : Prefix q a stopped resumed := .single q a stopped resumed lastStep
      (Or.inl returnedEffect.2.2.1) (fun _ _ _ addr _ => congrFun returnedEffect.1 addr)
    exact ⟨(first.trans middle).trans last⟩

/-- Reuse exact transport for every unchanged fetched callee. This does not
infer call agreement from equality of the enclosing function alone. -/
theorem unchanged_prefix (h : SameInterface q)
    (path : Steps lexerS3 n c t)
    (calls : V2.ScanValues.CallsAgreeThrough lexerS3 q n c)
    (safe : AccessSafe lexerS3 a n c)
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem) :
    Nonempty (Prefix q a c t) := by
  exact ⟨⟨n,V2.ScanValues.steps_program_transport _ _ h.layouts.symm path calls,
    V2.ScanValues.path_safe_transport _ _ h.layouts.symm (h.regions a).symm path calls safe,
    by simpa only [ImmutablePreserved,h.regions] using immutable⟩⟩

#print axioms call_segment_prefix
#print axioms unchanged_prefix
end S4Shape.Callee
