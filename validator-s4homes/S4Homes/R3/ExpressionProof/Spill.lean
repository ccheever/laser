import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.SpillRelation
import Validator.Lower.FragmentV1.SlotValues

/-!
[observed] Adapted from `Simulation/Expressions/Spill.lean`; S3 remains unchanged.
[inferred] A saved left operand establishes the full parent evaluation frame
and a canonical initialized temporary for the following RHS and reload.
-- @ref LLP 0002.003#34-producers — compose actual temporary stores with recursive expression evaluation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

/-- The shared postcondition at a specified endpoint, with no existential path oracle. -/
def EvaluationPost (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (ctx : Certificate.Context) (depth finish : Nat) (value : Value) : Prop :=
  Word.Segment image s t ∧ t.machine.pc = a.imageBase+BitVec.ofNat 64 finish ∧
    t.machine.x 0 = valueBits value ∧ DataRel p image a ir t ∧ EvaluationFrame a ctx depth s t ∧
    ∀ k, k < depth → k < ctx.frame.temporaries.length →
      let addr := a.frames+BitVec.ofNat 64 (ctx.frame.offset+ctx.frame.temporaries[k]!)
      t.machine.mem.readLE addr 8 = s.machine.mem.readLE addr 8 ∧
      ∀ j, j < 8 → t.initialized (addr+BitVec.ofNat 64 j) = s.initialized (addr+BitVec.ofNat 64 j)

theorem temporary_separate (p : Program) (candidate : AllocationCandidate) (ha : AllocationValid p candidate)
    (a : EntryInput) (hw : a.frames.toNat+p.entry.frameBytes ≤ 2^64) (layout : FunctionFrame)
    (hl : layout ∈ candidate.frames) (k depth : Nat) (hk : k < layout.temporaries.length)
    (hd : depth < layout.temporaries.length) (hkd : k < depth) :
    Separate a.frames (layout.offset+layout.temporaries[k]!) (layout.offset+layout.temporaries[depth]!) := by
  let prefix_ := layout.homes.map (·.offset) ++
    layout.descriptors.flatMap (fun d => [d.baseOffset,d.lengthOffset]) ++ layout.results
  have hfull : (prefix_ ++ layout.temporaries ++ [layout.savedLink]).Pairwise
      (fun a b => a+8 ≤ b ∨ b+8 ≤ a) := (ha.2.2.1 layout hl).2.2.2.2.2.2.1
  have hp := (List.pairwise_append.mp (List.pairwise_append.mp hfull).1).2.1
  have hrel := hp.rel_getElem_of_lt hk hd hkd
  have hrel' : layout.temporaries[k]!+8 ≤ layout.temporaries[depth]! ∨
      layout.temporaries[depth]!+8 ≤ layout.temporaries[k]! := by
    simpa only [List.getElem!_eq_getElem?_getD,List.getElem?_eq_getElem hk,
      List.getElem?_eq_getElem hd,Option.getD_some] using hrel
  apply separated_offsets a.frames p.entry.frameBytes _ _ hw
    (temporary_bound p candidate ha layout hl k hk) (temporary_bound p candidate ha layout hl depth hd)
  omega

theorem spill_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (depth start finish : Nat) (value : Value)
    (hc : ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (hdepth : depth < ctx.frame.temporaries.length)
    (hs : ActionSlice image (FragmentV1Alloc.slot false 0 ctx.frame ctx.frame.temporaries[depth]!) start finish)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) (hv : s.machine.x 0 = valueBits value) :
    ∃ t, EvaluationPost p image a ir s t ctx depth finish value ∧
      SlotInitialized t (a.frames+BitVec.ofNat 64 (ctx.frame.offset+ctx.frame.temporaries[depth]!)) ∧
      t.machine.mem.readLE (a.frames+BitVec.ofNat 64 (ctx.frame.offset+ctx.frame.temporaries[depth]!)) 8 = valueBits value := by
  let off := ctx.frame.offset+ctx.frame.temporaries[depth]!
  let code := compactMemoryAt false .x 0 6 off
  have haction : ActionCode (FragmentV1Alloc.slot false 0 ctx.frame ctx.frame.temporaries[depth]!) code :=
    action_memoryAt false .x 0 6 off
  obtain ⟨hfinish,halign,_,hslice⟩ := ActionSlice.code image _ start finish code haction hs
  obtain ⟨pc,hdata⟩ := hd
  have hbase : s.machine.x 6 = a.frames := hdata.frameBase
  have hbound : off+8 ≤ p.entry.frameBytes := temporary_bound p image.allocation h.allocation ctx.frame
    hc.2.2.2.2.1 depth hdepth
  have hlinear : linear code = true := by
    unfold code compactMemoryAt
    split
    · rfl
    · simp only [compactAddress,linear_append,compactConstant_linear]; rfl
  let t := Word.execute code s
  have hinit : SlotInitialized t (a.frames+BitVec.ofNat 64 off) := by
    have hh := compactMemoryAt_initializes s 0 6 off (by decide)
    simpa only [hbase] using hh
  refine ⟨t,⟨⟨code,rfl,?_,?_⟩,?_,?_,?_,?_,?_⟩,hinit,?_⟩
  · exact located_slice image a s start code hlinear hslice halign hdata.snapshot.1 hpc
  · apply compactSlot_safe p a s 0 off false hbase ?_ hdata.artifactEntry.frameNoWrap hbound (by simp)
    rw [show s.entry.regions = entryRegions p a from hdata.snapshot.2]
    exact privateFrameRegion_mem p a
  · rw [Word.execute_machine,linear_pc _ _ hlinear,hpc,hfinish,BitVec.ofNat_add,BitVec.add_assoc]
  · rw [Word.execute_machine,compactMemoryAt_store_other _ .x 0 6 0 off (by decide) (by decide)]
    exact hv
  · exact spill_dataRel p candidate image h a ir s ctx hc ⟨pc,hdata⟩ depth hdepth
  · intro addr hout
    apply compactStore_frame s 0 6 off addr (by decide) (by decide)
    rw [hbase]
    exact hout depth (by omega) hdepth
  · intro k hk hkl
    have hsep := temporary_separate p image.allocation h.allocation a hdata.artifactEntry.frameNoWrap
      ctx.frame hc.2.2.2.2.1 k depth hkl hdepth hk
    have hbytes : SameBytes s t (a.frames+BitVec.ofNat 64 (ctx.frame.offset+ctx.frame.temporaries[k]!)) := by
      intro j hj
      apply compactStore_frame s 0 6 off _ (by decide) (by decide)
      rw [hbase]
      exact hsep j hj
    exact ⟨hbytes.read s t _,fun j hj => (hbytes j hj).2⟩
  · rw [Word.execute_machine,compactMemoryAt_store _ .x 0 6 off (by decide) (by decide) (by decide),hbase]
    change (s.machine.mem.writeLE (a.frames+BitVec.ofNat 64 off) 8 (s.machine.x 0)).readLE
      (a.frames+BitVec.ofNat 64 off) 8 = valueBits value
    rw [readLE_writeLE _ _ 8 _ (by decide),hv]

#print axioms spill_correct
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
