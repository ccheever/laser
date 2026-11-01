import Layout.Dscan.Slices
import Layout.Dscan.SliceM.Pools

/-! [observed] Slice M proves the frozen metadata proposition without any
additional hypotheses. Coverage remains derived by the checked assembly.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve artifact placement and the exact declared constant bytes.
-/
namespace Layout.Dscan.SliceM
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000

theorem bitmap (c : Candidate) (h : Facts c) (j : Nat) (bound : j < c.words.size) :
    c.artifact.codeBitmap[j]? = some (decide (j < c.map.newCodeWords)) := by
  change (List.replicate c.map.newCodeWords true ++
    List.replicate (c.words.size-c.map.newCodeWords) false)[j]? = _
  by_cases inside : j < c.map.newCodeWords
  · rw [List.getElem?_append_left (by simpa only [List.length_replicate] using inside)]
    simp [inside]
  · rw [List.getElem?_append_right (by simp only [List.length_replicate]; omega)]
    have tail : j-c.map.newCodeWords < c.words.size-c.map.newCodeWords := by
      have size := h.newBound
      omega
    simp [inside,tail]

theorem metadata : MetadataSlice := by
  intro c checked
  have h := facts c checked
  have entry := entry_bound h
  have newBound := h.newBound
  have newPositive := h.newPositive
  have pool := pool_placement h
  have oldCompatible : Compatible oldImage.toArtifact lexerS3 := by
    change Compatible (SDscan.imageAt 4).toArtifact lexerS3
    exact SDscan.compatible 4
  refine ⟨?_,?_,?_,?_,?_,?_,moved_pools h,c.map.newCodeWords,?_⟩
  · change 0 < c.words.toList.length
    simp only [Array.length_toList]
    omega
  · change 4*c.words.toList.length ≤ 2^32
    simp only [Array.length_toList]
    exact Nat.le_of_lt h.newExtent
  · change (List.replicate c.map.newCodeWords true ++
      List.replicate (c.words.size-c.map.newCodeWords) false).length = c.words.toList.length
    simp only [List.length_append,List.length_replicate,Array.length_toList]
    omega
  · change (4*c.map.newEntry)%4 = 0
    omega
  · change c.artifact.codeBitmap[(4*c.map.newEntry)/4]? = some true
    have bit := bitmap c h c.map.newEntry (by omega)
    have coordinate : (4*c.map.newEntry)/4 = c.map.newEntry := by omega
    simpa only [coordinate,decide_eq_true entry] using bit
  · rw [artifact_pools]
    simpa only [List.map_map,Function.comp_def,movePool] using oldCompatible.2.2.2.2.2.1
  · exact ⟨newPositive,by simpa only [Candidate.artifact,Layout.artifact,Array.length_toList]
        using newBound,
      fun j bound => bitmap c h j (by simpa only [Candidate.artifact,Layout.artifact,Array.length_toList] using bound),
      pool.1,pool.2⟩

theorem proof : MetadataSlice := metadata

#print axioms proof
end Layout.Dscan.SliceM
