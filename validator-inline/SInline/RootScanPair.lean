import SInline.RootScanForwarding
import S4Shape.V2.RootJoint.CallsBorrowedRead
import SInline.RootScanReturnSuccess
import SInline.RootScanEffects

-- @ref LLP 0002.003#118-s4-the-route — restore every live joint root read after the actual scan returns, using only nine mapped inout cells.
namespace SInline.RootScan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation.Scan RootSplit RootSplit.IndentScan
open S4Shape.Callee S4Shape.V2.RootJoint.CallsReadTransport
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem returned_pair {start finish available : Nat} (setup : Setup a c d s start finish available)
    (current : Current a c initial count) (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (effectF : Effect LaserFragment.fn_934 setup.core.source t (scanWritesFor a setup.core.entry.frozen) scanMutable)
    (effectV : Effect inlineScan setup.core.target u (scanWritesFor a setup.core.entry.frozen) scanMutable)
    (memory : PublicEqual (Public a) t u)
    (cells : ∀ cell, setup.core.entry.entries.cells.owns cell → t.state.cells cell = u.state.cells (setup.core.entry.entries.cells.rename cell))
    (post : ScanReturned a setup.core.source s start finish available values t)
    (returnedF : returnValues t values = .ok (.next resumedF)) (returnedV : returnValues u values = .ok (.next resumedV))
    (notResult : ∀ name ∈ Stages.readNames stage, name ≠ "$callResult267") : Stages.StatePair a stage resumedF (Projection.config S4Shape.V2.shapeRoot.locals.length resumedV) := by
  obtain ⟨rf,rv,retF,retV,frameF,frameV,todoF,todoV,scopeF,scopeV,result,readsF,readsV⟩ :=
    return_success setup current pair liveV effectF effectV post
  have eqF := Transition.next.inj (Except.ok.inj (retF.symm.trans returnedF))
  have eqV := Transition.next.inj (Except.ok.inj (retV.symm.trans returnedV))
  subst rf; subst rv
  obtain ⟨parentF,parentV⟩ := parent_effects setup current pair liveV effectF effectV returnedF returnedV
  obtain ⟨bindingsF,_⟩ := live_scalar_bindings current.2.1 (by decide +kernel) (by decide +kernel)
  obtain ⟨bindingsV,_⟩ := live_scalar_bindings liveV (by decide +kernel) (by decide +kernel)
  have storageF := callStorage_of_prepared setup.core.frozen (binding_names_nodup current.2.1.distinct bindingsF)
    current.2.1.distinct (fun b member => (current.2.1.bounds b member).1)
  have storageV := callStorage_of_prepared setup.core.variant (binding_names_nodup liveV.distinct bindingsV)
    liveV.distinct (fun b member => (liveV.bounds b member).1)
  have lookupF := CallSetup.lookup_ready setup.core.frozen setup.core.readySource (show lexerS3.function LaserFragment.fn_934.name = .ok LaserFragment.fn_934 from rfl)
  have lookupV := CallSetup.lookup_ready setup.core.variant setup.core.readyTarget (show inlineProgram.function inlineScan.name = .ok inlineScan from rfl)
  have forwardF : Forwarding borrowNames c setup.core.entry.frozen := by rw [setup.core.sourceEntry]; exact source_forwarding setup
  have forwardV : Forwarding borrowNames d setup.core.entry.variant := by rw [setup.core.targetEntry]; exact target_forwarding setup
  have finalMemory : PublicEqual (Public a) resumedF resumedV := return_publicEqual memory returnedF returnedV
  refine ⟨finalMemory,?_,Projection.root_live resumedV (Split.live_after liveV parentV),parentV.2.1.trans pair.callers,?_,?_⟩
  · intro name member
    change resumedF.frame.buffer name=resumedV.frame.buffer name
    rw [frameF,frameV]
    exact pair.buffers name member
  · intro name member
    change resumedF.frame.read resumedF.state name=(Projection.config S4Shape.V2.shapeRoot.locals.length resumedV).frame.read resumedV.state name
    rw [Projection.named_read S4Shape.V2.shapeRoot inlineRoot resumedV root_original_locals (Split.live_after liveV parentV).shape name
      (RootProjection.stage_names stage name member)]
    rw [readsF name (notResult name member),readsV name (notResult name member)]
    by_cases borrowed : name ∈ borrowNames.map Prod.fst
    · obtain ⟨named,present,eq⟩ := List.mem_map.mp borrowed
      have present' : (name,named.2) ∈ borrowNames := by cases named; cases eq; exact present
      exact forwarded_reads_equal setup.core.entry.entries forwardF forwardV rfl cells present'
    · rw [read_outside_forwarding setup.core.frozen lookupF current.2.1 storageF (source_forwarding setup) rfl effectF borrowed,
        read_outside_forwarding setup.core.variant lookupV liveV storageV (target_forwarding setup) rfl effectV borrowed]
      exact RootPairRead.named pair liveV name member
  · change distinct (resumedV.frame.buffers.map (·.name))=true
    rw [frameV]; exact pair.bufferDistinct

#print axioms returned_pair
end SInline.RootScan
