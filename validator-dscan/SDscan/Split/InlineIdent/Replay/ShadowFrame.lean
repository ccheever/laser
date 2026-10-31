import SDscan.Split.InlineIdent.Replay.ShadowTotal
import SDscan.Split.InlineIdent.Replay.MacroMemory

/-! [inferred] The scalar shadow preserves the same inline continuation demands.
-- @ref LLP 0002.003#34-producers — dead result homes may differ, while the common cursor is observed.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_shadow_live (base : Addr) (source target : FragmentV1Machine.State) (remaining : List Instr)
    (pair : ScalarShadowPair base source target remaining)
    (incoming : ReplayLive (replayRow 1988).live source.machine target.machine) :
    ReplayLive (replayRow 1989).live (Word.execute (pair.sourcePath.indices.map scalarGet) source).machine
      (Word.execute (pair.targetPath.indices.map scalarGet) target).machine := by
  intro key needed
  have allowed := replay_inline_join 1988 1989 (by decide) (by decide +kernel) (by decide +kernel) key needed
  simp only [List.mem_cons,List.not_mem_nil,or_false] at allowed
  by_cases physical : key < 31
  · let r : Fin 31 := ⟨key,physical⟩
    simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,↓reduceDIte]
    change (Word.execute (pair.sourcePath.indices.map scalarGet) source).machine.x r =
      (Word.execute (pair.targetPath.indices.map scalarGet) target).machine.x r
    by_cases cursor : key = 5
    · have equal : r = 5 := Fin.ext cursor
      rw [equal,pair.sourcePath.cursor,pair.targetPath.cursor,pair.same]
    · have absent : r.val ∉ scalarClobbers := by
        simp only [scalarClobbers,List.mem_cons,List.not_mem_nil,or_false]
        dsimp [r]
        omega
      rw [pair.sourcePath.gp r absent,pair.targetPath.gp r absent]
      exact replay_live_register _ source.machine target.machine incoming r
        (replay_inline_carry 1988 1989 (by decide) (by decide +kernel) (by decide +kernel) key physical needed cursor)
  · have flags : key ≠ 32 := by omega
    simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,flags,↓reduceDIte,Nat.not_lt_zero,and_false,ite_false]

theorem scalar_shadow_memory (old : SShape.Run) (base : Addr) (source target : FragmentV1Machine.State)
    (remaining : List Instr) (pair : ScalarShadowPair base source target remaining)
    (sourceBase : source.machine.x 6 = old.a.frames) (targetBase : target.machine.x 6 = old.a.frames)
    (incoming : ReplayMemory old.a (replayRow 1988).live source target) :
    ReplayMemory old.a (replayRow 1989).live (Word.execute (pair.sourcePath.indices.map scalarGet) source)
      (Word.execute (pair.targetPath.indices.map scalarGet) target) := by
  have leftChecks := pair.sourcePath.checked
  have rightChecks := pair.targetPath.checked
  simp only [scalarScanPathCheck,Bool.and_eq_true] at leftChecks rightChecks
  have leftFrame := replay_private_path_frame replayData.inlineHomes _ source old.a.frames sourceBase
    (replay_inline_scalar_stores _ pair.sourcePath.checked) (List.all_eq_true.mp leftChecks.1.1.2)
  have rightFrame := replay_private_path_frame replayData.inlineHomes _ target old.a.frames targetBase
    (replay_inline_scalar_stores _ pair.targetPath.checked) (List.all_eq_true.mp rightChecks.1.1.2)
  apply replay_memory_framed old.a (replayRow 1988).live (replayRow 1989).live source target _ _ incoming
  · intro address retained
    apply leftFrame address
    intro offset member byte bound
    exact retained.2 offset (replay_inline_homes_subset offset member) byte bound
  · intro address retained
    apply rightFrame address
    intro offset member byte bound
    exact retained.2 offset (replay_inline_homes_subset offset member) byte bound
  · intro offset _ needed
    exact replay_inline_home_carry 1988 1989 (by decide) (by decide +kernel) (by decide +kernel) offset needed
  · intro offset member needed byte bound
    exact leftFrame _ (replay_home_outside_dirty old.a.frames old.entry.frameNoWrap offset member
      (replay_inline_home_dead 1988 1989 (by decide) (by decide +kernel) (by decide +kernel) offset needed) byte bound)
  · intro offset member needed byte bound
    exact rightFrame _ (replay_home_outside_dirty old.a.frames old.entry.frameNoWrap offset member
      (replay_inline_home_dead 1988 1989 (by decide) (by decide +kernel) (by decide +kernel) offset needed) byte bound)

#print axioms scalar_shadow_live
#print axioms scalar_shadow_memory
end SDscan.Split.InlineIdent
