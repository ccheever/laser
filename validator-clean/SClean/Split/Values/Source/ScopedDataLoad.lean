/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedDataLoad.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.PoolMetadata
import SClean.Split.Values.Source.ScopedExpressions
import SClean.Split.Values.Source.PublicData
import SClean.Split.Values.Source.ScopedDataAddress
import SClean.Split.Values.Source.ScopedDataHome
import SClean.Split.Values.Source.ScopedDataContinuation
import SClean.Split.Values.Source.ScopedDataFieldLoad
import SClean.Split.Values.Source.ScopedDataFieldStore
import SClean.Split.Values.Source.ScopedDataTemporary
import S4Homes.Recipe.Data.Load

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

theorem load_step (scopeFrame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : S4Homes.Recipe.Static S4Homes.atomicWide p candidate image) (homes : HomeLaws) (expressions : ScopedExpressions.Correct scopeFrame codeBase p image)
    (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64)
    {a : EntryInput} {ir next : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (footprint : PublicData.Footprint scopeFrame codeBase p a ir) (pools : PoolFacts p image codeBase a ir) (destination name : Name) (index : Expr) (field : Name) (check : Check)
    (rest : List Task) (todo : ir.todo = .stmt (.load destination name index field check)::rest)
    (stepped : step p ir = .next next) (safe : SafeTransition p a ir.state next.state) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ S4Homes.StateRel p image a next t := by
  obtain ⟨buffer, sourceField, addr, state, access, written, nextEq, allowed⟩ :=
    load_allowed p a ir next rest destination name index field check (by simpa only [← todo] using stepped) safe
  obtain ⟨stream, ctx, path, exits, continuation, fresh, output, before, after,
    context, run, items, included, pc, source⟩ := S4Homes.Recipe.Data.statement_entry static related (.load destination name index field check) rest todo
  obtain ⟨exprOutput, layout, fld, addressFresh, addressOutput, home, exprRun, fieldSelected,
    addressRun, homeSelected, scalar, shape⟩ := S4Homes.Recipe.Data.load_shape static context run
  have data : DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  have nonprivate : name ≠ p.entry.frameArea := by
    simpa only [context.2.1] using bufferPart_nonprivate ctx name
      (fieldAddress_runs_base ctx name layout fld ⟨{fresh := addressFresh}, (), addressOutput, addressRun⟩)
  obtain ⟨sameField, width, bits, bufferLookup, evaluated, sourceAddress⟩ :=
    S4Homes.Recipe.Data.fieldLayout_source static ctx context data name field index false buffer sourceField addr nonprivate access layout fld fieldSelected
  subst sourceField
  let exprBefore := before++[.label (S4Homes.Recipe.Data.labelAt fresh)]
  let addressBefore := exprBefore++exprOutput.items.reverse
  let loadBefore := addressBefore++addressOutput.items.reverse
  let homeBefore := loadBefore++(Validator.Lower.FragmentV1.Recipe.fieldLoad fld.ty).map Validator.Lower.FragmentV1.Encode.Item.instruction
  let endBefore := homeBefore++(writeHomeCode ctx.frame home).map Validator.Lower.FragmentV1.Encode.Item.instruction
  have names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name) := by
    rw [context.2.1]; exact static.placement.1.2.2.2.2.2.1
  have exprItems : stream.symbolic.items = exprBefore++exprOutput.items.reverse++
      (addressOutput.items.reverse++(Validator.Lower.FragmentV1.Recipe.fieldLoad fld.ty++writeHomeCode ctx.frame home).map Validator.Lower.FragmentV1.Encode.Item.instruction++[.label (S4Homes.Recipe.Data.labelAt (fresh+1))]++after) := by
    simp only [exprBefore, items, shape, List.map_append, List.append_assoc, List.cons_append, List.nil_append]
  have exprSlice := S4Homes.Recipe.Data.expressionSlice_of_certificate static stream ctx 0 index (fresh+2) exprOutput exprBefore _ exprRun exprItems names
  have exprStart : itemBytes exprBefore = itemBytes before := by simp [exprBefore, S4Homes.Recipe.Data.itemBytes_append, itemBytes]
  obtain ⟨atIndex, exprSegment, exprPC, indexValue, indexData, _, _⟩ :=
    expressions a ir s ctx 0 index _ _ (.bits width bits) context data exprSlice (by simpa only [exprStart] using pc) evaluated
  have addressItems : stream.symbolic.items = addressBefore++addressOutput.items.reverse++
      ((Validator.Lower.FragmentV1.Recipe.fieldLoad fld.ty++writeHomeCode ctx.frame home).map Validator.Lower.FragmentV1.Encode.Item.instruction++[.label (S4Homes.Recipe.Data.labelAt (fresh+1))]++after) := by
    simpa only [addressBefore, List.append_assoc] using exprItems
  obtain ⟨_, atAddress, addressSegment, addressData, computedAddress, addressPC, _, _⟩ :=
    address_segment scopeFrame codeBase static smallFrame stream ctx context indexData name buffer bufferLookup layout fld addressFresh addressOutput addressRun
      addressBefore _ addressItems (by simpa only [addressBefore, S4Homes.Recipe.Data.itemBytes_append] using exprPC)
  have addressValue : atAddress.machine.x 0 = addr := by rw [computedAddress, indexValue]; exact sourceAddress.symm
  have loadItems : stream.symbolic.items = loadBefore++(Validator.Lower.FragmentV1.Recipe.fieldLoad fld.ty).map Validator.Lower.FragmentV1.Encode.Item.instruction++
      ((writeHomeCode ctx.frame home).map Validator.Lower.FragmentV1.Encode.Item.instruction++[.label (S4Homes.Recipe.Data.labelAt (fresh+1))]++after) := by
    simp only [loadBefore, addressBefore, exprBefore, items, shape, List.map_append, List.append_assoc, List.cons_append, List.nil_append]
  have loadSlice := S4Homes.Recipe.Data.codeSlice_of_stream static stream loadBefore _ _ loadItems
  have readBytes : ∀ byte, byte < fld.ty.bytes →
      ReadByte scopeFrame codeBase atAddress.machine.pc (addr+BitVec.ofNat 64 byte) := by
    by_cases constant : buffer.role = .constant
    · have named := pools.names buffer (BufferProvenance.buffer_member ir.frame name buffer bufferLookup) constant
      have nameEq : name = "$threshold" := (buffer_name ir.frame name buffer bufferLookup).symm.trans named.1
      have poolEndItems : stream.symbolic.items = endBefore++ .label (S4Homes.Recipe.Data.labelAt (fresh+1))::after := by
        simp only [endBefore,homeBefore,loadBefore,addressBefore,exprBefore,items,shape,List.map_append,
          List.append_assoc,List.cons_append,List.nil_append,List.singleton_append]
      obtain ⟨node,member,nodeFunction,nodePoint,nodeEnd,_nodeSource⟩ :=
        S4Homes.Recipe.Data.end_node stream ctx context path exits continuation
          (.load destination name index field check) fresh output (.load ..) run included source endBefore after poolEndItems
      have poolPoint : node.source = .statement (.load destination "$threshold" index field check) := by
        simpa only [nameEq] using nodePoint
      have nodeFacts := pools.nodes node member destination index field check poolPoint
      have fieldEq : field = "value" := nodeFacts.2.2
      have typed : fld = poolByteField := pool_field p image codeBase a ir pools name buffer index fld addr
        constant bufferLookup (by rw [←fieldEq]; exact access)
      have frameFunction : ctx.frame.function = "threshold_digit" :=
        context.2.2.2.2.2.2.1.trans (nodeFunction.symm.trans nodeFacts.1)
      have homeMember := (S4Homes.Recipe.Data.contextHome_member p image ir ctx context destination home homeSelected).1
      have homeLength := pools.homes ctx.frame context.2.2.2.2.2.1 frameFunction home homeMember
      have loadLength : (Validator.Lower.FragmentV1.Recipe.fieldLoad fld.ty).length = 1 := by rw [typed]; rfl
      have endBytes : itemBytes endBefore = 19992 := nodeEnd.symm.trans nodeFacts.2.1
      have size : itemBytes endBefore = itemBytes loadBefore+4*(Validator.Lower.FragmentV1.Recipe.fieldLoad fld.ty).length+
          4*(writeHomeCode ctx.frame home).length := by
        simp only [endBefore,homeBefore,S4Homes.Recipe.Data.itemBytes_append,S4Homes.Recipe.Data.itemBytes_instructions]
      have loadBytes : itemBytes loadBefore = 19984 := by rw [homeLength,loadLength] at size; omega
      have loadPC : atAddress.machine.pc = a.imageBase+BitVec.ofNat 64 (itemBytes loadBefore) := by
        simpa only [loadBefore,S4Homes.Recipe.Data.itemBytes_append] using addressPC
      have poolPC : atAddress.machine.pc = codeBase+20056 := by
        rw [loadPC,loadBytes,pools.shifted]
        bv_omega
      intro byte bound
      exact Or.inr poolPC
    · intro byte bound
      exact Or.inl (footprint name buffer fld addr false check.site bufferLookup
        (S4Homes.Recipe.Data.buffer_nonprivate addressData name buffer bufferLookup nonprivate) allowed constant byte bound)
  obtain ⟨loaded, loadSegment, loadedData, loadedValue, loadedPC⟩ :=
    field_load scopeFrame codeBase static addressData fld.ty scalar addr buffer.region buffer.role check.site allowed
      (S4Homes.Recipe.Data.buffer_nonprivate addressData name buffer bufferLookup nonprivate) addressValue (itemBytes loadBefore) loadSlice
      (by simpa only [loadBefore, S4Homes.Recipe.Data.itemBytes_append] using addressPC)
      readBytes
  have homeItems : stream.symbolic.items = homeBefore++(writeHomeCode ctx.frame home).map Validator.Lower.FragmentV1.Encode.Item.instruction++
      ([.label (S4Homes.Recipe.Data.labelAt (fresh+1))]++after) := by
    simpa only [homeBefore, List.append_assoc] using loadItems
  have homeSlice := S4Homes.Recipe.Data.codeSlice_of_stream static stream homeBefore _ _ homeItems
  have snapshot : loaded.entry.input = a := by obtain ⟨_, h⟩ := loadedData; exact h.snapshot.1
  have homePC : loaded.machine.pc = a.imageBase+BitVec.ofNat 64 (itemBytes homeBefore) := by
    simpa only [homeBefore, S4Homes.Recipe.Data.itemBytes_append, S4Homes.Recipe.Data.itemBytes_instructions] using loadedPC
  obtain ⟨homeSegment, homeData⟩ := write_home scopeFrame codeBase p candidate image static homes smallFrame smallImage a ir loaded loadedData ctx context destination home homeSelected
    (fld.ty.read ir.state.mem addr) state written loadedValue (homeSlice.located (writeHome_linear ctx.frame home) snapshot homePC)
  have endItems : stream.symbolic.items = endBefore++ .label (S4Homes.Recipe.Data.labelAt (fresh+1))::after := by
    simpa only [endBefore, List.append_assoc, List.singleton_append] using homeItems
  obtain ⟨node, member, function, point, nodeEnd, source⟩ := S4Homes.Recipe.Data.end_node stream ctx context path exits continuation
    (.load destination name index field check) fresh output (.load ..) run included source endBefore after endItems
  let stored := Word.execute (writeHomeCode ctx.frame home) loaded
  have endPC : stored.machine.pc = a.imageBase+BitVec.ofNat 64 (node.code.startByte+4*node.code.wordLength) := by
    rw [nodeEnd]
    rw [show stored.machine.pc = loaded.machine.pc+BitVec.ofNat 64 (4*(writeHomeCode ctx.frame home).length) from
      by rw [show stored.machine = Lower.execList (writeHomeCode ctx.frame home) loaded.machine from Word.execute_machine _ _]
         exact linear_pc _ _ (writeHome_linear ctx.frame home), homePC]
    simp only [endBefore, S4Homes.Recipe.Data.itemBytes_append, S4Homes.Recipe.Data.itemBytes_instructions, BitVec.ofNat_add, BitVec.add_assoc]
  let logged : Config := {ir with state := recordAccess state buffer fld addr false check.site}
  have loggedData : DataRel p image a logged stored := by
    obtain ⟨pc, h⟩ := homeData
    exact ⟨pc, R3.stateRel_accesses h _⟩
  obtain ⟨t, continuationSegment, finalRel⟩ := resume_data scopeFrame codeBase static (ir := logged) node member function
    (.load destination name index field check) point (.load ..) source rest todo loggedData endPC
  exact ⟨t, PublicSegments.trans exprSegment (PublicSegments.trans addressSegment (PublicSegments.trans loadSegment (PublicSegments.trans homeSegment continuationSegment))),
    by simpa only [nextEq] using finalRel⟩

#print axioms load_step
end SClean.Split.Values.Source.ScopedData
