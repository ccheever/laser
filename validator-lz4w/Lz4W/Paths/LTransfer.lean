import Lz4W.Machine

/-! [inferred] Literal transfers keep their source snapshot even when source
overlaps the immutable image. Each width is exact; wild-copy rounding is a
separate loop obligation.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact literal transfers.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

@[simp] theorem bytes_get (m : Mem) (base : Addr) (n i : Nat) (hi : i < n) :
    (bytes m base n)[i]'(by simpa using hi) = UInt8.ofNat (m (ptr base i)).toNat := by
  simp [bytes, ByteArray.getElem_eq_getElem_data]

theorem bytes_eq_iff (m : Mem) (base : Addr) (n : Nat) (out : ByteArray) :
    bytes m base n = out ↔ n = out.size ∧
      ∀ i, (hi : i < n) → (hj : i < out.size) →
        UInt8.ofNat (m (ptr base i)).toNat = out[i]'hj := by
  constructor
  · intro h
    subst out
    exact ⟨by simp, fun i hi _ => (bytes_get m base n i hi).symm⟩
  · rintro ⟨hs, hb⟩
    apply ByteArray.ext_getElem
    · simpa using hs
    · intro i hi hj
      exact (bytes_get m base n i (by simpa using hi)).trans (hb i (by simpa using hi) hj)

def literalLoad (size : Size) : Instr :=
  .memory true size (if size == .q then 0 else 12) 0 (.post (BitVec.ofNat 64 size.bytes))

def literalStore (size : Size) : Instr :=
  .memory false size (if size == .q then 0 else 12) 2 (.post (BitVec.ofNat 64 size.bytes))

def literalTransfer (size : Size) (s : State) : State :=
  exec (literalStore size) (exec (literalLoad size) s)

theorem literalTransfer_mem (size : Size) (s : State) :
    (literalTransfer size s).mem = s.mem.writeLE (s.x 2) size.bytes
      (s.mem.readLE (s.x 0) size.bytes) := by
  cases size <;>
    simp [literalTransfer, literalLoad, literalStore, execMemory, address, writeback,
      State.readX, State.writeX, State.readV, State.writeV, Size.bytes,
      BitVec.setWidth_setWidth_of_le]

@[simp] theorem literalTransfer_x0 (size : Size) (s : State) :
    (literalTransfer size s).x 0 = ptr (s.x 0) size.bytes := by
  cases size <;>
    simp [literalTransfer, literalLoad, literalStore, execMemory, address, writeback,
      State.readX, State.writeX, State.readV, State.writeV, ptr]

@[simp] theorem literalTransfer_x2 (size : Size) (s : State) :
    (literalTransfer size s).x 2 = ptr (s.x 2) size.bytes := by
  cases size <;>
    simp [literalTransfer, literalLoad, literalStore, execMemory, address, writeback,
      State.readX, State.writeX, State.readV, State.writeV, ptr]

theorem literalTransfer_other (size : Size) (s : State) (r : Fin 31)
    (h0 : r.val ≠ 0) (h2 : r.val ≠ 2) (h12 : r.val ≠ 12) :
    (literalTransfer size s).x r = s.x r := by
  have hr0 : r ≠ 0 := by intro he; exact h0 (congrArg Fin.val he)
  cases size <;>
    simp [literalTransfer, literalLoad, literalStore, execMemory, address, writeback,
      State.readX, State.writeX, State.readV, State.writeV, hr0, h2, h12]

@[simp] theorem literalTransfer_pc (size : Size) (s : State) :
    (literalTransfer size s).pc = s.pc + 8 := by
  simp [literalTransfer, literalLoad, literalStore, BitVec.add_assoc]

theorem literalTransfer_byte (size : Size) (s : State) (i : Nat) (hi : i < size.bytes) :
    (literalTransfer size s).mem (ptr (s.x 2) i) = s.mem (ptr (s.x 0) i) := by
  rw [literalTransfer_mem, writeLE_byte _ _ _ _ (by cases size <;> decide) i hi]
  exact Showcase.readLE_byte _ _ _ i hi

theorem literalTransfer_frame (size : Size) (s : State) (p : Addr)
    (h : ∀ i, i < size.bytes → p ≠ ptr (s.x 2) i) :
    (literalTransfer size s).mem p = s.mem p := by
  rw [literalTransfer_mem]
  exact Showcase.writeLE_frame _ _ _ _ _ h

theorem literalTransfer_segment (c : Context) (size : Size) (s : State)
    (j : Nat) (hp : Placed c.base s.mem) (hpc : s.pc = pc c j)
    (hl : Image.instructions[j]? = some (literalLoad size))
    (hs : Image.instructions[j+1]? = some (literalStore size))
    (input output : Nat) (hx0 : s.x 0 = ptr c.args.src input)
    (hx2 : s.x 2 = ptr c.args.dst output)
    (hin : input + size.bytes ≤ c.args.n) (hout : output + size.bytes ≤ c.args.cap) :
    Segment c s (literalTransfer size s) 2 := by
  let u := exec (literalLoad size) s
  have ha : AccessSafe c.args (literalLoad size) s := by
    apply access_load_source _ _ _ _ _ _ input
    · simp [literalLoad, address, State.readX, hx0]
    · exact c.contract.srcNoWrap
    · exact hin
  have first := segment_step_at c s hp j _ hl hpc ha
  have upc : u.pc = pc c (j+1) := by
    change s.pc + 4 = _
    rw [hpc]
    simp [pc, ptr, Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]
  have uimage : Placed c.base u.mem :=
    placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp first.frame
  have ux2 : u.x 2 = s.x 2 := by
    cases size <;> simp [u, literalLoad, execMemory, address, writeback,
      State.readX, State.writeX, State.writeV]
  have hb : AccessSafe c.args (literalStore size) u := by
    apply access_memory_dst _ _ _ _ _ _ _ output
    · simp [literalStore, address, State.readX, ux2, hx2]
    · exact c.contract.dstNoWrap
    · exact hout
  exact segment_trans c s u _ 1 1 first
    (segment_step_at c u uimage (j+1) _ hs upc hb)

theorem literalTransfer_prefix (c : Context) (size : Size) (s : State)
    (output : Nat) (hx2 : s.x 2 = ptr c.args.dst output)
    (hout : output + size.bytes ≤ c.args.cap) :
    ∀ i, i < output →
      (literalTransfer size s).mem (ptr c.args.dst i) = s.mem (ptr c.args.dst i) := by
  intro i hi
  apply literalTransfer_frame
  intro j hj he
  rw [hx2, ptr_ptr] at he
  have hc := c.contract.dstNoWrap
  unfold NoWrap at hc
  have := ptr_injective c.args.dst (by omega) (by omega) he
  omega

theorem literalTransfer_append (c : Context) (size : Size) (s : State)
    (input output : Nat) (hx0 : s.x 0 = ptr c.args.src input)
    (hx2 : s.x 2 = ptr c.args.dst output)
    (hout : output + size.bytes ≤ c.args.cap) :
    bytes (literalTransfer size s).mem c.args.dst (output + size.bytes) =
      bytes s.mem c.args.dst output ++ bytes s.mem (ptr c.args.src input) size.bytes := by
  apply ByteArray.ext_getElem
  · simp
  · intro i hi hj
    have hi' : i < output + size.bytes := by simpa using hi
    rw [bytes_get _ _ _ i hi']
    by_cases before : i < output
    · rw [ByteArray.getElem_append_left (by simpa using before), bytes_get _ _ _ i before,
        literalTransfer_prefix c size s output hx2 hout i before]
    · have htail : i - output < size.bytes := by omega
      rw [ByteArray.getElem_append_right (by simpa using Nat.le_of_not_gt before)]
      simp only [bytes_size]
      rw [bytes_get _ _ _ (i-output) htail]
      have he : ptr c.args.dst i = ptr (s.x 2) (i-output) := by
        rw [hx2, ptr_ptr]; congr 1; omega
      rw [he, literalTransfer_byte size s (i-output) htail, hx0]

end Lz4W.Paths.L
