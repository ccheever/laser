import Validator.Showcase.FragmentV1Rules.Paths

/-!
[inferred] Entry contracts depend only on source and immutable pool bytes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — forward source facts across scratch writes.
-/
namespace Validator.Showcase.FragmentV1.Hoare

 theorem immutable_region_byte (immutable : ImmutablePreserved p a m m')
    (member : r ∈ entryRegions p a) (readonly : r.writable = false) (nowrap : r.NoWrap)
    (hi : i < r.bytes) : m' (r.base+BitVec.ofNat 64 i) = m (r.base+BitVec.ofNat 64 i) := by
  apply immutable r member readonly
  have hn : r.base.toNat+i < 2^64 := by unfold Region.NoWrap at nowrap; omega
  have hib : i < 2^64 := by omega
  have ha : (r.base+BitVec.ofNat 64 i).toNat = r.base.toNat+i := by
    simp only [BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hib,Nat.mod_eq_of_lt hn]
  simp only [Region.Contains,ha]
  constructor <;> omega

 theorem inputContract_of_immutable (padding : 64 ≤ p.entry.paddingBytes) (input : InputContract p a m)
    (immutable : ImmutablePreserved p a m m') : InputContract p a m' := by
  rcases input with ⟨hn,hcap,hcb,hscratch,hutf8,hpad,hregions,hcompat,hnames,hpools⟩
  let source : Region := ⟨p.entry.source,.source,a.source,a.n+p.entry.paddingBytes,1,false⟩
  have hs : source ∈ entryRegions p a := List.mem_cons_self
  have sourceBytes : ∀ i, i < a.n+p.entry.paddingBytes →
      m' (a.source+BitVec.ofNat 64 i) = m (a.source+BitVec.ofNat 64 i) := by
    intro i hi
    exact immutable_region_byte immutable hs rfl (hregions source hs).1 hi
  refine ⟨hn,hcap,hcb,hscratch,?_,?_,hregions,hcompat,hnames,?_⟩
  · have he : (List.range a.n).map (fun i => m' (a.source+BitVec.ofNat 64 i)) =
        (List.range a.n).map (fun i => m (a.source+BitVec.ofNat 64 i)) := by
      apply List.map_congr_left
      intro i hi
      exact sourceBytes i (by have := List.mem_range.mp hi; omega)
    rw [he]
    exact hutf8
  · intro i hi
    rw [sourceBytes _ (by omega)]
    exact hpad i hi
  · simp only [poolsMatch,Bool.and_eq_true] at hpools ⊢
    refine ⟨hpools.1,List.all_eq_true.mpr ?_⟩
    intro pool hpool
    have old := List.all_eq_true.mp hpools.2 pool hpool
    cases selected : a.pools.find? (·.name == pool.name) with
    | none => simp [selected] at old
    | some placement =>
      simp only [selected] at old ⊢
      let region : Region := ⟨pool.name,.constant,placement.base,pool.bytes.length,pool.alignment,false⟩
      have member : region ∈ entryRegions p a := by
        apply List.mem_append_right
        apply List.mem_filterMap.mpr
        exact ⟨pool,hpool,by simp [selected,region]⟩
      apply List.all_eq_true.mpr
      intro pair hp
      have hi : pair.2 < pool.bytes.length := by
        have := List.snd_lt_of_mem_zipIdx hp
        omega
      have eq := immutable_region_byte immutable member rfl (hregions region member).1 hi
      change m' (placement.base+BitVec.ofNat 64 pair.2) = m (placement.base+BitVec.ofNat 64 pair.2) at eq
      rw [eq]
      exact List.all_eq_true.mp old pair hp

#print axioms inputContract_of_immutable
end Validator.Showcase.FragmentV1.Hoare
