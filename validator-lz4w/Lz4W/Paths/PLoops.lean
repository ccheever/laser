import Lz4W.Paths.PBuilders

/-! [inferred] Word loops for sequential eight-byte history copies and
sixteen-byte repeated patterns. The local initialized prefix may exceed the
logical match length and is shortened only at the outgoing checkpoint.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — small-offset wild loops.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000

def chunk8 (s : State) : State := execWords [183,184,185,186] s

def Kept (s t : State) : Prop :=
  ∀ r : Fin 31, r.val ≠ 2 → r.val ≠ 9 → r.val ≠ 12 → r.val ≠ 13 → r.val ≠ 14 →
    t.x r = s.x r

theorem kept_refl (s : State) : Kept s s := by intro r _ _ _ _ _; rfl

theorem kept_trans {s t u : State} (h : Kept s t) (g : Kept t u) : Kept s u := by
  intro r h2 h9 h12 h13 h14
  exact (g r h2 h9 h12 h13 h14).trans (h r h2 h9 h12 h13 h14)

theorem chunk8_registers (s : State) :
    (chunk8 s).x 2 = s.x 2 + 8 ∧
      (chunk8 s).x 9 = s.x 9 + 8 ∧
      Kept s (chunk8 s) ∧ (chunk8 s).v = s.v := by
  refine ⟨?_, ?_, ?_, ?_⟩
  · simp +decide +instances [chunk8, execWords, pword, execMemory, address, writeback,
      execAdd, operand, shift, State.read, State.write, Width.bits,
      State.readX, State.writeX]
  · simp +decide +instances [chunk8, execWords, pword, execMemory, address, writeback,
      execAdd, operand, shift, State.read, State.write, Width.bits,
      State.readX, State.writeX]
  · intro r h2 h9 h12 h13 h14
    simp +decide +instances [chunk8, execWords, pword, execMemory, address, writeback,
      execAdd, operand, shift, State.read, State.write, Width.bits,
      State.readX, State.writeX, h2, h9, h12]
  · simp +decide +instances [chunk8, execWords, pword, execMemory, address, writeback,
      execAdd, State.write, Width.bits, State.writeX]

theorem chunk8_memory (s : State) :
    (chunk8 s).mem = s.mem.writeLE (s.x 2) 8 (s.mem.readLE (s.x 9) 8) := by
  have hm : ∀ t : State, (execWords [185,186] t).mem = t.mem := by
    intro t
    simp +decide +instances [execWords, pword, execAdd, State.write, State.writeX, Width.bits]
  change (execWords [185,186] (execWords [183,184] s)).mem = _
  rw [hm]
  exact scalar_post_transfer_memory s .x (by decide)

theorem chunk8_prefix (dst : Addr) (history : ByteArray)
    (off written distance : Nat) (s : State)
    (he : EffectiveDistance off distance) (hh : off ≤ history.size)
    (hback : distance ≤ off + written)
    (hn : NoWrap dst (history.size + written + 8))
    (h : Prefix dst history off written s.mem)
    (h2 : s.x 2 = ptr dst (history.size + written))
    (h9 : s.x 9 = ptr dst (history.size + written - distance)) :
    Prefix dst history off (written + 8) (chunk8 s).mem := by
  rw [chunk8_memory, h2, h9]
  exact prefix_transfer_eight dst history off written distance s.mem he hh hback hn h

theorem chunk8_segment (c : Context) (s : State) (source target : Nat)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 183)
    (h2 : s.x 2 = ptr c.args.dst target) (h9 : s.x 9 = ptr c.args.dst source)
    (hs : source + 8 ≤ c.args.cap) (ht : target + 8 ≤ c.args.cap) :
    Segment c s (chunk8 s) 4 := by
  apply segment_execWords c [183,184,185,186] s hp
  refine ⟨by decide, hpc, ?_, by decide, ?_, ?_, by decide, ?_, ?_, by decide, ?_, ?_, trivial⟩
  · apply access_memory_dst c.args s true .x 12 9 (.post 8) source
    · simpa [address, State.readX] using h9
    · exact c.contract.dstNoWrap
    · exact hs
  · simp +decide +instances [pword, hpc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · apply access_memory_dst c.args _ false .x 12 2 (.post 8) target
    · simp +decide +instances [pword, execMemory, address, writeback, State.readX, State.writeX, h2]
    · exact c.contract.dstNoWrap
    · exact ht
  · simp +decide +instances [pword, hpc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · exact access_none rfl
  · simp +decide +instances [pword, hpc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · exact access_none rfl

theorem condition_lo64 (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 3 = decide (a.toNat < b.toNat) := by
  simpa only [BitVec.lt_def, Lower.condCode] using Lower.condition_sub .lo a b

theorem chunk8_pc (s : State) :
    (chunk8 s).pc = if (s.x 2 + 8).toNat < (s.x 10).toNat then s.pc else s.pc + 16 := by
  simp +decide +instances [chunk8, execWords, pword, execMemory, address, writeback,
    execAdd, operand, shift, State.read, State.write, Width.bits,
    State.readX, State.writeX, BitVec.add_assoc]
  change (if condition (addWithCarry (s.x 2 + 8) (~~~s.x 10) true).2 3 = true
    then s.pc else s.pc + 16) = _
  rw [condition_lo64]
  simp [BitVec.toNat_add]

theorem copy8_loop (c : Context) (history : ByteArray) (off len distance written : Nat)
    (s : State) (hp : Placed c.base s.mem) (hpc : s.pc = pc c 183)
    (he : EffectiveDistance off distance) (hh : off ≤ history.size)
    (hback : distance ≤ off + written) (hw : written ≤ len + 7)
    (hc : history.size + len + 16 ≤ c.args.cap)
    (h : Prefix c.args.dst history off written s.mem)
    (h2 : s.x 2 = ptr c.args.dst (history.size + written))
    (h9 : s.x 9 = ptr c.args.dst (history.size + written - distance))
    (h10 : s.x 10 = ptr c.args.dst (history.size + len)) :
    ∃ t k, 0 < k ∧ k ≤ 4 * (len - written) + 5 ∧ Segment c s t k ∧
      t.pc = pc c 231 ∧ Prefix c.args.dst history off len t.mem ∧ Kept s t := by
  have initialized : distance ≤ history.size + written := by omega
  have nw (j : Nat) (hj : j ≤ c.args.cap) : NoWrap c.args.dst j := by
    have hn := c.contract.dstNoWrap
    unfold NoWrap at *
    omega
  have segment := chunk8_segment c s (history.size + written - distance)
    (history.size + written) hp hpc h2 h9 (by omega) (by omega)
  have bytes := chunk8_prefix c.args.dst history off written distance s he hh hback
    (nw _ (by omega)) h h2 h9
  obtain ⟨reg2, reg9, kept, _⟩ := chunk8_registers s
  have out2 : (chunk8 s).x 2 = ptr c.args.dst (history.size + (written + 8)) := by
    rw [reg2, h2]
    simp [ptr, BitVec.add_assoc, ← BitVec.ofNat_add, Nat.add_assoc]
  have out9 : (chunk8 s).x 9 = ptr c.args.dst (history.size + (written + 8) - distance) := by
    rw [reg9, h9]
    have eq : history.size + written - distance + 8 = history.size + (written + 8) - distance := by omega
    simpa [ptr, BitVec.add_assoc, ← BitVec.ofNat_add] using congrArg (ptr c.args.dst) eq
  have out10 : (chunk8 s).x 10 = ptr c.args.dst (history.size + len) :=
    (kept 10 (by decide) (by decide) (by decide) (by decide) (by decide)).trans h10
  have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp segment.frame
  have compare : (s.x 2 + 8).toNat < (s.x 10).toNat ↔ written + 8 < len := by
    rw [h2, h10]
    have peq : ptr c.args.dst (history.size + written) + 8 =
        ptr c.args.dst (history.size + written + 8) := by
      simp [ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    rw [peq, ptr_toNat c.args.dst _ (nw _ (by omega)),
      ptr_toNat c.args.dst _ (nw _ (by omega))]
    omega
  by_cases more : written + 8 < len
  · have loopPC : (chunk8 s).pc = pc c 183 := by
      rw [chunk8_pc, ite_eq_left (compare.mpr more), hpc]
    obtain ⟨t, k, positive, bound, tail, endPC, correct, tailKept⟩ :=
      copy8_loop c history off len distance (written + 8) (chunk8 s) image loopPC he hh
        (by omega) (by omega) hc bytes out2 out9 out10
    refine ⟨t, 4+k, by omega, by omega,
      segment_trans c s (chunk8 s) t 4 k segment tail, endPC, correct, kept_trans kept tailKept⟩
  · have endPC : (chunk8 s).pc = pc c 187 := by
      rw [chunk8_pc, ite_eq_right (fun hlt => more (compare.mp hlt)), hpc]
      simp [pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    let t := exec (pword 187) (chunk8 s)
    have last : Segment c (chunk8 s) t 1 := segment_step_at c _ image 187 (pword 187)
      (pword_image (by decide)) endPC (access_none rfl)
    refine ⟨t, 5, by decide, by omega, ?_, ?_, ?_, ?_⟩
    · exact segment_trans c s (chunk8 s) t 4 1 segment last
    · change (exec (pword 187) (chunk8 s)).pc = _
      simp [pword, endPC, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    · change Prefix c.args.dst history off len (chunk8 s).mem
      exact prefix_mono bytes (by omega)
    · intro r h2 h9 h12 h13 h14
      change (chunk8 s).x r = s.x r
      exact kept r h2 h9 h12 h13 h14
termination_by len - written

end Lz4W.Paths.P
