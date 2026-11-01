import Lz4W.Paths.TSetup

/-! [inferred] Exact copies and the input-end test rejoin frozen cuts.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — each completed match returns to token or refusal.
-/
namespace Lz4W.Paths.T
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

theorem exact_copy (c : Context) (a : Abstract.State) (off len : Nat) (s : State)
    (ho : 0 < off) (hh : off ≤ a.out.size) (hc : a.out.size+len ≤ c.args.cap)
    (hlim : c.args.cap ≤ Lz4Spec.maxBytes)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 205) (hr : CopyRegs c a off len 0 s)
    (hb : Prefix s.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len) a.out.size) :
    ∃ t count, count ≤ 12+5*len ∧ Segment c s t count ∧ CopyRegs c a off len len t ∧
      bytes t.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len).size =
        a.out ++ Lz4Spec.matchBytes a.out off len ∧ t.pc = pc c 231 := by
  obtain ⟨v,k1,n1,lower1,upper1,cost1,first,vr,vb,vpc⟩ :=
    chunks c a off len 0 true s ho hh (by omega) hc hlim hp hpc hr hb
  have vp : Placed c.base v.mem :=
    placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp first.frame
  obtain ⟨u,k2,n2,lower2,upper2,cost2,second,ur,ub,upc⟩ :=
    chunks c a off len k1 false v ho hh upper1 hc hlim vp vpc vr vb
  have up : Placed c.base u.mem :=
    placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint vp second.frame
  obtain ⟨t,n3,cost3,third,tr,tb,tpc⟩ :=
    byte_test c a off len k2 u ho hh upper2 hc up upc ur ub
  refine ⟨t,n1+n2+n3,by omega,
    segment_trans c s u t (n1+n2) n3 (segment_trans c s v u n1 n2 first second) third,tr,?_,tpc⟩
  apply bytes_of_prefix
  simpa only [ByteArray.size_append,Lz4Spec.matchBytes_size] using tb

theorem departure (c : Context) (a : Abstract.State) (off len : Nat) (s : State)
    (hpos : a.pos ≤ c.args.n) (hr : CopyRegs c a off len len s)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 231) :
    ∃ t, Segment c s t 3 ∧ CopyRegs c a off len len t ∧ t.mem = s.mem ∧
      t.pc = pc c (if a.pos < c.args.n then 19 else 234) := by
  have guard : s.x 0 < s.x 1 ↔ a.pos < c.args.n := by
    rw [hr.input,hr.inputEnd,pointer_lt c.args.src c.args.n _ _ c.contract.srcNoWrap hpos (by omega)]
  let t := execs [231,232,233] s
  have chain : Chain c [231,232,233] s := by
    simp [-Lower.exec_add,-Lower.exec_logical,Chain, Machine.WordsSafe, and_assoc,ops,State.readX,State.writeX,hpc,
      AccessSafe,accesses,pc,ptr,BitVec.add_assoc]
  have loc : t.pc = pc c (if a.pos < c.args.n then 19 else 234) := by
    by_cases more : a.pos < c.args.n <;>
      simp [-Lower.exec_add,-Lower.exec_logical,t,execs, Machine.execWords,ops,State.readX,State.writeX,hpc,
        guard,more,pc,ptr,BitVec.add_assoc]
  have mem : t.mem = s.mem := by simp [-Lower.exec_add,-Lower.exec_logical,t,execs, Machine.execWords,ops,State.writeX]
  refine ⟨t,chain_segment c _ s hp chain,?_,mem,loc⟩
  rcases hr with ⟨h0,h1,h2,h3,h4,h5,h8,h9,h10,h16,h17⟩
  constructor
  all_goals simp [-Lower.exec_add,-Lower.exec_logical,t,execs, Machine.execWords,ops,State.readX,State.writeX,
    h0,h1,h2,h3,h4,h5,h8,h9,h10,h16,h17]
  all_goals intro bad; cases bad

#print axioms exact_copy
#print axioms departure
end Lz4W.Paths.T
