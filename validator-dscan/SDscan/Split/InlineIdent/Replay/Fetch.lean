import SDscan.Split.InlineIdent.Replay.WordLookup
import SDscan.Split.InlineIdent.LocalPath

/-! [inferred] Actual placed fetches of unchanged words retain the original scalar instruction.
-- @ref LLP 0002.003#34-producers — use the frozen changed ranges and chunk checks at physical PCs.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_unchanged_words (index : Nat) (bound : index < 4359)
    (first : changedAt 0 index = false) (second : changedAt 1 index = false) :
    (before 1).words[index]! = (imageAt 0).words[index]! ∧ (after 1).words[index]! = (imageAt 0).words[index]! := by
  have chunkBound : index/64 < 96 := by omega
  have offsetBound : index%64 < 64 := by omega
  have arithmetic : 64*(index/64)+index%64 = index := by omega
  have one := WordTransport.unchanged 0 ⟨index/64,chunkBound⟩ ⟨index%64,offsetBound⟩ (by simpa only [arithmetic] using first)
  have two := WordTransport.unchanged 1 ⟨index/64,chunkBound⟩ ⟨index%64,offsetBound⟩ (by simpa only [arithmetic] using second)
  change WordTransport.wordAt 0 (64*(index/64)+index%64) = WordTransport.wordAt 1 (64*(index/64)+index%64) at one
  change WordTransport.wordAt 1 (64*(index/64)+index%64) = WordTransport.wordAt 2 (64*(index/64)+index%64) at two
  rw [arithmetic] at one two
  have zero := replay_image_word 0 index (by omega)
  have beforeWord := replay_image_word 1 index (by omega)
  have afterWord := replay_image_word 2 index (by omega)
  exact ⟨beforeWord.trans (one.symm.trans zero.symm),afterWord.trans ((one.trans two).symm.trans zero.symm)⟩

theorem replay_original_decode (index : Nat) (bound : index < 4359) :
    Arm64.decode ((imageAt 0).words[index]!) = some (sourceInstruction index) := by
  have inside : index < SShape.shapedImage.intentions.length := by rw [SShape.DecodeFacts.instruction_count]; exact bound
  have words : index < SShape.shapedImage.words.length := by rw [SShape.DecodeFacts.word_count]; omega
  have decoded := SShape.shaped_placement.2.2.2.2.2.2.1 index inside
  have actual := SShape.Lookup.target index bound
  rw [List.getElem?_eq_getElem inside,Option.some.injEq] at actual
  change Arm64.decode (SShape.shapedImage.words[index]!) = some (sourceInstruction index)
  rw [decoded,actual]
  rfl

theorem replay_regular_changed (index : Nat) (helper : ¬(1832 ≤ index ∧ index < 1889))
    (inlineSite : ¬(3360 ≤ index ∧ index < 3446)) : changedAt 0 index = false ∧ changedAt 1 index = false := by
  constructor
  · change decide (1832 ≤ index ∧ index < 1875) = false
    rw [decide_eq_false_iff_not]
    omega
  · change decide (index = 3361 ∨ (3363 ≤ index ∧ index < 3403)) = false
    rw [decide_eq_false_iff_not]
    omega

theorem replay_regular_fetch (index : Nat) (bound : index < 4359)
    (helper : ¬(1832 ≤ index ∧ index < 1889)) (inlineSite : ¬(3360 ≤ index ∧ index < 3446))
    (s : FragmentV1Machine.State) (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 1) s)
    (pc : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*index)) :
    Arm64.decode (s.machine.mem.readLE s.machine.pc 4) = some (sourceInstruction index) ∧
      CodePC (after 1).words (after 1).codeBitmap s.entry.input.imageBase s.machine.pc := by
  have changed := replay_regular_changed index helper inlineSite
  have words := (replay_unchanged_words index bound changed.1 changed.2).2
  constructor
  · rw [pc,runtime.placed index (by rw [inline_word_count]; omega),←getElem!_pos (after 1).words index (by rw [inline_word_count]; omega),words]
    exact replay_original_decode index bound
  · rw [pc]
    exact target_codePC s.entry.input.imageBase runtime.aligned (by
      have nowrap := runtime.nowrap
      rw [inline_word_count] at nowrap
      exact nowrap) index bound

#print axioms replay_regular_fetch
end SDscan.Split.InlineIdent
