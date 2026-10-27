import SInline.ScalarEntries
import S4Shape.V2.RootJoint.CallsScalarReturn
import S4Shape.V2.RootJoint.CallsRootResources

-- @ref LLP 0002.003#118-s4-the-route — resume read-only scalar calls in arbitrary live caller frames, retaining actual result assignment and caller continuation.
namespace SInline.ScalarPair
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape
open S4Shape.Callee
open S4Shape.V2.RootJoint.CallsReadTransport
open ScalarEntries
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem scalar_pair (setup : ScalarSetup q fn dst P a c d)
    (liveF : LiveFrame callerF c) (liveV : LiveFrame callerV d)
    (namesF : distinct (callerF.locals.map Local.name) = true)
    (namesV : distinct (callerV.locals.map Local.name) = true)
    (paramsF : ∀ name ∈ callerF.params.flatMap paramNames, name ∈ callerF.locals.map Local.name)
    (paramsV : ∀ name ∈ callerV.params.flatMap paramNames, name ∈ callerV.locals.map Local.name)
    (knownF : lexerS3.function fn.name = .ok fn) (knownV : q.function fn.name = .ok fn)
    (empty : inoutNames fn = []) (one : fn.results = [ty]) (accepted : ty.accepts value = true)
    (declF : callerF.locals.find? (·.name == dst) = some localF)
    (declV : callerV.locals.find? (·.name == dst) = some localV)
    (typedF : localF.ty = ty) (typedV : localV.ty = ty)
    (formalF : ∀ name ∈ callerF.params.flatMap paramNames, name ≠ dst)
    (formalV : ∀ name ∈ callerV.params.flatMap paramNames, name ≠ dst)
    (runF : Segment lexerS3 fn.body setup.source .returned [value] t n)
    (runV : Segment q fn.body setup.target .returned [value] u k)
    (safeF : AccessSafe lexerS3 a n {setup.source with todo := .stmt fn.body :: setup.source.todo})
    (safeV : AccessSafe q a k {setup.target with todo := .stmt fn.body :: setup.target.todo})
    (immutableF : ImmutablePreserved lexerS3 a setup.source.state.mem t.state.mem)
    (immutableV : ImmutablePreserved q a setup.target.state.mem u.state.mem)
    (effectF : Effect fn setup.source t (fun _ => False) [])
    (effectV : Effect fn setup.target u (fun _ => False) []) (memory : PublicEqual (Public a) t u) :
    ∃ resumedF resumedV,
      Nonempty (S4Shape.Callee.Prefix lexerS3 a c resumedF) ∧ Nonempty (S4Shape.Callee.Prefix q a d resumedV) ∧
      Effect callerF c resumedF (fun _ => False) [] ∧ Effect callerV d resumedV (fun _ => False) [] ∧
      resumedF.frame.read resumedF.state dst = .ok value ∧ resumedV.frame.read resumedV.state dst = .ok value ∧
      (∀ name, name ≠ dst → resumedF.frame.read resumedF.state name = c.frame.read c.state name) ∧
      (∀ name, name ≠ dst → resumedV.frame.read resumedV.state name = d.frame.read d.state name) ∧
      PublicEqual (Public a) resumedF resumedV ∧
      resumedF.todo = setup.frozen.rest ∧ resumedV.todo = setup.variant.rest := by
  obtain ⟨bindingsF,formalsF⟩ := live_scalar_bindings liveF namesF paramsF
  obtain ⟨bindingsV,formalsV⟩ := live_scalar_bindings liveV namesV paramsV
  obtain ⟨b,bindingF,localEqF⟩ := Hoare.binding_of_decl liveF.shape declF
  obtain ⟨e,bindingV,localEqV⟩ := Hoare.binding_of_decl liveV.shape declV
  obtain ⟨resumedF,returnedF,parentF,resultF,readsF⟩ := scalar_return setup.frozen setup.readySource
    (CallSetup.lookup_ready setup.frozen setup.readySource knownF) empty one setup.sourceDestination bindingF
    ((congrArg Local.ty localEqF).trans typedF) accepted liveF bindingsF formalsF formalF effectF
  obtain ⟨resumedV,returnedV,parentV,resultV,readsV⟩ := scalar_return setup.variant setup.readyTarget
    (CallSetup.lookup_ready setup.variant setup.readyTarget knownV) empty one setup.targetDestination bindingV
    ((congrArg Local.ty localEqV).trans typedV) accepted liveV bindingsV formalsV formalV effectV
  exact ⟨resumedF,resumedV,call_prefix setup.frozen runF safeF immutableF returnedF,
    call_prefix setup.variant runV safeV immutableV returnedV,parentF,parentV,resultF,resultV,readsF,readsV,
    return_publicEqual memory returnedF returnedV,(setup.frozen.resumed effectF.2.1 returnedF).2.1,
    (setup.variant.resumed effectV.2.1 returnedV).2.1⟩

#print axioms scalar_pair
end SInline.ScalarPair
