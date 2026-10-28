/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedDataStore.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExpressions
import SClean.Split.Values.Source.PublicData
import SClean.Split.Values.Source.ScopedDataAddress
import SClean.Split.Values.Source.ScopedDataHome
import SClean.Split.Values.Source.ScopedDataContinuation
import SClean.Split.Values.Source.ScopedDataFieldLoad
import SClean.Split.Values.Source.ScopedDataFieldStore
import SClean.Split.Values.Source.ScopedDataTemporary
import S4Homes.Recipe.Data.Store

/-!
[inferred] Strengthen existing scalar data execution with public scope while
retaining its checked source inversion, values and complete home relation.
-- @ref LLP 0002.003#34-producers — compose scoped data recipes at actual instruction slices.
-/
namespace SClean.Split.Values.Source.ScopedData
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.Data
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Statements (bind_ok load_allowed store_allowed)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem store_step (scopeFrame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : S4Homes.Recipe.Static S4Homes.atomicWide p candidate image) (homes : HomeLaws) (expressions : ScopedExpressions.Correct scopeFrame codeBase p image)
    (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64)
    {a : EntryInput} {ir next : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (footprint : PublicData.Footprint scopeFrame codeBase p a ir) (name : Name) (index : Expr) (field : Name) (expr : Expr) (check : Check)
    (rest : List Task) (todo : ir.todo = .stmt (.store name index field expr check)::rest)
    (stepped : step p ir = .next next) (safe : SafeTransition p a ir.state next.state) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ S4Homes.StateRel p image a next t := by
  obtain ⟨buffer, sourceField, addr, value, access, valueEval, typed, nextEq, allowed⟩ :=
    store_allowed p a ir next rest name index field expr check (by simpa only [← todo] using stepped) safe
  obtain ⟨stream, ctx, path, exits, continuation, fresh, output, before, after,
    context, run, items, included, pc, source⟩ := S4Homes.Recipe.Data.statement_entry static related (.store name index field expr check) rest todo
  obtain ⟨exprOutput, layout, fld, addressFresh, addressOutput, valueFresh, valueOutput,
    exprRun, fieldSelected, addressRun, valueRun, scalar, shape⟩ := S4Homes.Recipe.Data.store_shape run
  have data : DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  have nonprivate : name ≠ p.entry.frameArea := by
    simpa only [context.2.1] using bufferPart_nonprivate ctx name
      (fieldAddress_runs_base ctx name layout fld ⟨{fresh := addressFresh}, (), addressOutput, addressRun⟩)
  obtain ⟨sameField, width, bits, bufferLookup, evaluated, sourceAddress⟩ :=
    S4Homes.Recipe.Data.fieldLayout_source static ctx context data name field index true buffer sourceField addr nonprivate access layout fld fieldSelected
  subst sourceField
  let exprBefore := before++[.label (S4Homes.Recipe.Data.labelAt fresh)]
  let addressBefore := exprBefore++exprOutput.items.reverse
  let saveBefore := addressBefore++addressOutput.items.reverse
  let saveCode := compactMemoryAt false .x 0 6 (S4Homes.Recipe.Data.tempOffset ctx)
  let valueBefore := saveBefore++saveCode.map Validator.Lower.FragmentV1.Encode.Item.instruction
  let reloadBefore := valueBefore++valueOutput.items.reverse
  let reloadCode := compactMemoryAt true .x 1 6 (S4Homes.Recipe.Data.tempOffset ctx)
  let storeBefore := reloadBefore++reloadCode.map Validator.Lower.FragmentV1.Encode.Item.instruction
  let endBefore := storeBefore++(S4Homes.Recipe.Data.fieldStore fld.ty).map Validator.Lower.FragmentV1.Encode.Item.instruction
  have names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name) := by
    rw [context.2.1]; exact static.placement.1.2.2.2.2.2.1
  have exprItems : stream.symbolic.items = exprBefore++exprOutput.items.reverse++
      (addressOutput.items.reverse++saveCode.map Validator.Lower.FragmentV1.Encode.Item.instruction++valueOutput.items.reverse++
        (reloadCode++S4Homes.Recipe.Data.fieldStore fld.ty).map Validator.Lower.FragmentV1.Encode.Item.instruction++[.label (S4Homes.Recipe.Data.labelAt (fresh+1))]++after) := by
    simp only [exprBefore, saveCode, reloadCode, items, shape, List.map_append, List.append_assoc, List.cons_append, List.nil_append]
  have exprSlice := S4Homes.Recipe.Data.expressionSlice_of_certificate static stream ctx 0 index (fresh+2) exprOutput exprBefore _ exprRun exprItems names
  have exprStart : itemBytes exprBefore = itemBytes before := by simp [exprBefore, S4Homes.Recipe.Data.itemBytes_append, itemBytes]
  obtain ⟨atIndex, exprSegment, exprPC, indexValue, indexData, _, _⟩ :=
    expressions a ir s ctx 0 index _ _ (.bits width bits) context data exprSlice (by simpa only [exprStart] using pc) evaluated
  have addressItems : stream.symbolic.items = addressBefore++addressOutput.items.reverse++
      (saveCode.map Validator.Lower.FragmentV1.Encode.Item.instruction++valueOutput.items.reverse++(reloadCode++S4Homes.Recipe.Data.fieldStore fld.ty).map Validator.Lower.FragmentV1.Encode.Item.instruction++[.label (S4Homes.Recipe.Data.labelAt (fresh+1))]++after) := by
    simpa only [addressBefore, List.append_assoc] using exprItems
  obtain ⟨_, atAddress, addressSegment, addressData, computedAddress, addressPC, _, _⟩ :=
    address_segment scopeFrame codeBase static smallFrame stream ctx context indexData name buffer bufferLookup layout fld addressFresh addressOutput addressRun
      addressBefore _ addressItems (by simpa only [addressBefore, S4Homes.Recipe.Data.itemBytes_append] using exprPC)
  have addressValue : atAddress.machine.x 0 = addr := by rw [computedAddress, indexValue]; exact sourceAddress.symm
  have saveItems : stream.symbolic.items = saveBefore++saveCode.map Validator.Lower.FragmentV1.Encode.Item.instruction++
      (valueOutput.items.reverse++(reloadCode++S4Homes.Recipe.Data.fieldStore fld.ty).map Validator.Lower.FragmentV1.Encode.Item.instruction++[.label (S4Homes.Recipe.Data.labelAt (fresh+1))]++after) := by
    simpa only [saveBefore, List.append_assoc] using addressItems
  have saveSlice := S4Homes.Recipe.Data.codeSlice_of_stream static stream saveBefore _ saveCode saveItems
  obtain ⟨saved, saveSegment, savedData, savedPC, savedInit, savedAddress⟩ := save_address scopeFrame codeBase static smallFrame ctx context addressData
    (itemBytes saveBefore) saveSlice (by simpa only [saveBefore, S4Homes.Recipe.Data.itemBytes_append] using addressPC)
  have savedValue : saved.machine.mem.readLE (a.frames+BitVec.ofNat 64 (S4Homes.Recipe.Data.tempOffset ctx)) 8 = addr := savedAddress.trans addressValue
  have valueItems : stream.symbolic.items = valueBefore++valueOutput.items.reverse++
      ((reloadCode++S4Homes.Recipe.Data.fieldStore fld.ty).map Validator.Lower.FragmentV1.Encode.Item.instruction++[.label (S4Homes.Recipe.Data.labelAt (fresh+1))]++after) := by
    simpa only [valueBefore, List.append_assoc] using saveItems
  have valueSlice := S4Homes.Recipe.Data.expressionSlice_of_certificate static stream ctx 1 expr valueFresh valueOutput valueBefore _ valueRun valueItems names
  obtain ⟨evaluatedValue, valueSegment, valuePC, resultValue, valueData, valueFrame, _⟩ :=
    expressions a ir saved ctx 1 expr _ _ value context savedData valueSlice
      (by simpa only [valueBefore, S4Homes.Recipe.Data.itemBytes_append, S4Homes.Recipe.Data.itemBytes_instructions] using savedPC) valueEval
  have addressFrame := S4Homes.Recipe.Data.evaluation_preserves_address static ctx context savedData valueFrame
  have stillInitialized := Simulation.Frames.slotSame_initialized saved evaluatedValue _ addressFrame savedInit
  have stillAddress := addressFrame.1.trans savedValue
  have reloadItems : stream.symbolic.items = reloadBefore++reloadCode.map Validator.Lower.FragmentV1.Encode.Item.instruction++
      ((S4Homes.Recipe.Data.fieldStore fld.ty).map Validator.Lower.FragmentV1.Encode.Item.instruction++[.label (S4Homes.Recipe.Data.labelAt (fresh+1))]++after) := by
    simpa only [reloadBefore, List.map_append, List.append_assoc] using valueItems
  have reloadSlice := S4Homes.Recipe.Data.codeSlice_of_stream static stream reloadBefore _ reloadCode reloadItems
  obtain ⟨reloaded, reloadSegment, reloadedData, reloadPC, reloadedAddress, reloadedValue⟩ :=
    reload_address scopeFrame codeBase static smallFrame ctx context valueData stillInitialized (itemBytes reloadBefore) reloadSlice
      (by simpa only [reloadBefore, S4Homes.Recipe.Data.itemBytes_append] using valuePC)
  have storeItems : stream.symbolic.items = storeBefore++(S4Homes.Recipe.Data.fieldStore fld.ty).map Validator.Lower.FragmentV1.Encode.Item.instruction++
      ([.label (S4Homes.Recipe.Data.labelAt (fresh+1))]++after) := by
    simpa only [storeBefore, List.append_assoc] using reloadItems
  have storeSlice := S4Homes.Recipe.Data.codeSlice_of_stream static stream storeBefore _ _ storeItems
  obtain ⟨stored, storeSegment, storedData, storedPC⟩ := field_store scopeFrame codeBase static reloadedData fld.ty scalar addr
    buffer.region buffer.role check.site value typed allowed
    (S4Homes.Recipe.Data.buffer_nonprivate reloadedData name buffer bufferLookup nonprivate) (reloadedAddress.trans stillAddress)
    (reloadedValue.trans resultValue) (itemBytes storeBefore) storeSlice
    (by simpa only [storeBefore, S4Homes.Recipe.Data.itemBytes_append, S4Homes.Recipe.Data.itemBytes_instructions] using reloadPC)
    (footprint name buffer fld addr true check.site bufferLookup
      (S4Homes.Recipe.Data.buffer_nonprivate reloadedData name buffer bufferLookup nonprivate) allowed (by
        obtain ⟨region,_member,_name,role,_nowrap,_lower,_upper,permission⟩ := allowed
        change region.writable = true ∧ region.role ≠ .source ∧ region.role ≠ .constant at permission
        simpa only [role] using permission.2.2))
  have endItems : stream.symbolic.items = endBefore++ .label (S4Homes.Recipe.Data.labelAt (fresh+1))::after := by
    simpa only [endBefore, List.append_assoc, List.singleton_append] using storeItems
  obtain ⟨node, member, function, point, nodeEnd, source⟩ := S4Homes.Recipe.Data.end_node stream ctx context path exits continuation
    (.store name index field expr check) fresh output (.store ..) run included source endBefore after endItems
  have endPC : stored.machine.pc = a.imageBase+BitVec.ofNat 64 (node.code.startByte+4*node.code.wordLength) := by
    rw [nodeEnd]
    simpa only [endBefore, S4Homes.Recipe.Data.itemBytes_append, S4Homes.Recipe.Data.itemBytes_instructions] using storedPC
  let storedState := recordAccess
    (({ir.state with mem := value.write ir.state.mem addr}).markInitialized addr fld.ty.bytes) buffer fld addr true check.site
  let logged : Config := {ir with state := storedState}
  have loggedData : DataRel p image a logged stored := by
    obtain ⟨pc, h⟩ := storedData
    exact ⟨pc, R3.stateRel_accesses h _⟩
  obtain ⟨t, continuationSegment, finalRel⟩ := resume_data scopeFrame codeBase static (ir := logged) node member function
    (.store name index field expr check) point (.store ..) source rest todo loggedData endPC
  exact ⟨t, PublicSegments.trans exprSegment (PublicSegments.trans addressSegment (PublicSegments.trans saveSegment (PublicSegments.trans valueSegment
    (PublicSegments.trans reloadSegment (PublicSegments.trans storeSegment continuationSegment))))), by simpa only [nextEq] using finalRel⟩

#print axioms store_step
end SClean.Split.Values.Source.ScopedData
