import S4Shape.V2.RootJoint.CallsScalarReturn
import S4Shape.V2.RootJoint.CallsRootResources

-- @ref LLP 0002.003#118-s4-the-route — resume paired read-only scalar calls using only their live root reads and public memory.
namespace S4Shape.V2.RootJoint.CallsReadTransport
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem scalar_pair (setup : ScalarSetup fn dst P a c d)
    (current : RootSplit.Current a c s count) (pair : RootMemory.Stages.StatePair a stage c d)
    (knownF : lexerS3.function fn.name = .ok fn) (knownV : shapeProgram.function fn.name = .ok fn)
    (empty : inoutNames fn = []) (one : fn.results = [ty]) (accepted : ty.accepts value = true)
    (declF : LaserFragment.fn_935.locals.find? (·.name == dst) = some localF)
    (declV : shapeRoot.locals.find? (·.name == dst) = some localV)
    (typedF : localF.ty = ty) (typedV : localV.ty = ty)
    (formalF : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ≠ dst)
    (formalV : ∀ name ∈ shapeRoot.params.flatMap paramNames, name ≠ dst)
    (runF : Segment lexerS3 fn.body setup.source .returned [value] t n)
    (runV : Segment shapeProgram fn.body setup.target .returned [value] u k)
    (safeF : AccessSafe lexerS3 a n {setup.source with todo := .stmt fn.body :: setup.source.todo})
    (safeV : AccessSafe shapeProgram a k {setup.target with todo := .stmt fn.body :: setup.target.todo})
    (immutableF : ImmutablePreserved lexerS3 a setup.source.state.mem t.state.mem)
    (immutableV : ImmutablePreserved shapeProgram a setup.target.state.mem u.state.mem)
    (effectF : Effect fn setup.source t (fun _ => False) [])
    (effectV : Effect fn setup.target u (fun _ => False) []) (memory : PublicEqual (Public a) t u) :
    ∃ resumedF resumedV,
      Nonempty (S4Shape.Callee.Prefix lexerS3 a c resumedF) ∧ Nonempty (S4Shape.Callee.Prefix shapeProgram a d resumedV) ∧
      Effect LaserFragment.fn_935 c resumedF (fun _ => False) [] ∧ Effect shapeRoot d resumedV (fun _ => False) [] ∧
      resumedF.frame.read resumedF.state dst = .ok value ∧ resumedV.frame.read resumedV.state dst = .ok value ∧
      (∀ name, name ≠ dst → resumedF.frame.read resumedF.state name = c.frame.read c.state name) ∧
      (∀ name, name ≠ dst → resumedV.frame.read resumedV.state name = d.frame.read d.state name) ∧
      PublicEqual (Public a) resumedF resumedV ∧
      resumedF.todo = setup.frozen.rest ∧ resumedV.todo = setup.variant.rest := by
  obtain ⟨bindingsF,formalsF⟩ := live_scalar_bindings current.2.1 (by decide +kernel) (by decide +kernel)
  obtain ⟨bindingsV,formalsV⟩ := live_scalar_bindings pair.live (by decide +kernel) (by decide +kernel)
  obtain ⟨b,bindingF,localEqF⟩ := Hoare.binding_of_decl current.2.1.shape declF
  obtain ⟨e,bindingV,localEqV⟩ := Hoare.binding_of_decl pair.live.shape declV
  obtain ⟨resumedF,returnedF,parentF,resultF,readsF⟩ := scalar_return setup.frozen setup.readySource
    (CallSetup.lookup_ready setup.frozen setup.readySource knownF) empty one setup.sourceDestination bindingF
    ((congrArg Local.ty localEqF).trans typedF) accepted current.2.1 bindingsF formalsF formalF effectF
  obtain ⟨resumedV,returnedV,parentV,resultV,readsV⟩ := scalar_return setup.variant setup.readyTarget
    (CallSetup.lookup_ready setup.variant setup.readyTarget knownV) empty one setup.targetDestination bindingV
    ((congrArg Local.ty localEqV).trans typedV) accepted pair.live bindingsV formalsV formalV effectV
  exact ⟨resumedF,resumedV,call_prefix setup.frozen runF safeF immutableF returnedF,
    call_prefix setup.variant runV safeV immutableV returnedV,parentF,parentV,resultF,resultV,readsF,readsV,
    return_publicEqual memory returnedF returnedV,(setup.frozen.resumed effectF.2.1 returnedF).2.1,
    (setup.variant.resumed effectV.2.1 returnedV).2.1⟩

#print axioms scalar_pair
end S4Shape.V2.RootJoint.CallsReadTransport
