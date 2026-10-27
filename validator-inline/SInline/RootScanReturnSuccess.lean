import SInline.RootScanRuns
import S4Shape.V2.RootJoint.CallsSingleReturn

-- @ref LLP 0002.003#118-s4-the-route — discharge both actual root scan result assignments from S3's returned value and each prepared frame's metadata.
namespace SInline.RootScan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation.Scan RootSplit RootSplit.IndentScan
open S4Shape.V2.RootJoint.CallsReadTransport
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem return_success {start finish available : Nat} (setup : Setup a c d s start finish available)
    (current : Current a c initial count) (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (effectF : Effect LaserFragment.fn_934 setup.core.source t (scanWritesFor a setup.core.entry.frozen) scanMutable)
    (effectV : Effect inlineScan setup.core.target u (scanWritesFor a setup.core.entry.frozen) scanMutable)
    (post : ScanReturned a setup.core.source s start finish available values t) :
    ∃ resumedF resumedV, returnValues t values = .ok (.next resumedF) ∧ returnValues u values = .ok (.next resumedV) ∧
      resumedF.frame = c.frame ∧ resumedV.frame = d.frame ∧
      resumedF.todo = setup.core.frozen.rest ∧ resumedV.todo = setup.core.variant.rest ∧
      resumedF.callers = c.callers ∧ resumedV.callers = d.callers ∧
      (∃ code, values = [u32 code] ∧ resumedF.frame.read resumedF.state "$callResult267" = .ok (u32 code) ∧
        resumedV.frame.read resumedV.state "$callResult267" = .ok (u32 code)) ∧
      (∀ name, name ≠ "$callResult267" → resumedF.frame.read resumedF.state name = c.frame.read t.state name) ∧
      (∀ name, name ≠ "$callResult267" → resumedV.frame.read resumedV.state name = d.frame.read u.state name) := by
  obtain ⟨after,cursor,badCol,code,valuesEq,_⟩ := post
  subst values
  obtain ⟨b,bindingF,declF⟩ := Hoare.binding_of_decl current.2.1.shape
    (show LaserFragment.fn_935.locals.find? (·.name == "$callResult267") =
      some ⟨"$callResult267",.int .w32 .unsigned .machine,"$callResult267"⟩ from rfl)
  obtain ⟨e,bindingV,declV⟩ := Hoare.binding_of_decl liveV.shape
    (show inlineRoot.locals.find? (·.name == "$callResult267") =
      some ⟨"$callResult267",.int .w32 .unsigned .machine,"$callResult267"⟩ from rfl)
  obtain ⟨resumedF,returnedF,frameF,todoF,callersF,resultF,readsF⟩ := single_return setup.core.frozen setup.core.readySource
    rfl setup.sourceDestinations bindingF (congrArg Local.ty declF) (value := u32 code) rfl current.2.1.distinct effectF.1 effectF.2.1
  obtain ⟨resumedV,returnedV,frameV,todoV,callersV,resultV,readsV⟩ := single_return setup.core.variant setup.core.readyTarget
    rfl setup.targetDestinations bindingV (congrArg Local.ty declV) (value := u32 code) rfl liveV.distinct effectV.1 effectV.2.1
  exact ⟨resumedF,resumedV,returnedF,returnedV,frameF,frameV,todoF,todoV,callersF,callersV,
    ⟨code,rfl,resultF,resultV⟩,readsF,readsV⟩

#print axioms return_success
end SInline.RootScan
