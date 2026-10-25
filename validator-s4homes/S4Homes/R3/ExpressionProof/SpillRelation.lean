import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.SpillFrame

/-!
[observed] Adapted from `Simulation/Expressions/SpillRelation.lean`; S3 remains unchanged.
[inferred] Evaluation stores preserve the full source data relation, and
only their selected temporary's eight bytes can change.
-- @ref LLP 0002.003#34-producers — bridge actual spills to recursive expression state relations.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

theorem temporary_member (layout : FunctionFrame) (depth : Nat) (hd : depth < layout.temporaries.length) :
    layout.temporaries[depth]! ∈ layout.temporaries := by
  simpa only [List.getElem!_eq_getElem?_getD,List.getElem?_eq_getElem hd,Option.getD_some] using
    List.getElem_mem hd

theorem temporary_bound (p : Program) (candidate : AllocationCandidate) (ha : AllocationValid p candidate)
    (layout : FunctionFrame) (hl : layout ∈ candidate.frames) (depth : Nat) (hd : depth < layout.temporaries.length) :
    layout.offset+layout.temporaries[depth]!+8 ≤ p.entry.frameBytes := by
  apply allocation_slot_bound p candidate ha layout hl
  have hm := temporary_member layout depth hd
  simp only [FunctionFrame.slots,List.mem_append,hm,or_true,true_or]

theorem spill_memoryFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (hc : ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (depth : Nat) (hdepth : depth < ctx.frame.temporaries.length) :
    MemoryFrame p image a s (Word.execute
      (compactMemoryAt false .x 0 6 (ctx.frame.offset+ctx.frame.temporaries[depth]!)) s) := by
  obtain ⟨pc,hs⟩ := hd
  let off := ctx.frame.offset+ctx.frame.temporaries[depth]!
  have hbase : s.machine.x 6 = a.frames := hs.frameBase
  have hnowrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64 := hs.artifactEntry.frameNoWrap
  have hbound : off+8 ≤ p.entry.frameBytes :=
    temporary_bound p image.allocation h.allocation ctx.frame hc.2.2.2.2.1 depth hdepth
  have hout (r : Showcase.FragmentV1.Region) (hr : r ∈ entryRegions p a) (hrole : r.role ≠ .frames)
      (addr : Addr) (ha : r.Contains addr) :
      ∀ j, j < 8 → addr ≠ a.frames+BitVec.ofNat 64 off+BitVec.ofNat 64 j := by
    have hdisjoint := privateFrameRegion_disjoint hs.entryContract hr hrole
    intro j hj he
    have hn := congrArg BitVec.toNat he
    rw [BitVec.add_assoc,← BitVec.ofNat_add,Lower.add_toNat a.frames (off+j) (by omega)] at hn
    change a.frames.toNat+p.entry.frameBytes ≤ r.base.toNat ∨ r.base.toNat+r.bytes ≤ a.frames.toNat at hdisjoint
    change r.base.toNat ≤ addr.toNat ∧ addr.toNat < r.base.toNat+r.bytes at ha
    omega
  refine ⟨?_,?_,?_,?_⟩
  · intro layout hl offset ho j hj
    have hsep := temp_permanent_separate p image.allocation h.allocation a hs.artifactEntry.frameNoWrap
      ctx.frame layout hc.2.2.2.2.1 hl _ (temporary_member ctx.frame depth hdepth) offset ho
    apply compactStore_frame s 0 6 off _ (by decide) (by decide)
    rw [hbase]
    exact hsep j hj
  · intro j hj i hi
    have hcurrent := h.allocation.2.2.1 ctx.frame hc.2.2.2.2.1
    have hlo : 80 ≤ off := by dsimp only [off]; omega
    have hsep := separated_offsets a.frames p.entry.frameBytes (8*j) off hs.artifactEntry.frameNoWrap
      (by omega) hbound (Or.inl (by omega))
    apply compactStore_frame s 0 6 off _ (by decide) (by decide)
    rw [hbase]
    exact hsep i hi
  · intro r hr hrole addr ha
    exact (compactStore_frame s 0 6 off addr (by decide) (by decide) (by rw [hbase]; exact hout r hr hrole addr ha)).1
  · intro r hr hrole addr ha
    exact (compactStore_frame s 0 6 off addr (by decide) (by decide) (by rw [hbase]; exact hout r hr hrole addr ha)).2

theorem compactStore_sp (s : Arm64.State) (off : Nat) :
    (Lower.execList (compactMemoryAt false .x 0 6 off) s).sp = s.sp := by
  unfold compactMemoryAt
  split
  · change (Arm64.exec (.memory false .x (reg 0) (reg 6) (.offset (BitVec.ofNat 64 off))) s).sp = _
    rw [store_offset _ .x 0 6 _ (by decide)]
  · rw [Lower.execList_append]
    change (Arm64.exec (.memory false .x (reg 0) (reg 17) (.offset 0))
      (Lower.execList (compactAddress 17 6 off) s)).sp = _
    rw [store_offset _ .x 0 17 _ (by decide)]
    simp only [compactAddress,Lower.execList_append,Lower.execList_cons,Lower.execList_nil,
      Recipe.add_correct,write_reg_sp,compact_sp]

theorem compactStore_v (s : Arm64.State) (off : Nat) :
    (Lower.execList (compactMemoryAt false .x 0 6 off) s).v = s.v := by
  have write_v (s : Arm64.State) (r : Fin 31) (value : Addr) : (s.writeX (reg r) value).v = s.v := by
    simp [Arm64.State.writeX,reg_toNat]
  unfold compactMemoryAt
  split
  · change (Arm64.exec (.memory false .x (reg 0) (reg 6) (.offset (BitVec.ofNat 64 off))) s).v = _
    rw [store_offset _ .x 0 6 _ (by decide)]
  · rw [Lower.execList_append]
    change (Arm64.exec (.memory false .x (reg 0) (reg 17) (.offset 0))
      (Lower.execList (compactAddress 17 6 off) s)).v = _
    rw [store_offset _ .x 0 17 _ (by decide)]
    simp only [compactAddress,Lower.execList_append,Lower.execList_cons,Lower.execList_nil,
      Recipe.add_correct,write_v,compact_v]

theorem spill_dataRel (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (hc : ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (depth : Nat) (hdepth : depth < ctx.frame.temporaries.length) :
    DataRel p image a ir (Word.execute
      (compactMemoryAt false .x 0 6 (ctx.frame.offset+ctx.frame.temporaries[depth]!)) s) := by
  apply dataRel_memoryFrame p candidate image h a ir s _ hd
    (spill_memoryFrame p candidate image h a ir s ctx hc hd depth hdepth) (Word.execute_entry _ _)
  · rw [Word.execute_machine]; exact compactStore_sp _ _
  · rw [Word.execute_machine]; exact compactStore_v _ _
  · intro r _ _ _ h17
    rw [Word.execute_machine]
    exact compactMemoryAt_store_other _ .x _ _ _ _ (by decide) h17

#print axioms spill_dataRel
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
