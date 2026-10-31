import SDscan.Split.Quote.FrameStores

/-! [inferred] Remove all statically checked direct frame stores from the
remaining saved-link protection obligation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — expose only actual indirect store provenance.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def IndirectStoreInvariant (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
  frameStore (Dead.code i) = false →
  ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
    SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes

theorem link_stores_of_indirect (run : Run 2) (indirect : IndirectStoreInvariant run) : LinkStoreInvariant run := by
  intro state i reached bound pc notLink
  by_cases direct : frameStore (Dead.code i) = true
  · exact frame_store_outside run state (Dead.code i) (reached.frame run state) direct (frame_store_point i bound) notLink
  · exact indirect state i reached bound pc (Bool.eq_false_of_ne_true direct)

theorem returns_of_indirect_stores (run : Run 2) (indirect : IndirectStoreInvariant run) : ReturnOriginInvariant run :=
  source_returns_of_stores run (link_stores_of_indirect run indirect)

#print axioms returns_of_indirect_stores
end SDscan.Split.Quote
