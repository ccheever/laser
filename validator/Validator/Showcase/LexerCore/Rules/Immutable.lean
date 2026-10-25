import Validator.Showcase.FragmentV1Hoare

/-!
[inferred] Preserve the raw entry contract through actual immutable-region
preservation. Mutable output bytes may change arbitrarily.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve source, padding and literal pools across writes.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules

 theorem region_offset_contains (r : Region) (nowrap : r.NoWrap) (i : Nat) (inside : i < r.bytes) :
    r.Contains (r.base+BitVec.ofNat 64 i) := by
  have base : r.base.toNat+r.bytes ≤ 2^64 := nowrap
  have index : i < 2^64 := by omega
  have address : r.base.toNat+i < 2^64 := by omega
  have value : (r.base+BitVec.ofNat 64 i).toNat = r.base.toNat+i := by
    simp only [BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt index,Nat.mod_eq_of_lt address]
  change r.base.toNat ≤ _ ∧ _ < r.base.toNat+r.bytes
  rw [value]
  omega

 theorem immutable_offset (immutable : ImmutablePreserved p a before after)
    (member : r ∈ entryRegions p a) (readonly : r.writable = false)
    (nowrap : r.NoWrap) (inside : i < r.bytes) :
    after (r.base+BitVec.ofNat 64 i) = before (r.base+BitVec.ofNat 64 i) :=
  immutable r member readonly _ (region_offset_contains r nowrap i inside)

 theorem pools_preserved (contract : InputContract p a before)
    (immutable : ImmutablePreserved p a before after) : poolsMatch p a after = true := by
  rcases contract with ⟨max,cap,capMax,scratch,utf8,padding,regions,compatible,names,pools⟩
  unfold poolsMatch at pools ⊢
  simp only [Bool.and_eq_true] at pools
  obtain ⟨unique,oldPools⟩ := pools
  simp only [Bool.and_eq_true]
  refine ⟨unique,List.all_eq_true.mpr ?_⟩
  intro pool member
  have old := List.all_eq_true.mp oldPools pool member
  cases lookup : a.pools.find? (·.name == pool.name) with
  | none => simp only [lookup,Bool.false_eq_true] at old
  | some placement =>
    simp only [lookup] at old ⊢
    let region : Region := ⟨pool.name,.constant,placement.base,pool.bytes.length,pool.alignment,false⟩
    have poolMember : region ∈ poolRegions p a := by
      unfold poolRegions
      exact List.mem_filterMap.mpr ⟨pool,member,by simp only [lookup,Option.map_some]; rfl⟩
    have regionMember : region ∈ entryRegions p a := List.mem_append_right _ poolMember
    have nowrap := (regions region regionMember).1
    apply List.all_eq_true.mpr
    intro pair pairMember
    have bound : pair.2 < pool.bytes.length := by
      simpa only [Nat.add_zero] using List.snd_lt_of_mem_zipIdx pairMember
    have byte := immutable_offset immutable regionMember rfl nowrap bound
    have checked := List.all_eq_true.mp old pair pairMember
    simpa only [region,byte] using checked

 theorem input_contract_preserved (contract : InputContract p a before)
    (paddingSize : 64 ≤ p.entry.paddingBytes)
    (immutable : ImmutablePreserved p a before after) : InputContract p a after := by
  have pools := pools_preserved contract immutable
  rcases contract with ⟨max,cap,capMax,scratch,utf8,padding,regions,compatible,names,oldPools⟩
  let source : Region := ⟨p.entry.source,.source,a.source,a.n+p.entry.paddingBytes,1,false⟩
  have member : source ∈ entryRegions p a := List.mem_cons_self
  have nowrap := (regions source member).1
  have bytes : ∀ i, i < a.n+p.entry.paddingBytes →
      after (a.source+BitVec.ofNat 64 i) = before (a.source+BitVec.ofNat 64 i) := by
    intro i bound
    exact immutable_offset immutable member rfl nowrap bound
  refine ⟨max,cap,capMax,scratch,?_,?_,regions,compatible,names,pools⟩
  · have same : (List.range a.n).map (fun i => after (a.source+BitVec.ofNat 64 i)) =
        (List.range a.n).map (fun i => before (a.source+BitVec.ofNat 64 i)) := by
      apply List.map_congr_left
      intro i hi
      exact bytes i (by have := List.mem_range.mp hi; omega)
    rw [same]
    exact utf8
  · intro i bound
    rw [bytes (a.n+i) (by omega)]
    exact padding i bound

#print axioms pools_preserved
#print axioms input_contract_preserved
end Validator.Showcase.FragmentV1.Hoare.CoreRules
