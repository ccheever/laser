import Lz4W.Paths.WMachine

/-! [observed] The nine scalar guards from generic match entry to wide copy.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — capacity and distance guards.
-/
namespace Lz4W.Paths.W
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

@[local simp] theorem fin0 : (0 : Fin 31).val = 0 := rfl
@[local simp] theorem fin1 : (1 : Fin 31).val = 1 := rfl
@[local simp] theorem fin2 : (2 : Fin 31).val = 2 := rfl
@[local simp] theorem fin3 : (3 : Fin 31).val = 3 := rfl
@[local simp] theorem fin4 : (4 : Fin 31).val = 4 := rfl
@[local simp] theorem fin5 : (5 : Fin 31).val = 5 := rfl
@[local simp] theorem fin6 : (6 : Fin 31).val = 6 := rfl
@[local simp] theorem fin7 : (7 : Fin 31).val = 7 := rfl
@[local simp] theorem fin8 : (8 : Fin 31).val = 8 := rfl
@[local simp] theorem fin9 : (9 : Fin 31).val = 9 := rfl
@[local simp] theorem fin10 : (10 : Fin 31).val = 10 := rfl
@[local simp] theorem fin12 : (12 : Fin 31).val = 12 := rfl
@[local simp] theorem fin16 : (16 : Fin 31).val = 16 := rfl
@[local simp] theorem fin17 : (17 : Fin 31).val = 17 := rfl

def prepare (s : State) : State := execs [136,137,138,139,140,141,142,143,144] s

theorem prepare_properties (c : Context) (s : State) (history length distance : Nat)
    (hpc : s.pc = pc c 136)
    (h2 : s.x 2 = ptr c.args.dst history) (h3 : s.x 3 = ptr c.args.dst c.args.cap)
    (h7 : s.x 7 = BitVec.ofNat 64 length) (h8 : s.x 8 = BitVec.ofNat 64 distance)
    (capacity : history + length + 32 ≤ c.args.cap)
    (distanceBound : 16 ≤ distance ∧ distance ≤ history)
    (limit : c.args.cap ≤ Lz4Spec.maxBytes) :
    Trace c [136,137,138,139,140,141,142,143,144] s ∧
    (prepare s).pc = pc c 145 ∧ (prepare s).mem = s.mem ∧
    (prepare s).x 10 = ptr c.args.dst (history + length) ∧
    (∀ r : Fin 31, r.val ≠ 10 → r.val ≠ 12 → (prepare s).x r = s.x r) := by
  have limit64 : c.args.cap < 2^64 := by unfold Lz4Spec.maxBytes at limit; omega
  have limit32 : c.args.cap < 2^32 := by unfold Lz4Spec.maxBytes at limit; omega
  have sub : s.x 3 - s.x 2 = BitVec.ofNat 64 (c.args.cap-history) := by
    rw [h3, h2, ptr_sub_ptr _ _ _ (by omega)]
  have rem : BitVec.ofNat 64 (c.args.cap-history) - s.x 7 =
      BitVec.ofNat 64 (c.args.cap-history-length) := by
    rw [h7, ofNat_sub _ _ (by omega)]
  have first : condition (addWithCarry (s.x 7) (~~~(BitVec.ofNat 64 (c.args.cap-history))) true).2 8 = false := by
    rw [condition_hi, h7]
    simp only [BitVec.toNat_ofNat, Nat.mod_eq_of_lt (show length < 2^64 by omega),
      Nat.mod_eq_of_lt (show c.args.cap-history < 2^64 by omega), decide_eq_false_iff_not]
    omega
  have second : condition (addWithCarry (BitVec.ofNat 64 (c.args.cap-history-length)) (~~~32) true).2 3 = false := by
    rw [condition_lo]
    simp only [BitVec.toNat_ofNat, Nat.mod_eq_of_lt (show c.args.cap-history-length < 2^64 by omega),
      decide_eq_false_iff_not]
    change ¬ (c.args.cap - history - length < 32)
    omega
  have third : condition (addWithCarry ((s.x 8).setWidth 32) (~~~16) true).2 3 = false := by
    rw [condition_lo32, h8]
    simp only [BitVec.setWidth_ofNat_of_le (show 32 ≤ 64 by decide), BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt (show distance < 2^32 by omega), decide_eq_false_iff_not]
    change ¬ (distance < 16)
    omega
  have tr : Trace c [136,137,138,139,140,141,142,143,144] s := by
    simp only [Trace, Machine.WordsSafe, at136, at137, at138, at139, at140,
      at141, at142, at143, at144]
    simp [words, code, AccessSafe, accesses, State.writeX, sub, rem, hpc,
      pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    simp_all [BitVec.add_assoc, ← BitVec.ofNat_add]
  refine ⟨tr, ?_, ?_, ?_, ?_⟩
  · simp [prepare, execs, Machine.execWords, State.writeX, sub, rem, hpc,
      pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    simp_all [BitVec.add_assoc, ← BitVec.ofNat_add]
  · simp [prepare, execs, Machine.execWords]
  · simp [prepare, execs, Machine.execWords, State.writeX, h2, h7, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · intro r hr10 hr12
    simp [prepare, execs, Machine.execWords, State.writeX, hr10, hr12]

theorem prepare_segment (c : Context) (s : State) (hp : Placed c.base s.mem)
    (history length distance : Nat)
    (hpc : s.pc = pc c 136)
    (h2 : s.x 2 = ptr c.args.dst history) (h3 : s.x 3 = ptr c.args.dst c.args.cap)
    (h7 : s.x 7 = BitVec.ofNat 64 length) (h8 : s.x 8 = BitVec.ofNat 64 distance)
    (capacity : history + length + 32 ≤ c.args.cap)
    (distanceBound : 16 ≤ distance ∧ distance ≤ history)
    (limit : c.args.cap ≤ Lz4Spec.maxBytes) : Segment c s (prepare s) 9 :=
  trace_segment c _ s hp (prepare_properties c s history length distance
    hpc h2 h3 h7 h8 capacity distanceBound limit).1

#print axioms prepare_properties
#print axioms prepare_segment
end Lz4W.Paths.W
