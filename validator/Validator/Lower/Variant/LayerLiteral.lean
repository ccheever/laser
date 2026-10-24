import Validator.Lower.Placement

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] derive literal values from placed words.
namespace Validator.Lower
set_option maxHeartbeats 1000000

theorem readLE_bits (m : Mem) (a : Addr) (n j : Nat) (hj : j < 8*n) :
    (m.readLE a n).getLsbD j = (m (a+BitVec.ofNat 64 (j/8))).getLsbD (j%8) := by
  have hb := Showcase.readLE_byte m a n (j/8) (by omega)
  have he := congrArg (fun b => b.getLsbD (j%8)) hb
  simpa [BitVec.getLsbD_extractLsb',show j%8 < 8 by omega,
    show 8*(j/8)+j%8 = j by omega] using he

theorem readLE16_of_words (m : Mem) (a : Addr) (v : BitVec 128)
    (h : ∀ j, j < 4 → m.readLE (a+BitVec.ofNat 64 (4*j)) 4 = v.extractLsb' (32*j) 32) :
    m.readLE a 16 = v := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  have hw := congrArg (fun w => w.getLsbD (i%32)) (h (i/32) (by omega))
  rw [readLE_bits m _ 4 (i%32) (by omega)] at hw
  simp only [BitVec.getLsbD_extractLsb',show i%32 < 32 by omega,decide_true,Bool.true_and,
    show 32*(i/32)+i%32 = i by omega] at hw
  rw [readLE_bits m a 16 i hi]
  simpa only [BitVec.add_assoc,← BitVec.ofNat_add,
    show 4*(i/32)+(i%32)/8 = i/8 by omega,
    show i%32%8 = i%8 by omega] using hw

#print axioms readLE_bits
#print axioms readLE16_of_words
end Validator.Lower
