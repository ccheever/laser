import Lz4W.Paths.OMachine

/-! [observed] The two source bytes name the same mathematical offset as LDRH.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — little-endian block offset.
-/
namespace Lz4W.Paths.O
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option linter.unusedSimpArgs false

theorem bytes_get_nat (m : Mem) (base : Addr) (n i : Nat) (h : i < n) :
    ((bytes m base n)[i]'(by simp only [bytes_size]; exact h)).toNat = (m (ptr base i)).toNat := by
  change ((Array.ofFn fun j : Fin n => UInt8.ofNat (m (ptr base j.val)).toNat)[i]'(by simpa only [Array.size_ofFn] using h)).toNat = _
  rw [Array.getElem_ofFn]
  simp [Nat.mod_eq_of_lt (m (ptr base i)).isLt]

theorem offset_load_nat (c : Context) (a : Abstract.State) (s : State)
    (hsrc : bytes s.mem c.args.src c.args.n = c.input)
    (h : a.pos + 2 ≤ c.args.n) :
    (s.mem.readLE (ptr c.args.src a.pos) 2).toNat =
      (c.input[a.pos]'(by simp only [Context.input,bytes_size]; omega)).toNat + 256 * (c.input[a.pos+1]'(by simp only [Context.input,bytes_size]; omega)).toNat := by
  have hsize : c.input.size = c.args.n := by simp [Context.input]
  have h0 : (c.input[a.pos]'(by simp only [Context.input,bytes_size]; omega)).toNat = (s.mem (ptr c.args.src a.pos)).toNat := by
    simpa only [hsrc] using bytes_get_nat s.mem c.args.src c.args.n a.pos (by omega)
  have h1 : (c.input[a.pos+1]'(by simp only [Context.input,bytes_size]; omega)).toNat = (s.mem (ptr c.args.src (a.pos+1))).toNat := by
    simpa only [hsrc] using bytes_get_nat s.mem c.args.src c.args.n (a.pos+1) (by omega)
  rw [h0,h1]
  simp only [Mem.readLE, BitVec.toNat_cast, BitVec.toNat_append]
  simp +decide [ptr, BitVec.add_assoc,
    ← BitVec.ofNat_add, Nat.mul_comm, Nat.add_comm]
  rw [← Nat.shiftLeft_add_eq_or_of_lt (s.mem (c.args.src + BitVec.ofNat 64 a.pos)).isLt]
  simp [Nat.shiftLeft_eq, Nat.mul_comm, Nat.add_comm]

end Lz4W.Paths.O
