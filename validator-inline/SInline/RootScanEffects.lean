import SInline.RootScanPrepared
import S4Shape.Callee.PrepEffects
import S4Shape.V2.RootJoint.CallsScalarReturn

-- @ref LLP 0002.003#118-s4-the-route — lift actual scan returns to complete root Effects using only proved preparation storage and explicit forwarding.
namespace SInline.RootScan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation.Scan RootSplit RootSplit.IndentScan
open S4Shape.Callee S4Shape.V2.RootJoint.CallsReadTransport
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem parent_effects {start finish available : Nat} (setup : Setup a c d s start finish available)
    (current : Current a c initial count) (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (effectF : Effect LaserFragment.fn_934 setup.core.source t (scanWritesFor a setup.core.entry.frozen) scanMutable)
    (effectV : Effect inlineScan setup.core.target u (scanWritesFor a setup.core.entry.frozen) scanMutable)
    (returnedF : returnValues t values = .ok (.next resumedF)) (returnedV : returnValues u values = .ok (.next resumedV)) :
    Effect LaserFragment.fn_935 c resumedF (rootWrites a) [] ∧ Effect inlineRoot d resumedV (rootWrites a) [] := by
  obtain ⟨bindingsF,formalsF⟩ := live_scalar_bindings current.2.1 (by decide +kernel) (by decide +kernel)
  obtain ⟨bindingsV,formalsV⟩ := live_scalar_bindings liveV (by decide +kernel) (by decide +kernel)
  have lookupF := CallSetup.lookup_ready setup.core.frozen setup.core.readySource (show lexerS3.function LaserFragment.fn_934.name = .ok LaserFragment.fn_934 from rfl)
  have lookupV := CallSetup.lookup_ready setup.core.variant setup.core.readyTarget (show inlineProgram.function inlineScan.name = .ok inlineScan from rfl)
  have storageF := callStorage_of_prepared setup.core.frozen (binding_names_nodup current.2.1.distinct bindingsF)
    current.2.1.distinct (fun b member => (current.2.1.bounds b member).1)
  have storageV := callStorage_of_prepared setup.core.variant (binding_names_nodup liveV.distinct bindingsV)
    liveV.distinct (fun b member => (liveV.bounds b member).1)
  have policyF : ReadonlyPolicy setup.core.frozen LaserFragment.fn_935 [] scanMutable := by
    apply readonlyPolicy_of_forwarded setup.core.frozen lookupF current.2.1 setup.core.frozen.bindings formalsF
    · intro name member _; rw [setup.sourceDestinations]; change name ∈ ["n@4773","tok_cap@4807"] at member; simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> decide
    · exact scan_forwarded_readonly setup.sourceState setup.sourceBad
  have policyV : ReadonlyPolicy setup.core.variant inlineRoot [] scanMutable := by
    apply readonlyPolicy_of_forwarded setup.core.variant lookupV liveV setup.core.variant.bindings formalsV
    · intro name member _; rw [setup.targetDestinations]; change name ∈ ["n@4773","tok_cap@4807"] at member; simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> decide
    · exact scan_forwarded_readonly setup.targetState setup.targetBad
  have contained : ∀ addr, scanWritesFor a setup.core.entry.frozen addr → rootWrites a addr := by
    have pre := setup.core.entry.pre
    rw [setup.core.sourceInput] at pre
    rw [V2.ScanMemory.scan_writes_eq pre.2.1 pre.2.2]
    intro addr written
    exact token_range_root a s.ntok (finish-start) (by
      obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,credit,room⟩ := pre.2.1
      have paid := credit.1
      omega) addr written
  exact ⟨call_effect_of_storage setup.core.frozen storageF current.2.1.distinct policyF contained effectF returnedF,
    call_effect_of_storage setup.core.variant storageV liveV.distinct policyV contained effectV returnedV⟩

#print axioms parent_effects
end SInline.RootScan
