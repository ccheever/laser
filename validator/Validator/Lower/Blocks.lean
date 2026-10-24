import Validator.Lower.Refinement
import Validator.Lower.Contract

/-!
[inferred] This step's obligations: each static image slice is exactly its
construct-by-construct lowering, and the generic simulation instantiates at its
entry/exit program points. `Fetches` is an explicit local premise: whole-image
placement preservation, loops and the universal entry-to-return theorem are phase 2.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — S1 block-level word refinement.
-/
namespace Validator.Lower
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

theorem slice_decodes (start count : Nat) :
    ((IdentImage.words.drop start).take count).map Arm64.decode =
      ((IdentImage.intended.drop start).take count).map some := by
  simp only [List.map_take, List.map_drop, IdentImage.decodes]

namespace IdentBlocks
open Showcase.IdentStep

theorem constants_image : IdentImage.intended.take 8 = code constants := by decide
theorem spaceBody_image : (IdentImage.intended.drop 11).take 12 = code spaceBody := by decide
theorem starts_image : (IdentImage.intended.drop 24).take 13 = code starts := by decide
theorem identBody_image : (IdentImage.intended.drop 43).take 28 = code identBody := by decide
theorem emit_image : (IdentImage.intended.drop 72).take 11 = code emit := by decide

theorem constants_words : (IdentImage.words.take 8).map Arm64.decode = (code constants).map some := by
  simpa [constants_image] using slice_decodes 0 8

theorem spaceBody_words : ((IdentImage.words.drop 11).take 12).map Arm64.decode = (code spaceBody).map some := by
  rw [slice_decodes, spaceBody_image]

theorem starts_words : ((IdentImage.words.drop 24).take 13).map Arm64.decode = (code starts).map some := by
  rw [slice_decodes, starts_image]

theorem identBody_words : ((IdentImage.words.drop 43).take 28).map Arm64.decode = (code identBody).map some := by
  rw [slice_decodes, identBody_image]

theorem emit_words : ((IdentImage.words.drop 72).take 11).map Arm64.decode = (code emit).map some := by
  rw [slice_decodes, emit_image]

theorem constants_simulates (base : Addr) (f : Showcase.State) (s : Arm64.State)
    (hr : Related base 0 f s) (hf : Fetches (trace constants s) s) (fuel : Nat) :
    ∃ t u, Showcase.exec fuel constants f = some t ∧
      Arm64.run (trace constants s).length s = some u ∧ Related base 32 t u := by
  simpa only [show (code constants).length = 8 by decide] using
    block_refinement constants (by decide) base 0 f s hr hf fuel

theorem spaceBody_simulates (base : Addr) (f : Showcase.State) (s : Arm64.State)
    (hr : Related base 44 f s) (hf : Fetches (trace spaceBody s) s) (fuel : Nat) :
    ∃ t u, Showcase.exec fuel spaceBody f = some t ∧
      Arm64.run (trace spaceBody s).length s = some u ∧ Related base 92 t u := by
  simpa only [show (code spaceBody).length = 12 by decide] using
    block_refinement spaceBody (by decide) base 44 f s hr hf fuel

theorem starts_simulates (base : Addr) (f : Showcase.State) (s : Arm64.State)
    (hr : Related base 96 f s) (hf : Fetches (trace starts s) s) (fuel : Nat) :
    ∃ t u, Showcase.exec fuel starts f = some t ∧
      Arm64.run (trace starts s).length s = some u ∧ Related base 148 t u := by
  simpa only [show (code starts).length = 13 by decide] using
    block_refinement starts (by decide) base 96 f s hr hf fuel

theorem identBody_simulates (base : Addr) (f : Showcase.State) (s : Arm64.State)
    (hr : Related base 172 f s) (hf : Fetches (trace identBody s) s) (fuel : Nat) :
    ∃ t u, Showcase.exec fuel identBody f = some t ∧
      Arm64.run (trace identBody s).length s = some u ∧ Related base 284 t u := by
  simpa only [show (code identBody).length = 28 by decide] using
    block_refinement identBody (by decide) base 172 f s hr hf fuel

theorem emit_simulates (base : Addr) (f : Showcase.State) (s : Arm64.State)
    (hr : Related base 288 f s) (hf : Fetches (trace emit s) s) (fuel : Nat) :
    ∃ t u, Showcase.exec fuel emit f = some t ∧
      Arm64.run (trace emit s).length s = some u ∧ Related base 332 t u := by
  simpa only [show (code emit).length = 11 by decide] using
    block_refinement emit (by decide) base 288 f s hr hf fuel

#print axioms constants_words
#print axioms spaceBody_words
#print axioms starts_words
#print axioms identBody_words
#print axioms emit_words
#print axioms constants_image
#print axioms spaceBody_image
#print axioms starts_image
#print axioms identBody_image
#print axioms emit_image
#print axioms constants_simulates
#print axioms spaceBody_simulates
#print axioms starts_simulates
#print axioms identBody_simulates
#print axioms emit_simulates
end IdentBlocks
#print axioms slice_decodes
end Validator.Lower
