import SDscan.Split.Line.BaselineBridge
import SDscan.Split.Line.IndirectStores
import SDscan.Split.Line.LineRead

/-! [inferred] The root LF byte-read origin is derived from store matching;
it is absent from this remaining bridge premise.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge the line-specific source read from the actual root monitor.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

structure ReducedBaselineBridge (run : Run 3) (trace : SourceTrace run) (old : SShape.Run) : Prop where
  stores : ∀ size rt rn mode rest source,
    History run trace (.memory false size rt rn mode::rest) source → rn ≠ 6 →
      BaselineStoreOrigin old size.bytes (Arm64.address source.machine rn mode).1
  reads : ∀ size rt rn mode rest source,
    History run trace (.memory true size rt rn mode::rest) source → rn ≠ 6 → sourceIndex run source ≠ 79 →
      BaselineReadOrigin old size.bytes (Arm64.address source.machine rn mode).1 ∨
        SourceReadOrigin run size.bytes (Arm64.address source.machine rn mode).1

theorem reduced_store_scope (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (bridge : ReducedBaselineBridge run trace old) : SourceStoreScope run trace := by
  apply indirect_stores_source run trace
  intro size rt rn mode rest source history nonframe
  exact baseline_store_outside run old input _ _ (bridge.stores size rt rn mode rest source history nonframe)

theorem reduced_indirect_provenance (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (bridge : ReducedBaselineBridge run trace old) : IndirectProvenance run trace := by
  have scope := reduced_store_scope run trace old input bridge
  constructor
  · intro size rt rn mode rest source history nonframe
    by_cases root : sourceIndex run source = 79
    · exact root_byte_domain run trace scope _ rest source history root size rt rn mode rfl
    · rcases bridge.reads size rt rn mode rest source history nonframe root with scalar | source
      · exact baseline_read_shared run old input _ _ scalar
      · exact source_read_shared run _ _ source
  · intro size rt rn mode rest source history nonframe
    exact baseline_store_outside run old input _ _ (bridge.stores size rt rn mode rest source history nonframe)

theorem proof_of_reduced_baseline_bridge
    (bridge : ∀ (run : Run 3) (trace : SourceTrace run), ∃ old : SShape.Run,
      old.a = run.a ∧ old.target = Baseline.scalar run ∧ ReducedBaselineBridge run trace old) : LineRow := by
  apply proof_of_indirect_provenance
  intro run trace
  obtain ⟨old,input,_target,matched⟩ := bridge run trace
  exact reduced_indirect_provenance run trace old input matched

#print axioms reduced_indirect_provenance
#print axioms proof_of_reduced_baseline_bridge
end SDscan.Split.Line
