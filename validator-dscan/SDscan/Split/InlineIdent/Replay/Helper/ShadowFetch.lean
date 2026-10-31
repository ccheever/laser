import SDscan.Split.InlineIdent.Replay.Helper.ShadowIncoming
import SDscan.Split.InlineIdent.Replay.ShadowFetch
import SDscan.Split.InlineIdent.Helper.Scan

/-! [inferred] The already-installed helper NEON scan is fetched in the source-image shadow.
-- @ref LLP 0002.003#34-producers — cut 1 changes only inline words; no helper word is assumed decoded by image placement.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem helper_shadow_decode (index : Nat) (lower : 1832 ≤ index) (upper : index < 1875) :
    Arm64.decode ((before 1).words[index]!) = some (Helper.atTarget index) := by
  have chunkBound : index/64 < 96 := by omega
  have offsetBound : index%64 < 64 := by omega
  have arithmetic : 64*(index/64)+index%64 = index := by omega
  have unchanged : changedAt 1 index = false := by
    change decide (index = 3361 ∨ (3363 ≤ index ∧ index < 3403)) = false
    rw [decide_eq_false_iff_not]
    omega
  have same := WordTransport.unchanged 1 ⟨index/64,chunkBound⟩ ⟨index%64,offsetBound⟩ (by simpa only [arithmetic] using unchanged)
  change WordTransport.wordAt 1 (64*(index/64)+index%64) = WordTransport.wordAt 2 (64*(index/64)+index%64) at same
  rw [arithmetic] at same
  have words : (before 1).words[index]! = (after 1).words[index]! :=
    (replay_image_word 1 index (by omega)).trans (same.trans (replay_image_word 2 index (by omega)).symm)
  rw [words]
  exact Helper.target_decode index lower upper

theorem helper_shadow_fetched (indices : List Nat) (s : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (before 1) s)
    (base : Addr) (entryBase : s.entry.input.imageBase = base)
    (bounds : ∀ index ∈ indices, 1832 ≤ index ∧ index < 1875)
    (follows : Follows Helper.atTarget base indices s.machine)
    (safe : Word.Safe (indices.map Helper.atTarget) s) :
    Word.Decodes (indices.map Helper.atTarget) s ∧ Word.InCode (before 1).toArtifact (indices.map Helper.atTarget) s := by
  induction indices generalizing s with
  | nil => exact ⟨trivial,trivial⟩
  | cons index rest ih =>
    have atIndex := bounds index (List.mem_cons_self ..)
    have wordBound : index < (before 1).words.length := by rw [show (before 1).words.length = 6105 from word_count 1]; omega
    have decoded : Arm64.decode (s.machine.mem.readLE s.machine.pc 4) = some (Helper.atTarget index) := by
      rw [follows.1,←entryBase,runtime.placed index wordBound,←getElem!_pos (before 1).words index wordBound]
      exact helper_shadow_decode index atIndex.1 atIndex.2
    have tail := ih (Word.exec (Helper.atTarget index) s) (runtime.after _ safe.1) entryBase
      (fun i member => bounds i (List.mem_cons_of_mem index member)) follows.2 safe.2
    refine ⟨⟨decoded,tail.1⟩,?_,tail.2⟩
    rw [follows.1,←entryBase]
    apply shadow_code_pc
    exact target_codePC s.entry.input.imageBase runtime.aligned (by
      have nowrap := runtime.nowrap
      rw [show (before 1).words.length = 6105 from word_count 1] at nowrap
      exact nowrap) index (by omega)

#print axioms helper_shadow_fetched
end SDscan.Split.InlineIdent
