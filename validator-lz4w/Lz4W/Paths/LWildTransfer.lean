import Lz4W.Paths.LState

/-! [inferred] The literal wild32 loop performs both loads before its stores.
Source/destination disjointness justifies comparing its memory to two exact
transfers; this argument is specific to literals.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — literal wild32.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 800000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def wild32 (s : State) : State := execute [77,78,79,80] s

theorem wild32_mem (s : State) :
    (wild32 s).mem =
      (s.mem.writeLE (s.x 2) 16 (s.mem.readLE (s.x 0) 16)).writeLE
        (ptr (s.x 2) 16) 16 (s.mem.readLE (ptr (s.x 0) 16) 16) := by rfl

@[simp] theorem wild32_pc (s : State) : (wild32 s).pc = s.pc+16 := by
  simp [wild32,execute, Machine.execWords,BitVec.add_assoc]

@[simp] theorem wild32_x0 (s : State) : (wild32 s).x 0 = ptr (s.x 0) 32 := by
  simp [wild32,execute, Machine.execWords,execMemory,address,writeback,State.readX,State.writeX,State.writeV,
    ptr,BitVec.add_assoc]

@[simp] theorem wild32_x2 (s : State) : (wild32 s).x 2 = ptr (s.x 2) 32 := by
  simp [wild32,execute, Machine.execWords,execMemory,address,writeback,State.readX,State.writeX,State.writeV,
    ptr,BitVec.add_assoc]

theorem wild32_other (s : State) (r : Fin 31) (h0 : r.val ≠ 0) (h2 : r.val ≠ 2) :
    (wild32 s).x r = s.x r := by
  have hr0 : r ≠ 0 := by intro he; exact h0 (congrArg Fin.val he)
  have hr2 : r ≠ 2 := by intro he; exact h2 (congrArg Fin.val he)
  simp [wild32,execute, Machine.execWords,execMemory,address,writeback,State.readX,State.writeX,State.writeV,
    h0,h2,hr0,hr2]

theorem wild32_segment (c : Context) (a : Abstract.State) (original s : State)
    (copied : Nat) (h : LiteralState c a original s copied)
    (hpc : s.pc = pc c 77) (hin : a.pos+copied+32 ≤ c.args.n)
    (hout : a.out.size+copied+32 ≤ c.args.cap) : Segment c s (wild32 s) 4 := by
  let i0 : Instr := .memory true .q 0 0 (.post 16)
  let i1 : Instr := .memory true .q 1 0 (.post 16)
  let i2 : Instr := .memory false .q 0 2 (.post 16)
  let i3 : Instr := .memory false .q 1 2 (.post 16)
  let u := exec i0 s
  let v := exec i1 u
  let w := exec i2 v
  have ha0 : AccessSafe c.args i0 s := by
    apply access_load_source _ _ _ _ _ _ (a.pos+copied)
    · simpa [i0,address,State.readX] using h.x0
    · exact c.contract.srcNoWrap
    · change a.pos+copied+16 ≤ c.args.n; omega
  have hs0 := segment_step_at c s h.image 77 i0 (by simpa [i0] using word_at 77 (by decide)) hpc ha0
  have upc : u.pc = pc c 78 := by change s.pc+4 = _; simp [hpc,pc,ptr,BitVec.add_assoc]
  have ui := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint h.image hs0.frame
  have ha1 : AccessSafe c.args i1 u := by
    apply access_load_source _ _ _ _ _ _ (a.pos+copied+16)
    · simp [i1,u,i0,address,execMemory,writeback,State.readX,State.writeX,State.writeV,
        h.x0,ptr,BitVec.add_assoc,BitVec.ofNat_add]
    · exact c.contract.srcNoWrap
    · change a.pos+copied+16+16 ≤ c.args.n; omega
  have hs1 := segment_step_at c u ui 78 i1 (by simpa [i1] using word_at 78 (by decide)) upc ha1
  have vpc : v.pc = pc c 79 := by change u.pc+4 = _; simp [upc,pc,ptr,BitVec.add_assoc]
  have vi := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint ui hs1.frame
  have ha2 : AccessSafe c.args i2 v := by
    apply access_memory_dst _ _ _ _ _ _ _ (a.out.size+copied)
    · simpa [i2,v,i1,u,i0,address,execMemory,writeback,State.readX,State.writeX,State.writeV] using h.x2
    · exact c.contract.dstNoWrap
    · change a.out.size+copied+16 ≤ c.args.cap; omega
  have hs2 := segment_step_at c v vi 79 i2 (by simpa [i2] using word_at 79 (by decide)) vpc ha2
  have wpc : w.pc = pc c 80 := by change v.pc+4 = _; simp [vpc,pc,ptr,BitVec.add_assoc]
  have wi := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint vi hs2.frame
  have ha3 : AccessSafe c.args i3 w := by
    apply access_memory_dst _ _ _ _ _ _ _ (a.out.size+copied+16)
    · simp [i3,w,i2,v,i1,u,i0,address,execMemory,writeback,State.readX,State.writeX,State.writeV,
        h.x2,ptr,BitVec.add_assoc,BitVec.ofNat_add]
    · exact c.contract.dstNoWrap
    · change a.out.size+copied+16+16 ≤ c.args.cap; omega
  have hs3 := segment_step_at c w wi 80 i3 (by simpa [i3] using word_at 80 (by decide)) wpc ha3
  exact segment_trans c s w _ 3 1
    (segment_trans c s v w 2 1 (segment_trans c s u v 1 1 hs0 hs1) hs2) hs3

theorem literalState_wild32 (c : Context) (a : Abstract.State) (original s : State)
    (copied : Nat) (h : LiteralState c a original s copied)
    (hpc : s.pc = pc c 77) (hin : a.pos+copied+32 ≤ c.args.n)
    (hout : a.out.size+copied+32 ≤ c.args.cap) :
    LiteralState c a original (wild32 s) (copied+32) := by
  have hq1 := h.transfer .q (by change a.pos+copied+16 ≤ c.args.n; omega)
    (by change a.out.size+copied+16 ≤ c.args.cap; omega)
  have hq2 := hq1.transfer .q (by change a.pos+(copied+16)+16 ≤ c.args.n; omega)
    (by change a.out.size+(copied+16)+16 ≤ c.args.cap; omega)
  have hr : (literalTransfer .q s).mem.readLE (ptr (s.x 0) 16) 16 =
      s.mem.readLE (ptr (s.x 0) 16) 16 := by
    apply Lower.readLE_congr
    intro i hi
    change (literalTransfer .q s).mem (ptr (ptr (s.x 0) 16) i) = _
    rw [h.x0,ptr_ptr,ptr_ptr]
    have hsrc := contains_ptr _ _ (a.pos+copied+16+i) c.contract.srcNoWrap (by omega)
    have hnot := c.contract.dataDisjoint _ hsrc
    simpa only [ptr,BitVec.ofNat_add,BitVec.add_assoc,Nat.add_assoc] using
      (hq1.frame _ hnot).trans (h.frame _ hnot).symm
  have hr' := hr
  rw [literalTransfer_mem] at hr'
  simp only [Size.bytes] at hr'
  have he : (wild32 s).mem = (literalTransfer .q (literalTransfer .q s)).mem := by
    rw [wild32_mem,literalTransfer_mem,literalTransfer_mem]
    simp only [literalTransfer_x0,literalTransfer_x2,Size.bytes,hr']
  have hs := wild32_segment c a original s copied h hpc hin hout
  refine ⟨frame_trans h.frame hs.frame,?_,?_,?_,?_⟩
  · rw [he]
    simpa only [Size.bytes,show copied+16+16 = copied+32 by omega] using hq2.memory
  · simp [h.x0,Nat.add_assoc]
  · simp [h.x2,Nat.add_assoc]
  · apply literalStable_trans h.stable
    intro r hr'
    apply wild32_other
    all_goals simp only [List.mem_cons,List.not_mem_nil,or_false] at hr'; omega

end Lz4W.Paths.L
