import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Entry
import S4Homes.Recipe.Data.Continuation
import Validator.Lower.FragmentV1.Simulation.Statements.MemorySource
import S4Homes.Recipe.Data.StoreShape
import S4Homes.Recipe.Data.Load

/-!
[observed] Syntax port of `S4Homes/R3/Data/Store.lean` to the atomic recipe builder.

[inferred] Store simulation composes both actual recipeExpression slices with
the protected depth-zero address, public write, access log and full tail.
-- @ref LLP 0002.003#34-producers — close the scalar store row from Static and ExpressionCorrect alone.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Simulation.Statements (bind_ok load_allowed store_allowed)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem store_step {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) (homes : HomeLaws) (expressions : ExpressionCorrect atomicWide p image)
    {a : EntryInput} {ir next : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (name : Name) (index : Expr) (field : Name) (expr : Expr) (check : Check)
    (rest : List Task) (todo : ir.todo = .stmt (.store name index field expr check)::rest)
    (stepped : step p ir = .next next) (safe : SafeTransition p a ir.state next.state) :
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t := by
  obtain ⟨buffer, sourceField, addr, value, access, valueEval, typed, nextEq, allowed⟩ :=
    store_allowed p a ir next rest name index field expr check (by simpa only [← todo] using stepped) safe
  obtain ⟨stream, ctx, path, exits, continuation, fresh, output, before, after,
    context, run, items, included, pc, source⟩ := statement_entry static related (.store name index field expr check) rest todo
  obtain ⟨exprOutput, layout, fld, addressFresh, addressOutput, valueFresh, valueOutput,
    exprRun, fieldSelected, addressRun, valueRun, scalar, shape⟩ := store_shape run
  have data : DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  have nonprivate : name ≠ p.entry.frameArea := by
    simpa only [context.2.1] using bufferPart_nonprivate ctx name
      (fieldAddress_runs_base ctx name layout fld ⟨{fresh := addressFresh}, (), addressOutput, addressRun⟩)
  obtain ⟨sameField, width, bits, bufferLookup, evaluated, sourceAddress⟩ :=
    fieldLayout_source static ctx context data name field index true buffer sourceField addr nonprivate access layout fld fieldSelected
  subst sourceField
  let exprBefore := before++[.label (labelAt fresh)]
  let addressBefore := exprBefore++exprOutput.items.reverse
  let saveBefore := addressBefore++addressOutput.items.reverse
  let saveCode := compactMemoryAt false .x 0 6 (tempOffset ctx)
  let valueBefore := saveBefore++saveCode.map Encode.Item.instruction
  let reloadBefore := valueBefore++valueOutput.items.reverse
  let reloadCode := compactMemoryAt true .x 1 6 (tempOffset ctx)
  let storeBefore := reloadBefore++reloadCode.map Encode.Item.instruction
  let endBefore := storeBefore++(fieldStore fld.ty).map Encode.Item.instruction
  have names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name) := by
    rw [context.2.1]; exact static.placement.1.2.2.2.2.2.1
  have exprItems : stream.symbolic.items = exprBefore++exprOutput.items.reverse++
      (addressOutput.items.reverse++saveCode.map Encode.Item.instruction++valueOutput.items.reverse++
        (reloadCode++fieldStore fld.ty).map Encode.Item.instruction++[.label (labelAt (fresh+1))]++after) := by
    simp only [exprBefore, saveCode, reloadCode, items, shape, List.map_append, List.append_assoc, List.cons_append, List.nil_append]
  have exprSlice := expressionSlice_of_certificate static stream ctx 0 index (fresh+2) exprOutput exprBefore _ exprRun exprItems names
  have exprStart : itemBytes exprBefore = itemBytes before := by simp [exprBefore, itemBytes_append, itemBytes]
  obtain ⟨atIndex, exprSegment, exprPC, indexValue, indexData, _, _⟩ :=
    expressions a ir s ctx 0 index _ _ (.bits width bits) context data exprSlice (by simpa only [exprStart] using pc) evaluated
  have addressItems : stream.symbolic.items = addressBefore++addressOutput.items.reverse++
      (saveCode.map Encode.Item.instruction++valueOutput.items.reverse++(reloadCode++fieldStore fld.ty).map Encode.Item.instruction++[.label (labelAt (fresh+1))]++after) := by
    simpa only [addressBefore, List.append_assoc] using exprItems
  obtain ⟨_, atAddress, addressSegment, addressData, computedAddress, addressPC, _, _⟩ :=
    address_segment static stream ctx context indexData name buffer bufferLookup layout fld addressFresh addressOutput addressRun
      addressBefore _ addressItems (by simpa only [addressBefore, itemBytes_append] using exprPC)
  have addressValue : atAddress.machine.x 0 = addr := by rw [computedAddress, indexValue]; exact sourceAddress.symm
  have saveItems : stream.symbolic.items = saveBefore++saveCode.map Encode.Item.instruction++
      (valueOutput.items.reverse++(reloadCode++fieldStore fld.ty).map Encode.Item.instruction++[.label (labelAt (fresh+1))]++after) := by
    simpa only [saveBefore, List.append_assoc] using addressItems
  have saveSlice := codeSlice_of_stream static stream saveBefore _ saveCode saveItems
  obtain ⟨saved, saveSegment, savedData, savedPC, savedInit, savedAddress⟩ := save_address static ctx context addressData
    (itemBytes saveBefore) saveSlice (by simpa only [saveBefore, itemBytes_append] using addressPC)
  have savedValue : saved.machine.mem.readLE (a.frames+BitVec.ofNat 64 (tempOffset ctx)) 8 = addr := savedAddress.trans addressValue
  have valueItems : stream.symbolic.items = valueBefore++valueOutput.items.reverse++
      ((reloadCode++fieldStore fld.ty).map Encode.Item.instruction++[.label (labelAt (fresh+1))]++after) := by
    simpa only [valueBefore, List.append_assoc] using saveItems
  have valueSlice := expressionSlice_of_certificate static stream ctx 1 expr valueFresh valueOutput valueBefore _ valueRun valueItems names
  obtain ⟨evaluatedValue, valueSegment, valuePC, resultValue, valueData, valueFrame, _⟩ :=
    expressions a ir saved ctx 1 expr _ _ value context savedData valueSlice
      (by simpa only [valueBefore, itemBytes_append, itemBytes_instructions] using savedPC) valueEval
  have addressFrame := evaluation_preserves_address static ctx context savedData valueFrame
  have stillInitialized := Simulation.Frames.slotSame_initialized saved evaluatedValue _ addressFrame savedInit
  have stillAddress := addressFrame.1.trans savedValue
  have reloadItems : stream.symbolic.items = reloadBefore++reloadCode.map Encode.Item.instruction++
      ((fieldStore fld.ty).map Encode.Item.instruction++[.label (labelAt (fresh+1))]++after) := by
    simpa only [reloadBefore, List.map_append, List.append_assoc] using valueItems
  have reloadSlice := codeSlice_of_stream static stream reloadBefore _ reloadCode reloadItems
  obtain ⟨reloaded, reloadSegment, reloadedData, reloadPC, reloadedAddress, reloadedValue⟩ :=
    reload_address static ctx context valueData stillInitialized (itemBytes reloadBefore) reloadSlice
      (by simpa only [reloadBefore, itemBytes_append] using valuePC)
  have storeItems : stream.symbolic.items = storeBefore++(fieldStore fld.ty).map Encode.Item.instruction++
      ([.label (labelAt (fresh+1))]++after) := by
    simpa only [storeBefore, List.append_assoc] using reloadItems
  have storeSlice := codeSlice_of_stream static stream storeBefore _ _ storeItems
  obtain ⟨stored, storeSegment, storedData, storedPC⟩ := fieldStore_segment static reloadedData fld.ty scalar addr
    buffer.region buffer.role check.site value typed allowed
    (buffer_nonprivate reloadedData name buffer bufferLookup nonprivate) (reloadedAddress.trans stillAddress)
    (reloadedValue.trans resultValue) (itemBytes storeBefore) storeSlice
    (by simpa only [storeBefore, itemBytes_append, itemBytes_instructions] using reloadPC)
  have endItems : stream.symbolic.items = endBefore++ .label (labelAt (fresh+1))::after := by
    simpa only [endBefore, List.append_assoc, List.singleton_append] using storeItems
  obtain ⟨node, member, function, point, nodeEnd, source⟩ := end_node stream ctx context path exits continuation
    (.store name index field expr check) fresh output (.store ..) run included source endBefore after endItems
  have endPC : stored.machine.pc = a.imageBase+BitVec.ofNat 64 (node.code.startByte+4*node.code.wordLength) := by
    rw [nodeEnd]
    simpa only [endBefore, itemBytes_append, itemBytes_instructions] using storedPC
  let storedState := recordAccess
    (({ir.state with mem := value.write ir.state.mem addr}).markInitialized addr fld.ty.bytes) buffer fld addr true check.site
  let logged : Config := {ir with state := storedState}
  have loggedData : DataRel p image a logged stored := by
    obtain ⟨pc, h⟩ := storedData
    exact ⟨pc, R3.stateRel_accesses h _⟩
  obtain ⟨t, continuationSegment, finalRel⟩ := resume_data static (ir := logged) node member function
    (.store name index field expr check) point (.store ..) source rest todo loggedData endPC
  exact ⟨t, exprSegment.trans (addressSegment.trans (saveSegment.trans (valueSegment.trans
    (reloadSegment.trans (storeSegment.trans continuationSegment))))), by simpa only [nextEq] using finalRel⟩

#print axioms store_step
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
