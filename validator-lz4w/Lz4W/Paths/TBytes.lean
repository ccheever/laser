import Lz4W.Paths.TLoops

/-! [inferred] Increasing byte recurrence completes every short-offset tail.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — byte copies admit overlap.
-/
namespace Lz4W.Paths.T
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

theorem byte_control (c : Context) (a : Abstract.State) (off len k : Nat) (s : State)
    (hr : CopyRegs c a off len k s) (hk : k ≤ len) (hc : a.out.size+len ≤ c.args.cap)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 229) :
    ∃ t, Segment c s t 2 ∧ CopyRegs c a off len k t ∧ t.mem = s.mem ∧
      t.pc = pc c (if k < len then 227 else 231) := by
  let t := execs [229,230] s
  have guard : s.x 2 < s.x 10 ↔ k < len := by
    rw [hr.output, hr.matchEnd, pointer_lt c.args.dst c.args.cap _ _ c.contract.dstNoWrap
      (by omega) hc]
    omega
  have effect : t = {s with
      flags := (addWithCarry (s.x 2) (~~~s.x 10) true).2,
      pc := pc c (if k < len then 227 else 231)} := by
    by_cases more : k < len <;>
      simp [-Lower.exec_add, t, execs, Machine.execWords, ops, State.readX, hpc, guard, more,
        pc, ptr, BitVec.add_assoc]
    all_goals apply Eq.trans (condition_lo _ _)
    all_goals simp_all only [decide_eq_true_eq, decide_eq_false_iff_not, not_false_eq_true]
  have chain : Chain c [229,230] s := by
    simp [-Lower.exec_add, Chain, Machine.WordsSafe, and_assoc, ops, State.readX, hpc, pc, ptr,
      BitVec.add_assoc, AccessSafe, accesses]
  refine ⟨t, chain_segment c _ s hp chain, ?_, ?_, ?_⟩
  · apply copyRegs_congr hr
    intro r h7 h12
    rw [effect]
  · rw [effect]
  · rw [effect]

theorem byte_loop (c : Context) (a : Abstract.State) (off len k : Nat) (s : State)
    (ho : 0 < off) (hh : off ≤ a.out.size) (hk : k < len)
    (hc : a.out.size+len ≤ c.args.cap) (hp : Placed c.base s.mem)
    (hpc : s.pc = pc c 227) (hr : CopyRegs c a off len k s)
    (hb : Prefix s.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len) (a.out.size+k)) :
    ∃ t count, count = 4*(len-k) ∧ Segment c s t count ∧ CopyRegs c a off len len t ∧
      Prefix t.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len) (a.out.size+len) ∧
      t.pc = pc c 231 := by
  let u := transfer .b s
  have first : Segment c s u 2 := by
    apply transfer_segment c s .b 227 hp hpc
    · decide
    · decide
    · exact hr.read
    · exact hr.output
    · change a.out.size-off+k+1 ≤ _; omega
    · change a.out.size+k+1 ≤ _; omega
  have ur : CopyRegs c a off len (k+1) u := transfer_regs c a off len k .b s hr
  have ub := transfer_prefix c a.out off len k .b s ho hh (by change 1 ≤ off; omega)
    (by change k+1 ≤ len; omega) hc hr.output hr.read hb
  have up : Placed c.base u.mem :=
    placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp first.frame
  have uloc : u.pc = pc c 229 := by
    simp [u, transfer_pc, hpc, pc, ptr, BitVec.add_assoc]
  obtain ⟨v,second,vr,vm,vpc⟩ := byte_control c a off len (k+1) u ur (by omega) hc up uloc
  have both : Segment c s v 4 := segment_trans c s u v 2 2 first second
  have vb : Prefix v.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len) (a.out.size+(k+1)) := by
    rw [vm]; simpa only [Size.bytes, Nat.add_assoc] using ub
  by_cases more : k+1 < len
  · have vp : Placed c.base v.mem :=
      placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp both.frame
    obtain ⟨t,count,cost,rest,tr,tb,tpc⟩ := byte_loop c a off len (k+1) v ho hh more hc vp
      (by simpa only [ite_eq_left more] using vpc) vr vb
    exact ⟨t,4+count,by omega,segment_trans c s v t 4 count both rest,tr,tb,tpc⟩
  · have eq : k+1 = len := by omega
    refine ⟨v,4,by omega,both,?_,?_,?_⟩
    · simpa only [eq] using vr
    · simpa only [eq] using vb
    · simpa only [ite_eq_right more] using vpc
termination_by len-k
 decreasing_by omega

-- [inferred] A full prefix at input equality still falls through to refusal.
-- The controller does not synthesize a final literal phase after a match.
theorem byte_test (c : Context) (a : Abstract.State) (off len k : Nat) (s : State)
    (ho : 0 < off) (hh : off ≤ a.out.size) (hk : k ≤ len)
    (hc : a.out.size+len ≤ c.args.cap) (hp : Placed c.base s.mem)
    (hpc : s.pc = pc c 225) (hr : CopyRegs c a off len k s)
    (hb : Prefix s.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len) (a.out.size+k)) :
    ∃ t count, count ≤ 2+4*(len-k) ∧ Segment c s t count ∧ CopyRegs c a off len len t ∧
      Prefix t.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len) (a.out.size+len) ∧
      t.pc = pc c 231 := by
  let v := execs [225,226] s
  have guard : s.x 10 ≤ s.x 2 ↔ len ≤ k := by
    have hlt := pointer_lt c.args.dst c.args.cap (a.out.size+k) (a.out.size+len)
      c.contract.dstNoWrap (by omega) hc
    rw [hr.output,hr.matchEnd, BitVec.le_def]
    have := c.contract.dstNoWrap
    unfold NoWrap at this
    rw [ptr_toNat _ _ (by omega),ptr_toNat _ _ (by omega)]
    omega
  have effect : v = {s with
      flags := (addWithCarry (s.x 2) (~~~s.x 10) true).2
      pc := pc c (if k < len then 227 else 231)} := by
    by_cases more : k < len <;>
      simp [-Lower.exec_add,v,execs, Machine.execWords,ops,State.readX,hpc,guard,
        show (len ≤ k ↔ ¬ k < len) from Nat.not_lt.symm,more,pc,ptr,BitVec.add_assoc]
    all_goals apply Eq.trans (condition_hs _ _)
    all_goals simp_all only [decide_eq_true_eq, decide_eq_false_iff_not]
    all_goals omega
  have chain : Chain c [225,226] s := by
    simp [-Lower.exec_add,Chain, Machine.WordsSafe, and_assoc,ops,State.readX,hpc,pc,ptr,BitVec.add_assoc,AccessSafe,accesses]
  have first := chain_segment c _ s hp chain
  have vr : CopyRegs c a off len k v := copyRegs_congr hr (by intros; rw [effect])
  have vm : v.mem = s.mem := by rw [effect]
  have vpc : v.pc = pc c (if k < len then 227 else 231) := by rw [effect]
  have vb : Prefix v.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len) (a.out.size+k) := by rw [vm]; exact hb
  by_cases more : k < len
  · have vp : Placed c.base v.mem := by rw [vm]; exact hp
    obtain ⟨t,count,cost,rest,tr,tb,tpc⟩ := byte_loop c a off len k v ho hh more hc vp
      (by simpa only [ite_eq_left more] using vpc) vr vb
    exact ⟨t,2+count,by omega,segment_trans c s v t 2 count first rest,tr,tb,tpc⟩
  · have eq : k = len := by omega
    exact ⟨v,2,by omega,first,by simpa only [eq] using vr,
      by simpa only [eq] using vb,by simpa only [ite_eq_right more] using vpc⟩

#print axioms byte_loop
#print axioms byte_test
end Lz4W.Paths.T
