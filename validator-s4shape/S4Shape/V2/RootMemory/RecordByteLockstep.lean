import S4Shape.V2.RootMemory.RecordMemoryLockstep

-- @ref LLP 0002.003#118-s4-the-route — public bytes determine saved/live record loads and their initialization checks at concrete copy indices.
namespace S4Shape.V2.RootMemory.RecordByteLockstep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit.Recovery
set_option maxRecDepth 32768
set_option maxHeartbeats 2000000

theorem area_public (buffers : RootBuffers a geometry) (area : Area) (i off j width : Nat)
    (index : i < (areaBuffer a area).length) (field : off+width ≤ (areaLayout area).stride) (inside : j < width) :
    Public a (address a area i off + BitVec.ofNat 64 j) := by
  have facts := area_facts buffers area
  refine ⟨areaRegion a area,area_member a area,?_,?_,?_⟩
  · cases area <;> simp [areaRegion]
  · cases area <;> simp [areaRegion]
  · have atOffset := region_offset_contains (areaRegion a area) facts.nowrap
      (i*(areaLayout area).stride+(off+j)) (by
        cases area <;> simp only [areaRegion,areaBuffer,areaLayout,RootSplit.Recovery.levelLayout,RootSplit.Recovery.refusalLayout] at * <;> omega)
    rw [address_eq]
    cases area <;>
      simpa only [areaRegion,areaBuffer,areaLayout,RootSplit.Recovery.levelLayout,RootSplit.Recovery.refusalLayout,BitVec.ofNat_add,BitVec.add_assoc,Nat.add_assoc] using atOffset

theorem fields (buffers : RootBuffers a geometry) (same : PublicEqual (Public a) c d)
    (area : Area) (i off width : Nat) (index : i < (areaBuffer a area).length)
    (field : off+width ≤ (areaLayout area).stride) :
    ∀ j, j < width →
      c.state.mem (address a area i off+BitVec.ofNat 64 j) = d.state.mem (address a area i off+BitVec.ofNat 64 j) ∧
      c.state.initialized (address a area i off+BitVec.ofNat 64 j) = d.state.initialized (address a area i off+BitVec.ofNat 64 j) :=
  fun j inside => same _ (area_public buffers area i off j width index field inside)

theorem indent (buffers : RootBuffers a geometry) (same : PublicEqual (Public a) c d)
    (area : Area) (i : Nat) (index : i < (areaBuffer a area).length) :
    indentField.ty.read c.state.mem (address a area i 0) = indentField.ty.read d.state.mem (address a area i 0) := by
  have bytes := fields buffers same area i 0 8 index (by cases area <;> decide +kernel)
  change Value.bits .w64 _ = Value.bits .w64 _
  congr 1
  exact Validator.Lower.readLE_congr _ _ _ _ (fun j inside => (bytes j inside).1)

theorem attributes (buffers : RootBuffers a geometry) (same : PublicEqual (Public a) c d)
    (area : Area) (i : Nat) (index : i < (areaBuffer a area).length) :
    attributeField.ty.read c.state.mem (address a area i 8) = attributeField.ty.read d.state.mem (address a area i 8) := by
  have byte := (fields buffers same area i 8 1 index (by cases area <;> decide +kernel) 0 (by omega)).1
  simpa only [attributeField,Ty.read,BitVec.add_zero] using congrArg (fun b => Value.bool (b != 0)) byte

theorem initialized (buffers : RootBuffers a geometry) (same : PublicEqual (Public a) c d)
    (area : Area) (i off width : Nat) (index : i < (areaBuffer a area).length)
    (field : off+width ≤ (areaLayout area).stride) :
    initializedRange c.state (address a area i off) width = initializedRange d.state (address a area i off) width := by
  have bytes := fields buffers same area i off width index field
  unfold initializedRange
  apply Bool.eq_iff_iff.mpr
  simp only [List.all_eq_true]
  constructor
  · intro held j member
    rw [←(bytes j (List.mem_range.mp member)).2]
    exact held j member
  · intro held j member
    rw [(bytes j (List.mem_range.mp member)).2]
    exact held j member

#print axioms fields
#print axioms initialized
end S4Shape.V2.RootMemory.RecordByteLockstep
