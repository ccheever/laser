import Validator.Lower.Variant.StepContract
import Validator.Lower.Variant.LayerLiteral

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] pool bytes are certified by full-image placement.
namespace Validator.Lower.Variant
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

theorem pool_placed (m : Mem) (base : Addr) (hp : Placed m base) :
    m.readLE (base+604) 16 = Showcase.IdentStep2.lowTable ∧
    m.readLE (base+620) 16 = Showcase.IdentStep2.highTable := by
  have low : ∀ j : Fin 4, Image.words[151+j.val]'(by have := Image.sizes; omega) =
      Showcase.IdentStep2.lowTable.extractLsb' (32*j.val) 32 := by decide
  have high : ∀ j : Fin 4, Image.words[155+j.val]'(by have := Image.sizes; omega) =
      Showcase.IdentStep2.highTable.extractLsb' (32*j.val) 32 := by decide
  constructor
  · apply readLE16_of_words
    intro j hj
    have h := (hp (151+j) (by have := Image.sizes; omega)).trans (low ⟨j,hj⟩)
    simpa [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc] using h
  · apply readLE16_of_words
    intro j hj
    have h := (hp (155+j) (by have := Image.sizes; omega)).trans (high ⟨j,hj⟩)
    simpa [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc] using h

#print axioms pool_placed
end Validator.Lower.Variant
