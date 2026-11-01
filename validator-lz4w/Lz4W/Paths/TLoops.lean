import Lz4W.Paths.TCopy

/-! [inferred] Exact Q/X copy loops, with physical initialized prefixes.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact-capacity tails.
-/
namespace Lz4W.Paths.T
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

abbrev chunkSize (wide : Bool) : Size := if wide then .q else .x
abbrev chunkWord (wide : Bool) : Nat := if wide then 210 else 220
abbrev chunkWidth (wide : Bool) : Nat := (chunkSize wide).bytes

theorem copyRegs_congr {c : Context} {a : Abstract.State} {off len k : Nat} {s t : State}
    (h : CopyRegs c a off len k s)
    (g : ∀ r : Fin 31, r ≠ 7 → r ≠ 12 → t.x r = s.x r) : CopyRegs c a off len k t := by
  rcases h with ⟨h0,h1,h2,h3,h4,h5,h8,h9,h10,h16,h17⟩
  constructor
  all_goals rw [g _ (by decide) (by decide)] <;> assumption

theorem nat64 (n : Nat) (h : n < 2^64) : (BitVec.ofNat 64 n).toNat = n :=
  Nat.mod_eq_of_lt h

theorem pointer_lt (p : Addr) (n i j : Nat) (hn : NoWrap p n) (hi : i ≤ n) (hj : j ≤ n) :
    (ptr p i < ptr p j) ↔ i < j := by
  unfold NoWrap at hn
  rw [BitVec.lt_def, ptr_toNat _ _ (by omega), ptr_toNat _ _ (by omega)]
  omega

-- [inferred] The post-transfer three words recompute the mathematical remainder.
theorem chunk_control (c : Context) (a : Abstract.State) (off len k : Nat) (wide : Bool)
    (s : State) (hr : CopyRegs c a off len k s) (hk : k ≤ len)
    (hc : a.out.size+len ≤ c.args.cap) (hp : Placed c.base s.mem)
    (hpc : s.pc = pc c (chunkWord wide+2)) :
    ∃ t, Segment c s t 3 ∧ CopyRegs c a off len k t ∧ t.mem = s.mem ∧
      t.pc = pc c (if k+chunkWidth wide ≤ len then chunkWord wide else chunkWord wide+5) := by
  let js := [chunkWord wide+2, chunkWord wide+3, chunkWord wide+4]
  let t := execs js s
  have he : s.x 10 - s.x 2 = BitVec.ofNat 64 (len-k) := by
    rw [hr.matchEnd, hr.output, ptr_sub_ptr _ _ _ (by omega)]
    congr 1; omega
  have hn : len-k < 2^64 := by
    have := c.contract.dstNoWrap
    unfold NoWrap at this; omega
  have guard : (BitVec.ofNat 64 (chunkWidth wide) ≤ BitVec.ofNat 64 (len-k)) ↔
      k+chunkWidth wide ≤ len := by
    rw [BitVec.le_def, nat64 _ (by cases wide <;> decide), nat64 _ hn]
    omega
  have effect : t =
      {s.writeX 7 (BitVec.ofNat 64 (len-k)) with
        flags := (addWithCarry (BitVec.ofNat 64 (len-k))
          (~~~BitVec.ofNat 64 (chunkWidth wide)) true).2,
        pc := pc c (if k+chunkWidth wide ≤ len then chunkWord wide else chunkWord wide+5)} := by
    by_cases more : k+chunkWidth wide ≤ len <;> cases wide <;>
      simp only [chunkWidth, chunkSize, Size.bytes, Bool.false_eq_true, ite_false, ite_true] at more guard ⊢ <;>
      simp [-Lower.exec_add, -Lower.exec_logical, t, js, execs, Machine.execWords, ops, exec_sub64, exec_cmpImm64, exec_bc, condition_hs,
        State.readX, State.writeX, he, hpc, chunkWidth, chunkSize, chunkWord,
        guard, more, Size.bytes, pc, ptr, BitVec.add_assoc]
    all_goals apply Eq.trans (condition_rhs_hs _ _)
    all_goals simp_all only [BitVec.reduceNot, decide_eq_true_eq, decide_eq_false_iff_not, not_false_eq_true]
  have chain : Chain c js s := by
    cases wide <;>
      simp [-Lower.exec_add, -Lower.exec_logical, js, Chain, Machine.WordsSafe, and_assoc, ops, exec_sub64, exec_cmpImm64, exec_bc, condition_hs,
        State.readX, State.writeX, hpc, pc, ptr, BitVec.add_assoc,
        chunkWord, AccessSafe, accesses]
  refine ⟨t, chain_segment c js s hp chain, ?_, ?_, ?_⟩
  · apply copyRegs_congr hr
    intro r h7 h12
    rw [effect]
    have h7' : r.val ≠ 7 := fun h => h7 (Fin.ext h)
    simp [State.writeX, h7']
  · rw [effect]; rfl
  · rw [effect]

/-- [inferred] Each loop iteration costs five instructions and copies a full
chunk. The remaining suffix is strictly shorter than the transfer width. -/
theorem chunk_loop (c : Context) (a : Abstract.State) (off len k : Nat) (wide : Bool)
    (s : State) (ho : 0 < off) (hh : off ≤ a.out.size)
    (hw : chunkWidth wide ≤ off) (hk : k+chunkWidth wide ≤ len)
    (hc : a.out.size+len ≤ c.args.cap) (hp : Placed c.base s.mem)
    (hpc : s.pc = pc c (chunkWord wide)) (hr : CopyRegs c a off len k s)
    (hb : Prefix s.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len) (a.out.size+k)) :
    ∃ t k' count, k+chunkWidth wide ≤ k' ∧ k' ≤ len ∧ len-k' < chunkWidth wide ∧
      count ≤ 5*(k'-k) ∧ Segment c s t count ∧ CopyRegs c a off len k' t ∧
      Prefix t.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len) (a.out.size+k') ∧
      t.pc = pc c (chunkWord wide+5) := by
  let u := transfer (chunkSize wide) s
  have first : Segment c s u 2 := by
    apply transfer_segment c s (chunkSize wide) (chunkWord wide) hp hpc
    · cases wide <;> decide
    · cases wide <;> decide
    · exact hr.read
    · exact hr.output
    · change a.out.size-off+k+chunkWidth wide ≤ _; omega
    · change a.out.size+k+chunkWidth wide ≤ _; omega
  have ur := transfer_regs c a off len k (chunkSize wide) s hr
  have ub := transfer_prefix c a.out off len k (chunkSize wide) s ho hh hw hk hc hr.output hr.read hb
  have up : Placed c.base u.mem :=
    placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp first.frame
  have uloc : u.pc = pc c (chunkWord wide+2) := by
    simp [u, transfer_pc, hpc, pc, ptr, Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]
  obtain ⟨v, second, vr, vm, vpc⟩ := chunk_control c a off len (k+chunkWidth wide) wide u ur
    (by omega) hc up uloc
  have both : Segment c s v 5 := segment_trans c s u v 2 3 first second
  have vb : Prefix v.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len)
      (a.out.size+(k+chunkWidth wide)) := by rw [vm]; simpa only [Nat.add_assoc] using ub
  by_cases more : k+chunkWidth wide+chunkWidth wide ≤ len
  · have vp : Placed c.base v.mem :=
      placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp both.frame
    obtain ⟨t,k',count,lower,upper,tail,cost,rest,tr,tb,tpc⟩ :=
      chunk_loop c a off len (k+chunkWidth wide) wide v ho hh hw more hc vp
        (by simpa only [ite_eq_left more] using vpc) vr vb
    refine ⟨t,k',5+count,by omega,upper,tail,?_,segment_trans c s v t 5 count both rest,tr,tb,tpc⟩
    have widthPos : 0 < chunkWidth wide := by cases wide <;> decide
    omega
  · refine ⟨v,k+chunkWidth wide,5,by omega,by omega,by omega,?_,both,vr,vb,?_⟩
    · have widthPos : 0 < chunkWidth wide := by cases wide <;> decide
      omega
    · simpa only [ite_eq_right more] using vpc
termination_by len-k
 decreasing_by
  have widthPos : 0 < chunkWidth wide := by cases wide <;> decide
  omega

#print axioms chunk_control
#print axioms chunk_loop
end Lz4W.Paths.T
