import S4Shape.V2.RootJoint.BlankCode

-- @ref LLP 0002.003#118-s4-the-route — the existing public-byte relation transports the source contract required by direct lookahead.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem contract_of_public (source : Source a c) (equal : PublicEqual (Public a) c d) :
    InputContract lexerS3 a d.state.mem := by
  have old := source.1.1
  rcases old with ⟨maximum,capacity,capBound,scratch,utf8,padding,regions,compatible,names,pools⟩
  have bytes : ∀ i, i < a.n+64 → d.state.mem (a.source+BitVec.ofNat 64 i) =
      c.state.mem (a.source+BitVec.ofNat 64 i) := fun i bound => (equal _ (source_public source i bound)).1.symm
  refine ⟨maximum,capacity,capBound,scratch,?_,?_,regions,compatible,names,?_⟩
  · have same : (List.range a.n).map (fun i => d.state.mem (a.source+BitVec.ofNat 64 i)) =
        (List.range a.n).map (fun i => c.state.mem (a.source+BitVec.ofNat 64 i)) := by
      apply List.map_congr_left
      intro i member
      exact bytes i (by have := List.mem_range.mp member; omega)
    rw [same]
    exact utf8
  · intro i bound
    rw [bytes (a.n+i) (by omega)]
    exact padding i bound
  · unfold poolsMatch at pools ⊢
    simp only [Bool.and_eq_true] at pools ⊢
    refine ⟨pools.1,List.all_eq_true.mpr ?_⟩
    intro pool member
    have old := List.all_eq_true.mp pools.2 pool member
    cases found : a.pools.find? (·.name == pool.name) with
    | none => simp only [found,Bool.false_eq_true] at old
    | some placement =>
      simp only [found] at old ⊢
      let r : Region := ⟨pool.name,.constant,placement.base,pool.bytes.length,pool.alignment,false⟩
      have region : r ∈ entryRegions lexerS3 a := List.mem_append_right _
        (List.mem_filterMap.mpr ⟨pool,member,by simp only [found,Option.map_some]; rfl⟩)
      have poolName : pool.name = "$threshold" := by
        have namesEq : lexerS3.constants.map (·.name) = ["$threshold"] := rfl
        have named : pool.name ∈ lexerS3.constants.map (·.name) := List.mem_map.mpr ⟨pool,member,rfl⟩
        rw [namesEq] at named
        exact List.mem_singleton.mp named
      apply List.all_eq_true.mpr
      intro pair inPairs
      have bound : pair.2 < pool.bytes.length := by
        simpa only [Nat.add_zero] using List.snd_lt_of_mem_zipIdx inPairs
      have visible : Public a (placement.base+BitVec.ofNat 64 pair.2) :=
        ⟨r,region,(by change BufferRole.constant ≠ .frames; decide),(by change pool.name ≠ "$image"; rw [poolName]; decide),
          region_offset_contains r (regions r region).1 pair.2 bound⟩
      have byte := (equal _ visible).1
      have checked := List.all_eq_true.mp old pair inPairs
      simpa only [r,← byte] using checked

theorem variant_source (source : Source a c) (pair : Stages.StatePair a stage c d) :
    IdentProof.VSource a d := by
  refine ⟨?_,(pair.buffers "b" (by simp)).symm.trans source.2,?_⟩
  · rw [input_contract_eq]
    exact contract_of_public source pair.memory
  · intro i bound
    rw [← (pair.memory _ (source_public source i bound)).2]
    exact Scan.source_initialized source i bound

#print axioms variant_source
end S4Shape.V2.RootJoint
