import Validator.Showcase.FragmentV1Relation

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — selected record reads depend on their field bytes.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1

theorem token_of_fields (m n : Mem) (base : Addr) (i : Nat)
    (fields : ∀ field, field ≤ 12 →
      m.readLE (base + BitVec.ofNat 64 (16*i) + BitVec.ofNat 64 field) 4 =
        n.readLE (base + BitVec.ofNat 64 (16*i) + BitVec.ofNat 64 field) 4) :
    readToken m base i = readToken n base i := by
  dsimp only [readToken]
  congr 1
  · simpa only [BitVec.add_zero] using fields 0 (by decide)
  · exact fields 4 (by decide)
  · exact fields 8 (by decide)
  · exact fields 12 (by decide)

theorem refusal_of_fields (m n : Mem) (base : Addr) (i : Nat)
    (fields : ∀ field, field ≤ 8 →
      m.readLE (base + BitVec.ofNat 64 (12*i) + BitVec.ofNat 64 field) 4 =
        n.readLE (base + BitVec.ofNat 64 (12*i) + BitVec.ofNat 64 field) 4) :
    readRefusal m base i = readRefusal n base i := by
  dsimp only [readRefusal]
  congr 1
  · simpa only [BitVec.add_zero] using fields 0 (by decide)
  · exact fields 4 (by decide)
  · exact fields 8 (by decide)

#print axioms token_of_fields
#print axioms refusal_of_fields
end S4Shape.V2.RootMemory
