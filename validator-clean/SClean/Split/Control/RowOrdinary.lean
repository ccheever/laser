import SClean.Split.Control.RowControl
import SClean.Split.Control.CursorForms
import SClean.Split.Control.Paired

/-!
[inferred] Ordinary paired rows preserve all components of the control
invariant. Saved-LR copies retain origins, and other private data stores need
no equality of their dead payloads.
-- @ref LLP 0002.003#34-producers — compose actual ordinary rows under independently checked live demand.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source Position.target Position.point Position.kept Links.proposal

theorem saved_pair_origins (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (load : Bool) (offset : Addr) (source : Position.source cursor.index = .memory load .x 30 6 (.offset offset))
    (values next : Nat → Term) (checked : Symbolic.ordinary (Position.source cursor.index) values = some next) :
    AfterOrigins run (Links.atRow cursor.block.context cursor.index) cursor.row (Position.source cursor.index)
      (nextSources cursor sources) (nextTarget cursor target) := by
  have form := SClean.LinkForms.source cursor.index load offset source cursor.link_forms
  have selectedEq : selected cursor.index = some (.memory load .x 30 6 (.offset offset)) := by
    simp only [selected,form.1,↓reduceIte,form.2.1,source]
  rw [source] at checked
  change (if offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904 ∧ (30 : Arm64.Reg).toNat < 31 then
    some (if load then Symbolic.update values 30 (values (100000+offset.toNat))
      else Symbolic.update values (100000+offset.toNat) (values 30)) else none) = some next at checked
  split at checked
  · rename_i eligible
    let slot : Fin 3238 := ⟨offset.toNat/8,by have := eligible.2.1; omega⟩
    have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; have := eligible.1; omega
    have offsetEq : BitVec.ofNat 64 (8*slot.val) = offset := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rw [nextSources_instruction cursor sources _ source]
    dsimp only [nextTarget]
    rw [source,selectedEq,←offsetEq]
    cases load with
    | true => exact saved_load_origins run cursor.block.context cursor.index sources target invariant.heap invariant.origins cursor.row slot
    | false => exact saved_store_origins run cursor.block.context cursor.index sources target invariant.heap invariant.origins cursor.row slot
  · contradiction

theorem row_ordinary (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (result : Symbolic.Pair)
    (checked : Symbolic.pairedOrdinary (Position.source cursor.index) (selected cursor.index)
      (Tables.interpret cursor.before) = some result) :
    RawResult run cursor sources target result := by
  obtain ⟨left,right,sourceChecked,targetChecked⟩ := paired_parts _ _ _ _ checked
  have memory := ordinary_pair_memory run sources target invariant.heap (Position.source cursor.index)
    (selected cursor.index) (Tables.interpret cursor.before) result checked
  have stores := selected_store_safe run sources target invariant.heap cursor.index cursor.bounds.2.2 invariant.pcs.1
    (fun placement => ordinary_store_addresses (Position.source cursor.index) (Tables.interpret cursor.before).source left
      (sources placement).machine target.machine ((invariant.heap.sourceBase placement).trans invariant.heap.targetBase.symm) sourceChecked)
  refine ⟨heap_advance run sources target invariant.heap cursor.index cursor.bounds.2.2 invariant.pcs.1 memory stores,?_,?_,?_⟩
  · exact ordinary_meaning run cursor.row cursor.targetRow cursor.nextDemand sources target invariant.heap
      (Position.source cursor.index) (selected cursor.index) (Tables.interpret cursor.before) result invariant.meaning
      cursor.source_checked cursor.target_checked cursor.source_data.2 cursor.target_data.2 cursor.source_links cursor.target_links
      cursor.source_pure cursor.target_pure checked
  · by_cases saved : ∃ load offset, Position.source cursor.index = .memory load .x 30 6 (.offset offset)
    · obtain ⟨load,offset,source⟩ := saved
      exact saved_pair_origins run cursor sources target invariant load offset source _ _ sourceChecked
    · have notLink : ∀ load offset, Position.source cursor.index ≠ .memory load .x 30 6 (.offset offset) := by
        intro load offset same
        exact saved ⟨load,offset,same⟩
      have forms := cursor.ordinary_forms (ordinary_not_call _ _ _ sourceChecked) notLink
      exact ordinary_pair_origins run cursor.block.context cursor.index sources target invariant.heap invariant.origins cursor.row
        (Position.source cursor.index) (selected cursor.index) (Tables.interpret cursor.before) result
        (ClassifiedOrigins.names _ cursor.row cursor.links) forms.1 forms.2 cursor.source_pure cursor.target_pure checked
  · left
    exact sequential_route run sources target cursor.row cursor.index cursor.bounds.2.2 invariant.pcs cursor.coordinates.2
      (Position.source cursor.index) rfl cursor.source_valid (ordinary_sequential _ _ _ sourceChecked)
      (optional_sequential _ _ _ targetChecked)

#print axioms row_ordinary
end SClean.Split.Control
