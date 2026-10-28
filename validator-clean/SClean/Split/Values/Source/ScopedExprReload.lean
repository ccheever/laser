/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprReload.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprResult
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.BinaryResult
import S4Homes.Recipe.ExpressionProof.Spill
import S4Homes.R3.ExpressionProof.ControlSlices

/-!
[inferred] Strengthen the existing expression proof with public scope,
retaining its source values and complete home relation.
[inferred] Restore the saved LHS after copying the RHS to x1, then execute
its proved pure operator suffix. Earlier slots and all source data survive.
-- @ref LLP 0002.003#34-producers — compose binary S4Homes.Recipe.ExpressionProof.operand restoration with exact scalar recipes.
-/
namespace SClean.Split.Values.Source.ScopedExpr
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.R3.ExpressionProof
open S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1Machine FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Validator.Lower.FragmentV1.Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem reload_correct (frame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : S4Homes.Recipe.ExpressionProof.Context) (depth start finish : Nat) (off : Nat) (left right value : Value)
    (suffix : Build Unit) (tail : List Arm64.Instr)
    (hd : DataRel p image a ir s)
    (hs : ActionSlice image (do FragmentV1Alloc.move 1 0; FragmentV1Alloc.slot true 0 ctx.frame off; suffix) start finish)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start)
    (hbound : ctx.frame.offset+off+8 ≤ p.entry.frameBytes)
    (aligned : (ctx.frame.offset+off)%8 = 0) (small : p.entry.frameBytes ≤ 32768)
    (hi : SlotInitialized s (a.frames+BitVec.ofNat 64 (ctx.frame.offset+off)))
    (hleft : s.machine.mem.readLE (a.frames+BitVec.ofNat 64 (ctx.frame.offset+off)) 8 = valueBits left)
    (hright : s.machine.x 0 = valueBits right)
    (ha : R3.ActionCode suffix tail) (hp : PureCode tail)
    (hvalue : ∀ state : Arm64.State, state.x 0 = valueBits left → state.x 1 = valueBits right →
      (Lower.execList tail state).x 0 = valueBits value) : Result frame codeBase p image a ir s ctx depth finish value := by
  let offset := ctx.frame.offset+off
  let load := compactMemoryAt true .x 0 6 offset
  let code := [Recipe.move 1 0] ++ load ++ tail
  have haction : R3.ActionCode (do FragmentV1Alloc.move 1 0; FragmentV1Alloc.slot true 0 ctx.frame off; suffix) code := by
    have hh := R3.action_sequence _ _ _ _ (R3.action_move 1 0)
      (R3.action_sequence _ _ _ _ (R3.action_memoryAt true .x 0 6 offset) ha)
    change R3.ActionCode (do
      FragmentV1Alloc.move (reg 1) (reg 0)
      FragmentV1Alloc.memoryAt true .x (reg 0) (reg 6) offset
      suffix) (([Recipe.move 1 0] ++ compactMemoryAt true .x 0 6 offset) ++ tail)
    simpa only [List.append_assoc] using hh
  obtain ⟨hfinish,halign,_,hslice⟩ := ActionSlice.code image _ start finish code haction hs
  have hlinear : linear code = true := by simp only [code,load,linear_append,compactLoad_linear,hp.linear]; rfl
  obtain ⟨pc,hdata⟩ := hd
  have hbase : s.machine.x 6 = a.frames := hdata.frameBase
  let moved := Word.execute [Recipe.move 1 0] s
  have hmoved : moved.initialized = s.initialized := by
    apply execute_initialized_of_noStores
    intro i hi state
    have he := List.mem_singleton.mp hi
    subst i
    rfl
  have hmbase : moved.machine.x 6 = a.frames := by
    change (Arm64.exec (Recipe.move 1 0) s.machine).x 6 = _
    rw [move_correct,write_reg_other _ 1 6 _ (by decide)]
    exact hbase
  have hsafe : Word.Safe code s := by
    apply (Word.safe_append _ _ s).mpr
    refine ⟨?_,Word.safe_of_no_access tail _ hp.access⟩
    apply (Word.safe_append _ _ s).mpr
    refine ⟨by simp [Word.Safe,Recipe.move,Lower.accesses],?_⟩
    apply compactSlot_safe p a moved 0 offset true hmbase ?_ hdata.artifactEntry.frameNoWrap hbound
      (fun _ => by simpa only [SlotInitialized,hmoved] using hi)
    rw [show moved.entry.regions = entryRegions p a from hdata.snapshot.2]
    exact privateFrameRegion_mem p a
  have hnoStores : ∀ i ∈ code, ∀ state, Arm64.Conformance.stores i state = [] := by
    intro i hi state
    rcases List.mem_append.mp hi with hi | hi
    · rcases List.mem_append.mp hi with hi | hi
      · have he := List.mem_singleton.mp hi; subst i; rfl
      · exact compactLoad_noStores _ _ _ _ i hi state
    · apply List.eq_nil_iff_forall_not_mem.mpr
      intro pair hm
      have hh := Word.store_access i state pair.1 pair.2 hm
      rw [hp.access i hi state] at hh
      cases hh
  let prepared := Lower.execList load (Arm64.exec (Recipe.move 1 0) s.machine)
  have hprepared0 : prepared.x 0 = valueBits left := by
    rw [compactMemoryAt_load _ .x 0 6 offset (by decide) (by decide)]
    rw [move_correct,write_reg_other _ 1 6 _ (by decide),hbase]
    change (s.machine.mem.readLE (a.frames+BitVec.ofNat 64 offset) 8).setWidth 64 = _
    rw [BitVec.setWidth_eq]
    exact hleft
  have hprepared1 : prepared.x 1 = valueBits right := by
    rw [compactMemoryAt_load_other _ .x 0 6 1 offset (by decide) (by decide) (by decide),move_correct,
      write_reg_same]
    exact hright
  apply result_readOnly frame codeBase p image a ir s ctx depth finish value code h.allocation ⟨pc,hdata⟩
  · apply (PublicSegments.append frame codeBase _ _ s).mpr
    refine ⟨?_,FreeRecipes.no_access frame codeBase tail _ hp.access⟩
    apply (PublicSegments.append frame codeBase _ _ s).mpr
    exact ⟨EntryScope.free_path frame codeBase _ s (FreeRecipes.move 1 0),
      EntryScope.free_path frame codeBase _ _ (FreeRecipes.frame true 0 offset aligned (by dsimp [offset]; omega))⟩
  · exact located_slice image a s start code hlinear hslice halign hdata.snapshot.1 hpc
  · exact hsafe
  · rw [Word.execute_machine,linear_pc _ _ hlinear,hpc,hfinish,BitVec.ofNat_add,BitVec.add_assoc]
  · rw [Word.execute_machine]
    rw [show code = ([Recipe.move 1 0] ++ load) ++ tail from rfl,Lower.execList_append,Lower.execList_append]
    change (Lower.execList tail prepared).x 0 = _
    exact hvalue prepared hprepared0 hprepared1
  · rw [Word.execute_machine]
    simp only [code,load,Lower.execList_append,hp.mem,compactMemoryAt_load_mem _ .x 0 6 offset (by decide),
      Lower.execList_cons,Lower.execList_nil,move_correct,write_reg_mem]
  · exact execute_initialized_of_noStores code s hnoStores
  · rw [Word.execute_machine]
    simp only [code,load,Lower.execList_append,hp.sp,compactLoad_sp _ .x 0 6 offset (by decide),
      Lower.execList_cons,Lower.execList_nil,move_correct,write_reg_sp]
  · rw [Word.execute_machine]
    have write_v (s : Arm64.State) (r : Fin 31) (v : Addr) : (s.writeX (reg r) v).v = s.v := by
      simp [Arm64.State.writeX,reg_toNat]
    simp only [code,load,Lower.execList_append,hp.v,compactLoad_v _ .x 0 6 offset (by decide),
      Lower.execList_cons,Lower.execList_nil,move_correct,write_v]
  · intro r h0 h1 _ h17
    rw [Word.execute_machine]
    simp only [code,load,Lower.execList_append,hp.other _ r h0 h1,
      compactMemoryAt_load_other _ .x 0 6 r offset (by decide) h0 h17,
      Lower.execList_cons,Lower.execList_nil,move_correct,write_reg_other _ 1 r _ h1]

#print axioms reload_correct
end SClean.Split.Values.Source.ScopedExpr
