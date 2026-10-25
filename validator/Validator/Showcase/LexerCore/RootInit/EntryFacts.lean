import Validator.Showcase.LexerCore.RootInit.Entry
import Validator.Showcase.FragmentV1Rules.Distinct
import Validator.Showcase.LexerLeaf.Simple.ThresholdPool

/-!
[inferred] Raw entry supplies only immutable initialized bytes and the caller's descriptors.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — no initial output or scratch contents.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

 theorem live (a : EntryInput) (m : Mem) : LiveFrame fn (config a m) := by
  refine ⟨rfl,rfl,indexed_declarations _,?_,?_,?_,?_,by simp [config]⟩
  · change ((indexedBindings fn.locals).map (·.cell)).Pairwise (· ≠ ·)
    rw [indexed_cells]
    exact List.nodup_range
  · intro b hb
    exact indexed_bounds _ b hb
  · intro b hb d hd
    exact indexed_roots _ b d hb hd
  · intro cell hc
    change (if cell = 1 then some (u64 a.tokenCapacity) else if cell = 0 then some (u64 a.n) else none) = none
    have lower : 375 ≤ cell := hc
    simp [show cell ≠ 1 by omega,show cell ≠ 0 by omega]

 theorem inputs (a : EntryInput) (m : Mem) :
    Inputs (config a m) [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)] := by
  intro nv hn
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at hn
  rcases hn with rfl | rfl <;> rfl

 theorem buffer_names (a : EntryInput) :
    ((entryBuffers lexerS3 a).map (·.name)).Sublist ((entryRegions lexerS3 a).map (·.name)) := by
  simp only [entryBuffers,entryRegions,List.map_append,List.map_cons,List.map_nil,List.map_map,Function.comp_def]
  change (["b","toks","refs","levels","saved","$frames"] ++ (poolRegions lexerS3 a).map (·.name)).Sublist
    (["b","toks","refs","levels","saved","$frames","$image"] ++ (poolRegions lexerS3 a).map (·.name))
  exact List.Sublist.append (by decide) (.refl _)

 theorem context (h : InputContract lexerS3 a m) : Context a (config a m) := by
  refine ⟨h,?_,?_,fun _ h => h⟩
  · exact Hoare.nodup_distinct ((Hoare.distinct_nodup h.2.2.2.2.2.2.2.2.1).sublist (buffer_names a))
  · intro b hb
    change b ∈ entryBuffers lexerS3 a at hb
    refine ⟨?_,b,hb,?_,fun h => h⟩
    · have hn : a.n ≤ 16777214 := h.1
      have hc := h.2.2.1
      have poolShape : poolRegions lexerS3 a =
          match a.pools.find? (·.name == "$threshold") with
          | none => []
          | some pool => [⟨"$threshold",.constant,pool.base,309,1,false⟩] := by
        simp only [poolRegions,Simple.threshold_constants,List.filterMap_cons,List.filterMap_nil,
          Simple.threshold_name,Simple.threshold_length,Simple.threshold_alignment]
        cases a.pools.find? (·.name == "$threshold") <;> rfl
      unfold entryBuffers at hb
      rw [poolShape] at hb
      cases hp : a.pools.find? (·.name == "$threshold") <;>
        simp only [hp,List.map_nil,List.map_cons,List.mem_append,List.mem_cons,List.mem_nil_iff,
          or_false,or_assoc] at hb
      · rcases hb with rfl | rfl | rfl | rfl | rfl | rfl
        all_goals dsimp only [lexerS3,withFrameBytes,LaserFragment.program]
        all_goals omega
      · rcases hb with rfl | rfl | rfl | rfl | rfl | rfl | rfl
        all_goals dsimp only [lexerS3,withFrameBytes,LaserFragment.program]
        all_goals omega
    · cases b; rfl

 theorem buffers (h : InputContract lexerS3 a m) : RootBuffers a (config a m) :=
  ⟨context h,rfl⟩

#print axioms live
#print axioms context
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
