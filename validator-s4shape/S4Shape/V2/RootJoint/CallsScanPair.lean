import S4Shape.V2.RootJoint.CallsBorrowedRead
import S4Shape.V2.RootJoint.CallsScanReturnSuccess
import S4Shape.V2.RootJoint.CallsScanEffects

-- @ref LLP 0002.003#118-s4-the-route — restore every live joint root read after the actual scan returns, using only nine mapped inout cells.
namespace S4Shape.V2.RootJoint.Indentation.Scan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory RootSplit RootSplit.IndentScan
open S4Shape.Callee CallsReadTransport
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem returned_pair {start finish available : Nat} (setup : Setup a c d s start finish available)
    (current : Current a c initial count) (pair : Stages.StatePair a stage c d)
    (effectF : Effect LaserFragment.fn_934 setup.core.source t (scanWritesFor a setup.core.entry.frozen) scanMutable)
    (effectV : Effect shapeScan setup.core.target u (scanWritesFor a setup.core.entry.frozen) scanMutable)
    (memory : PublicEqual (Public a) t u)
    (cells : ∀ cell, setup.core.entry.entries.cells.owns cell → t.state.cells cell = u.state.cells (setup.core.entry.entries.cells.rename cell))
    (post : ScanReturned a setup.core.source s start finish available values t)
    (returnedF : returnValues t values = .ok (.next resumedF)) (returnedV : returnValues u values = .ok (.next resumedV))
    (notResult : ∀ name ∈ Stages.readNames stage, name ≠ "$callResult267") : Stages.StatePair a stage resumedF resumedV := by
  obtain ⟨rf,rv,retF,retV,frameF,frameV,todoF,todoV,scopeF,scopeV,result,readsF,readsV⟩ :=
    return_success setup current pair effectF effectV post
  have eqF := Transition.next.inj (Except.ok.inj (retF.symm.trans returnedF))
  have eqV := Transition.next.inj (Except.ok.inj (retV.symm.trans returnedV))
  subst rf; subst rv
  obtain ⟨parentF,parentV⟩ := parent_effects setup current pair effectF effectV returnedF returnedV
  obtain ⟨bindingsF,_⟩ := live_scalar_bindings current.2.1 (by decide +kernel) (by decide +kernel)
  obtain ⟨bindingsV,_⟩ := live_scalar_bindings pair.live (by decide +kernel) (by decide +kernel)
  have storageF := callStorage_of_prepared setup.core.frozen (binding_names_nodup current.2.1.distinct bindingsF)
    current.2.1.distinct (fun b member => (current.2.1.bounds b member).1)
  have storageV := callStorage_of_prepared setup.core.variant (binding_names_nodup pair.live.distinct bindingsV)
    pair.live.distinct (fun b member => (pair.live.bounds b member).1)
  have lookupF := CallSetup.lookup_ready setup.core.frozen setup.core.readySource (show lexerS3.function LaserFragment.fn_934.name = .ok LaserFragment.fn_934 from rfl)
  have lookupV := CallSetup.lookup_ready setup.core.variant setup.core.readyTarget (show shapeProgram.function shapeScan.name = .ok shapeScan from rfl)
  have forwardF : Forwarding borrowNames c setup.core.entry.frozen := by rw [setup.core.sourceEntry]; exact source_forwarding setup
  have forwardV : Forwarding borrowNames d setup.core.entry.variant := by rw [setup.core.targetEntry]; exact target_forwarding setup
  refine ⟨return_publicEqual memory returnedF returnedV,?_,Split.live_after pair.live parentV,parentV.2.1.trans pair.callers,?_,?_⟩
  · intro name member
    rw [frameF,frameV]
    exact pair.buffers name member
  · intro name member
    rw [readsF name (notResult name member),readsV name (notResult name member)]
    by_cases borrowed : name ∈ borrowNames.map Prod.fst
    · obtain ⟨named,present,eq⟩ := List.mem_map.mp borrowed
      have present' : (name,named.2) ∈ borrowNames := by cases named; cases eq; exact present
      exact forwarded_reads_equal setup.core.entry.entries forwardF forwardV rfl cells present'
    · rw [read_outside_forwarding setup.core.frozen lookupF current.2.1 storageF (source_forwarding setup) rfl effectF borrowed,
        read_outside_forwarding setup.core.variant lookupV pair.live storageV (target_forwarding setup) rfl effectV borrowed]
      exact pair.reads name member
  · rw [frameV]; exact pair.bufferDistinct

#print axioms returned_pair
end S4Shape.V2.RootJoint.Indentation.Scan
