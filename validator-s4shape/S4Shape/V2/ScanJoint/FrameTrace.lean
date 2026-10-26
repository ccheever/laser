import S4Shape.V2.ScanJoint.HelperTraceRuns

-- @ref LLP 0002.003#118-s4-the-route — replay frame's four real stores with the same common trace, reusing its closed source certificates and excluding calls by syntax.
namespace S4Shape.V2.ScanJoint.HelperTrace
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee S4Shape.Callee.LiteWire
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem frame_regions (interface : SameInterface q) :
    OrdinaryRegions q LaserFragment.fn_946 FramePre := by
  intro i name member b lookup
  have named : name = "toks" := List.mem_singleton.mp (bufferUses_sound frame_buffers member)
  subst name
  obtain ⟨committed,scratch,slots,index,depth,entry,tokens,rest⟩ := i.pre
  rw [tokens.2] at lookup
  cases lookup
  exact publicRegionFor_nonconstant interface (by intro impossible; cases impossible)

theorem frame_source : OrdinarySources q LaserFragment.fn_946 FramePre frameWrites [] := by
  intro i
  apply ordinarySource_of_bound_coverage frameWrites [] i frame_frozen
    (localPrefixBound_of_oldActivation _ _ i (frame_old i.entries.frozenReady))
  apply boundedOrdinarySource_of_syntax i frame_syntax frame_scope frame_return (frame_old i.entries.frozenReady)
  · intro name member b lookup
    have named : name = "toks" := List.mem_singleton.mp (bufferUses_sound frame_buffers member)
    subst name
    obtain ⟨committed,scratch,slots,index,depth,entry,tokens,rest⟩ := i.pre
    rw [tokens.2] at lookup
    cases lookup
    constructor <;> simp
  · obtain ⟨committed,scratch,slots,index,depth,entry,tokens,rest⟩ := i.pre
    exact usedAuthority_of_context tokens.1

theorem frame_traced (interface : SameInterface q) :
    TracedRefines q LaserFragment.fn_946 FramePre frameWrites [] := by
  apply traced_of_replay frameWrites [] frame_frozen (frame_body interface)
  · intro i
    exact internal_traces interface (frame_regions interface i) (frame_source i)
  · intro i budget c d final pair call positive path stopped
    exact False.elim (sync_no_call i pair.1 frame_syntax frame_scope frame_return
      (frame_old i.entries.frozenReady) (by decide +kernel) call)

theorem at_traced (interface : SameInterface q) (lookup : q.function "at" = .ok LaserFragment.fn_944) :
    TracedRefines q LaserFragment.fn_944 AtPre (fun _ _ _ => False) [] :=
  readonly_traced (Callee.at_refines interface lookup)

#print axioms frame_traced
#print axioms at_traced
end S4Shape.V2.ScanJoint.HelperTrace
