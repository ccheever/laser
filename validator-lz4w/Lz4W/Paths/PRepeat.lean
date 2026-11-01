import Lz4W.Paths.PLoops

/-! [inferred] Repeated-vector word loop for offsets one, two and four.
The pattern is retained while each store extends the initialized prefix.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — repeated sixteen-byte stores.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000

def chunk16 (s : State) : State := execWords [201,202,203] s

def Pattern (history : ByteArray) (off : Nat) (v : BitVec 128) : Prop :=
  ∀ written, written % off = 0 → ∀ j, j < 16 →
    Showcase.lane v j = modelByte history off (history.size + written + j)

theorem chunk16_registers (s : State) :
    (chunk16 s).x 2 = s.x 2 + 16 ∧ Kept s (chunk16 s) ∧ (chunk16 s).v = s.v := by
  refine ⟨?_, ?_, ?_⟩
  · simp +decide +instances [chunk16, execWords, Machine.execWords, pword, execMemory, address, writeback,
      execAdd, operand, shift, State.read, State.write, Width.bits,
      State.readX, State.writeX]
  · intro r h2 h9 h12 h13 h14
    simp +decide +instances [chunk16, execWords, Machine.execWords, pword, execMemory, address, writeback,
      execAdd, operand, shift, State.read, State.write, Width.bits,
      State.readX, State.writeX, h2]
  · simp +decide +instances [chunk16, execWords, Machine.execWords, pword, execMemory, address, writeback,
      execAdd, State.write, Width.bits, State.writeX]

theorem chunk16_memory (s : State) :
    (chunk16 s).mem = s.mem.writeLE (s.x 2) 16 (s.v 0) := by
  simp +decide +instances [chunk16, execWords, Machine.execWords, pword, execMemory, address, writeback,
    execAdd, State.write, State.writeX, Width.bits, State.readX, State.readV, Size.bytes]

theorem chunk16_prefix (dst : Addr) (history : ByteArray) (off written : Nat) (s : State)
    (hn : NoWrap dst (history.size + written + 16))
    (h : Prefix dst history off written s.mem) (hv : Pattern history off (s.v 0))
    (hw : written % off = 0) (h2 : s.x 2 = ptr dst (history.size + written)) :
    Prefix dst history off (written + 16) (chunk16 s).mem := by
  rw [chunk16_memory, h2]
  exact prefix_store dst history off written 16 s.mem (s.v 0) hn h (hv written hw)

theorem chunk16_segment (c : Context) (s : State) (target : Nat)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 201)
    (h2 : s.x 2 = ptr c.args.dst target) (ht : target + 16 ≤ c.args.cap) :
    Segment c s (chunk16 s) 3 := by
  apply segment_execWords c [201,202,203] s hp
  simp only [WordTrace, Machine.WordsSafe, and_assoc]
  refine ⟨by decide, hpc, ?_, by decide, ?_, ?_, by decide, ?_, ?_, trivial⟩
  · apply access_memory_dst c.args s false .q 0 2 (.post 16) target
    · simpa [address, State.readX] using h2
    · exact c.contract.dstNoWrap
    · exact ht
  · simp +decide [pword, hpc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · exact access_none rfl
  · simp +decide [pword, hpc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · exact access_none rfl

theorem chunk16_pc (s : State) :
    (chunk16 s).pc = if (s.x 2 + 16).toNat < (s.x 10).toNat then s.pc else s.pc + 12 := by
  simp +decide +instances [chunk16, execWords, Machine.execWords, pword, execMemory, address, writeback,
    execAdd, operand, shift, State.read, State.write, Width.bits,
    State.readX, State.writeX, BitVec.add_assoc]
  change (if condition (addWithCarry (s.x 2 + 16) (~~~s.x 10) true).2 3 = true
    then s.pc else s.pc + 12) = _
  rw [Machine.condition_lo]
  simp [BitVec.toNat_add]

theorem repeat16_loop (c : Context) (history : ByteArray) (off len written : Nat)
    (s : State) (hp : Placed c.base s.mem) (hpc : s.pc = pc c 201)
    (ho : off = 1 ∨ off = 2 ∨ off = 4) (hw : written < len)
    (phase : written % off = 0) (hc : history.size + len + 16 ≤ c.args.cap)
    (h : Prefix c.args.dst history off written s.mem) (hv : Pattern history off (s.v 0))
    (h2 : s.x 2 = ptr c.args.dst (history.size + written))
    (h10 : s.x 10 = ptr c.args.dst (history.size + len)) :
    ∃ t k, 0 < k ∧ k ≤ 3 * (len - written) + 4 ∧ Segment c s t k ∧
      t.pc = pc c 231 ∧ Prefix c.args.dst history off len t.mem ∧ Kept s t := by
  have nw (j : Nat) (hj : j ≤ c.args.cap) : NoWrap c.args.dst j := by
    have hn := c.contract.dstNoWrap
    unfold NoWrap at *
    omega
  have segment := chunk16_segment c s (history.size + written) hp hpc h2 (by omega)
  have bytes := chunk16_prefix c.args.dst history off written s (nw _ (by omega)) h hv phase h2
  obtain ⟨reg2, kept, vectors⟩ := chunk16_registers s
  have out2 : (chunk16 s).x 2 = ptr c.args.dst (history.size + (written + 16)) := by
    rw [reg2, h2]
    simp [ptr, BitVec.add_assoc, ← BitVec.ofNat_add, Nat.add_assoc]
  have out10 : (chunk16 s).x 10 = ptr c.args.dst (history.size + len) :=
    (kept 10 (by decide) (by decide) (by decide) (by decide) (by decide)).trans h10
  have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp segment.frame
  have compare : (s.x 2 + 16).toNat < (s.x 10).toNat ↔ written + 16 < len := by
    rw [h2, h10]
    have peq : ptr c.args.dst (history.size + written) + 16 =
        ptr c.args.dst (history.size + written + 16) := by
      simp [ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    rw [peq, ptr_toNat c.args.dst _ (nw _ (by omega)),
      ptr_toNat c.args.dst _ (nw _ (by omega))]
    omega
  by_cases more : written + 16 < len
  · have loopPC : (chunk16 s).pc = pc c 201 := by
      rw [chunk16_pc, ite_eq_left (compare.mpr more), hpc]
    have nextPhase : (written + 16) % off = 0 := by
      rcases ho with rfl | rfl | rfl <;> omega
    have nextPattern : Pattern history off ((chunk16 s).v 0) := by rw [vectors]; exact hv
    obtain ⟨t, k, positive, bound, tail, endPC, correct, tailKept⟩ :=
      repeat16_loop c history off len (written + 16) (chunk16 s) image loopPC ho more
        nextPhase hc bytes nextPattern out2 out10
    refine ⟨t, 3+k, by omega, by omega,
      segment_trans c s (chunk16 s) t 3 k segment tail, endPC, correct, kept_trans kept tailKept⟩
  · have endPC : (chunk16 s).pc = pc c 204 := by
      rw [chunk16_pc, ite_eq_right (fun hlt => more (compare.mp hlt)), hpc]
      simp [pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    let t := exec (pword 204) (chunk16 s)
    have last : Segment c (chunk16 s) t 1 := segment_step_at c _ image 204 (pword 204)
      (pword_image (by decide)) endPC (access_none rfl)
    refine ⟨t, 4, by decide, by omega, ?_, ?_, ?_, ?_⟩
    · exact segment_trans c s (chunk16 s) t 3 1 segment last
    · change (exec (pword 204) (chunk16 s)).pc = _
      simp [pword, endPC, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    · change Prefix c.args.dst history off len (chunk16 s).mem
      exact prefix_mono bytes (by omega)
    · intro r h2 h9 h12 h13 h14
      change (chunk16 s).x r = s.x r
      exact kept r h2 h9 h12 h13 h14
termination_by len - written

end Lz4W.Paths.P
