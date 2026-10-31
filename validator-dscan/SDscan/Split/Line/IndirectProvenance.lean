import SDscan.Split.Line.FrameProvenance
import SDscan.Split.Line.ConditionalMemory

/-! [inferred] Direct frame footprints are checked. The remaining source
obligations concern only accesses through other base registers.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — expose the precise unproved source indirect-memory obligations.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

structure IndirectProvenance (run : Run 3) (trace : SourceTrace run) : Prop where
  reads : ∀ size rt rn mode rest source,
    History run trace (.memory true size rt rn mode::rest) source → rn ≠ 6 →
      ∀ byte, byte < size.bytes → SharedByte run ((Arm64.address source.machine rn mode).1+BitVec.ofNat 64 byte)
  stores : ∀ size rt rn mode rest source,
    History run trace (.memory false size rt rn mode::rest) source → rn ≠ 6 →
      SPromote.Scope.Outside run.a.frames protectedSlots (Arm64.address source.machine rn mode).1 size.bytes

theorem indirect_memory_provenance (run : Run 3) (trace : SourceTrace run)
    (provenance : IndirectProvenance run trace) : MemoryProvenance run trace := by
  constructor
  · intro instruction rest source history size rt rn mode actual
    subst instruction
    by_cases frame : rn = 6
    · subst rn
      have current := history.position
      exact frame_read_domain run source history.facts.base size rt mode
        (source_frame_class _ current.1 _ current.2.1)
    · exact provenance.reads size rt rn mode rest source history frame
  · intro instruction rest source history linkFalse rootFalse address bytes stored
    have current := history.position
    have form := context_form instruction (source_context _ current.1 instruction current.2.1).2
    have shape := context_data_shape instruction form
    cases shape with
    | free _ checked =>
      rw [(data_free_effects instruction checked source.machine).2] at stored
      contradiction
    | memory load size rt rn mode plain =>
      cases load with
      | true => contradiction
      | false =>
        by_cases frame : rn = 6
        · subst rn
          exact frame_store_scope run source history.facts.base size rt mode
            (source_frame_class _ current.1 _ current.2.1) linkFalse rootFalse address bytes stored
        · have outside := provenance.stores size rt rn mode rest source history frame
          change (address,bytes) ∈ [((Arm64.address source.machine rn mode).1,size.bytes)] at stored
          have same := List.mem_singleton.mp stored
          have addressEq : address = (Arm64.address source.machine rn mode).1 := congrArg Prod.fst same
          have bytesEq : bytes = size.bytes := congrArg Prod.snd same
          rw [addressEq,bytesEq]
          exact outside

theorem proof_of_indirect_provenance
    (provenance : ∀ (run : Run 3) (trace : SourceTrace run), IndirectProvenance run trace) : LineRow :=
  proof_of_memory_provenance (fun run trace => indirect_memory_provenance run trace (provenance run trace))

#print axioms indirect_memory_provenance
#print axioms proof_of_indirect_provenance
end SDscan.Split.Line
