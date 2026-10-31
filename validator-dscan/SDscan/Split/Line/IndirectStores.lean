import SDscan.Split.Line.FrameProvenance

/-! [inferred] Recover the root/return monitor from indirect stores without
introducing a read-domain premise.
-- @ref LLP 0002.003#34-producers — separate store provenance from the already checked direct-frame accesses.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def IndirectStores (run : Run 3) (trace : SourceTrace run) : Prop :=
  ∀ size rt rn mode rest source,
    History run trace (.memory false size rt rn mode::rest) source → rn ≠ 6 →
      SPromote.Scope.Outside run.a.frames protectedSlots (Arm64.address source.machine rn mode).1 size.bytes

theorem indirect_stores_source (run : Run 3) (trace : SourceTrace run)
    (stores : IndirectStores run trace) : SourceStoreScope run trace := by
  intro instruction rest source history linkFalse rootFalse address bytes stored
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
      · have outside := stores size rt rn mode rest source history frame
        change (address,bytes) ∈ [((Arm64.address source.machine rn mode).1,size.bytes)] at stored
        have same := List.mem_singleton.mp stored
        have addressEq : address = (Arm64.address source.machine rn mode).1 := congrArg Prod.fst same
        have bytesEq : bytes = size.bytes := congrArg Prod.snd same
        rw [addressEq,bytesEq]
        exact outside

#print axioms indirect_stores_source
end SDscan.Split.Line
