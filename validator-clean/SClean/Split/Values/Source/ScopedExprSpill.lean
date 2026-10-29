/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprSpill.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprResult
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.SpillRelation
import Validator.Lower.FragmentV1.SlotValues

import S4Homes.R3.ExpressionProof.Spill
/-!
[inferred] Strengthen the existing expression proof with public scope,
retaining its source values and complete home relation.
[inferred] A saved left S4Homes.Recipe.ExpressionProof.operand establishes the full parent evaluation frame
and a canonical initialized temporary for the following RHS and reload.
-- @ref LLP 0002.003#34-producers — compose actual temporary stores with recursive S4Homes.Recipe.ExpressionProof.expression evaluation.
-/
namespace SClean.Split.Values.Source.ScopedExpr
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.R3.ExpressionProof
open S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1Machine Validator.Lower.FragmentV1.Recipe
open Validator.Lower.FragmentV1.Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem spill_correct (frame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (depth start finish : Nat) (value : Value)
    (hc : S4Homes.Recipe.ExpressionProof.ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (small : p.entry.frameBytes ≤ 32768)
    (hdepth : depth < ctx.frame.temporaries.length)
    (hs : ActionSlice image (FragmentV1Alloc.slot false 0 ctx.frame ctx.frame.temporaries[depth]!) start finish)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) (hv : s.machine.x 0 = valueBits value) :
    ∃ t, EvaluationPost frame codeBase p image a ir s t ctx depth finish value ∧
      SlotInitialized t (a.frames+BitVec.ofNat 64 (ctx.frame.offset+ctx.frame.temporaries[depth]!)) ∧
      t.machine.mem.readLE (a.frames+BitVec.ofNat 64 (ctx.frame.offset+ctx.frame.temporaries[depth]!)) 8 = valueBits value := by
  let off := ctx.frame.offset+ctx.frame.temporaries[depth]!
  let code := compactMemoryAt false .x 0 6 off
  have haction : R3.ActionCode (FragmentV1Alloc.slot false 0 ctx.frame ctx.frame.temporaries[depth]!) code :=
    R3.action_memoryAt false .x 0 6 off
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
  refine ⟨t,⟨⟨code,rfl,?_,?_,?_⟩,?_,?_,?_,?_,?_⟩,hinit,?_⟩
  · exact located_slice image a s start code hlinear hslice halign hdata.snapshot.1 hpc
  · apply compactSlot_safe p a s 0 off false hbase ?_ hdata.artifactEntry.frameNoWrap hbound (by simp)
    rw [show s.entry.regions = entryRegions p a from hdata.snapshot.2]
    exact privateFrameRegion_mem p a
  · have bounds := FreeRecipes.allocated_temporary p image.allocation h.allocation small ctx.frame hc.2.2.2.2.1 depth hdepth
    exact EntryScope.free_path frame codeBase code s (FreeRecipes.frame false 0 off bounds.1 bounds.2)
  · rw [Word.execute_machine,linear_pc _ _ hlinear,hpc,hfinish,BitVec.ofNat_add,BitVec.add_assoc]
  · rw [Word.execute_machine,compactMemoryAt_store_other _ .x 0 6 0 off (by decide) (by decide)]
    exact hv
  · exact S4Homes.Recipe.ExpressionProof.spill_dataRel p candidate image h a ir s ctx hc ⟨pc,hdata⟩ depth hdepth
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
end SClean.Split.Values.Source.ScopedExpr
