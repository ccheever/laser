import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Entry
import S4Homes.Recipe.Data.Continuation
import S4Homes.Recipe.Data.ExpressionSlice
import Validator.Lower.FragmentV1.Simulation.Statements.MemorySource
import S4Homes.Recipe.Data.EndNode
import S4Homes.R3.ReadOnly
import S4Homes.Recipe.Data.Home

/-!
[observed] Syntax port of `S4Homes/R3/Data/Load.lean` to the atomic recipe builder.

[inferred] Scalar-load simulation composes the exact recipeExpression, address,
field-load, home-write, access-log, and complete-continuation proofs.
-- @ref LLP 0002.003#34-producers — close the scalar load row from Static and ExpressionCorrect alone.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Simulation.Statements (bind_ok load_allowed store_allowed)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem load_step {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) (homes : HomeLaws) (expressions : ExpressionCorrect atomicWide p image)
    {a : EntryInput} {ir next : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (destination name : Name) (index : Expr) (field : Name) (check : Check)
    (rest : List Task) (todo : ir.todo = .stmt (.load destination name index field check)::rest)
    (stepped : step p ir = .next next) (safe : SafeTransition p a ir.state next.state) :
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t := by
  obtain ⟨buffer, sourceField, addr, state, access, written, nextEq, allowed⟩ :=
    load_allowed p a ir next rest destination name index field check (by simpa only [← todo] using stepped) safe
  obtain ⟨stream, ctx, path, exits, continuation, fresh, output, before, after,
    context, run, items, included, pc, source⟩ := statement_entry static related (.load destination name index field check) rest todo
  obtain ⟨exprOutput, layout, fld, addressFresh, addressOutput, home, exprRun, fieldSelected,
    addressRun, homeSelected, scalar, shape⟩ := load_shape static context run
  have data : DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  have nonprivate : name ≠ p.entry.frameArea := by
    simpa only [context.2.1] using bufferPart_nonprivate ctx name
      (fieldAddress_runs_base ctx name layout fld ⟨{fresh := addressFresh}, (), addressOutput, addressRun⟩)
  obtain ⟨sameField, width, bits, bufferLookup, evaluated, sourceAddress⟩ :=
    fieldLayout_source static ctx context data name field index false buffer sourceField addr nonprivate access layout fld fieldSelected
  subst sourceField
  let exprBefore := before++[.label (labelAt fresh)]
  let addressBefore := exprBefore++exprOutput.items.reverse
  let loadBefore := addressBefore++addressOutput.items.reverse
  let homeBefore := loadBefore++(Validator.Lower.FragmentV1.Recipe.fieldLoad fld.ty).map Encode.Item.instruction
  let endBefore := homeBefore++(writeHomeCode ctx.frame home).map Encode.Item.instruction
  have names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name) := by
    rw [context.2.1]; exact static.placement.1.2.2.2.2.2.1
  have exprItems : stream.symbolic.items = exprBefore++exprOutput.items.reverse++
      (addressOutput.items.reverse++(Validator.Lower.FragmentV1.Recipe.fieldLoad fld.ty++writeHomeCode ctx.frame home).map Encode.Item.instruction++[.label (labelAt (fresh+1))]++after) := by
    simp only [exprBefore, items, shape, List.map_append, List.append_assoc, List.cons_append, List.nil_append]
  have exprSlice := expressionSlice_of_certificate static stream ctx 0 index (fresh+2) exprOutput exprBefore _ exprRun exprItems names
  have exprStart : itemBytes exprBefore = itemBytes before := by simp [exprBefore, itemBytes_append, itemBytes]
  obtain ⟨atIndex, exprSegment, exprPC, indexValue, indexData, _, _⟩ :=
    expressions a ir s ctx 0 index _ _ (.bits width bits) context data exprSlice (by simpa only [exprStart] using pc) evaluated
  have addressItems : stream.symbolic.items = addressBefore++addressOutput.items.reverse++
      ((Validator.Lower.FragmentV1.Recipe.fieldLoad fld.ty++writeHomeCode ctx.frame home).map Encode.Item.instruction++[.label (labelAt (fresh+1))]++after) := by
    simpa only [addressBefore, List.append_assoc] using exprItems
  obtain ⟨_, atAddress, addressSegment, addressData, computedAddress, addressPC, _, _⟩ :=
    address_segment static stream ctx context indexData name buffer bufferLookup layout fld addressFresh addressOutput addressRun
      addressBefore _ addressItems (by simpa only [addressBefore, itemBytes_append] using exprPC)
  have addressValue : atAddress.machine.x 0 = addr := by rw [computedAddress, indexValue]; exact sourceAddress.symm
  have loadItems : stream.symbolic.items = loadBefore++(Validator.Lower.FragmentV1.Recipe.fieldLoad fld.ty).map Encode.Item.instruction++
      ((writeHomeCode ctx.frame home).map Encode.Item.instruction++[.label (labelAt (fresh+1))]++after) := by
    simp only [loadBefore, addressBefore, exprBefore, items, shape, List.map_append, List.append_assoc, List.cons_append, List.nil_append]
  have loadSlice := codeSlice_of_stream static stream loadBefore _ _ loadItems
  obtain ⟨loaded, loadSegment, loadedData, loadedValue, loadedPC⟩ :=
    fieldLoad_segment static addressData fld.ty scalar addr buffer.region buffer.role check.site allowed
      (buffer_nonprivate addressData name buffer bufferLookup nonprivate) addressValue (itemBytes loadBefore) loadSlice
      (by simpa only [loadBefore, itemBytes_append] using addressPC)
  have homeItems : stream.symbolic.items = homeBefore++(writeHomeCode ctx.frame home).map Encode.Item.instruction++
      ([.label (labelAt (fresh+1))]++after) := by
    simpa only [homeBefore, List.append_assoc] using loadItems
  have homeSlice := codeSlice_of_stream static stream homeBefore _ _ homeItems
  have snapshot : loaded.entry.input = a := by obtain ⟨_, h⟩ := loadedData; exact h.snapshot.1
  have homePC : loaded.machine.pc = a.imageBase+BitVec.ofNat 64 (itemBytes homeBefore) := by
    simpa only [homeBefore, itemBytes_append, itemBytes_instructions] using loadedPC
  obtain ⟨homeSegment, homeData⟩ := writeHome_correct p candidate image static homes a ir loaded loadedData ctx context destination home homeSelected
    (fld.ty.read ir.state.mem addr) state written loadedValue (homeSlice.located (writeHome_linear ctx.frame home) snapshot homePC)
  have endItems : stream.symbolic.items = endBefore++ .label (labelAt (fresh+1))::after := by
    simpa only [endBefore, List.append_assoc, List.singleton_append] using homeItems
  obtain ⟨node, member, function, point, nodeEnd, source⟩ := end_node stream ctx context path exits continuation
    (.load destination name index field check) fresh output (.load ..) run included source endBefore after endItems
  let stored := Word.execute (writeHomeCode ctx.frame home) loaded
  have endPC : stored.machine.pc = a.imageBase+BitVec.ofNat 64 (node.code.startByte+4*node.code.wordLength) := by
    rw [nodeEnd]
    rw [show stored.machine.pc = loaded.machine.pc+BitVec.ofNat 64 (4*(writeHomeCode ctx.frame home).length) from
      by rw [show stored.machine = Lower.execList (writeHomeCode ctx.frame home) loaded.machine from Word.execute_machine _ _]
         exact linear_pc _ _ (writeHome_linear ctx.frame home), homePC]
    simp only [endBefore, itemBytes_append, itemBytes_instructions, BitVec.ofNat_add, BitVec.add_assoc]
  let logged : Config := {ir with state := recordAccess state buffer fld addr false check.site}
  have loggedData : DataRel p image a logged stored := by
    obtain ⟨pc, h⟩ := homeData
    exact ⟨pc, R3.stateRel_accesses h _⟩
  obtain ⟨t, continuationSegment, finalRel⟩ := resume_data static (ir := logged) node member function
    (.load destination name index field check) point (.load ..) source rest todo loggedData endPC
  exact ⟨t, exprSegment.trans (addressSegment.trans (loadSegment.trans (homeSegment.trans continuationSegment))),
    by simpa only [nextEq] using finalRel⟩

#print axioms load_step
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
