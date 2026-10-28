import SClean.Split.Control.RowMemory
import SClean.Split.Control.RowOrdinary
import SClean.Split.Control.RowCalls
import SClean.Split.Control.ADR

/-!
[inferred] Exhaustive dispatch of the authoritative symbolic row into the
closed local semantic cases. No branch predicate is selected syntactically.
-- @ref LLP 0002.003#34-producers — lift every checked table row to actual machine control.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem row_raw (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (result : Symbolic.Pair)
    (checked : Symbolic.step cursor.index cursor.row.out (Position.source cursor.index) (selected cursor.index)
      (Tables.interpret cursor.before) = some result) : RawResult run cursor sources target result := by
  generalize source : Position.source cursor.index = instruction at checked
  cases instruction with
  | branch link offset =>
    cases link with
    | false =>
      apply row_control run cursor sources target invariant result
      · rw [source]; exact .branch offset
      · rw [source]; exact checked
    | true =>
      apply row_call run cursor sources target invariant result offset source
      rw [source]; exact checked
  | branchCond condition offset =>
    apply row_control run cursor sources target invariant result
    · rw [source]; exact .condition condition offset
    · rw [source]; exact checked
  | compareBranch width nonzero register offset =>
    apply row_control run cursor sources target invariant result
    · rw [source]; exact .compare width nonzero register offset
    · rw [source]; exact checked
  | testBranch nonzero register bit offset =>
    apply row_control run cursor sources target invariant result
    · rw [source]; exact .test nonzero register bit offset
    · rw [source]; exact checked
  | branchReg register returned =>
    have shape := control_shape cursor.index cursor.bounds.2.2
    unfold controlShape at shape
    rw [source] at shape
    have exactReturn : register = 30 ∧ returned = true := of_decide_eq_true shape
    apply row_control run cursor sources target invariant result
    · rw [source,exactReturn.1,exactReturn.2]; exact .returned
    · rw [source]; exact checked
  | adr page register offset =>
    cases page with
    | false =>
      apply row_adr run cursor sources target invariant result register offset source
      rw [source]; exact checked
    | true =>
      apply row_ordinary run cursor sources target invariant result
      rw [source]
      exact checked
  | memory load size register base address =>
    cases address with
    | offset offset =>
      by_cases nonframe : base = 6
      · subst base
        apply row_ordinary run cursor sources target invariant result
        rw [source]
        dsimp only [Symbolic.step] at checked
        exact checked
      · apply row_memory_untyped run cursor sources target invariant result load size register base offset nonframe source
        rw [source]; exact checked
    | pre offset =>
      apply row_ordinary run cursor sources target invariant result
      rw [source]; exact checked
    | post offset =>
      apply row_ordinary run cursor sources target invariant result
      rw [source]; exact checked
    | reg register extend shift =>
      apply row_ordinary run cursor sources target invariant result
      rw [source]; exact checked
  | _ =>
    apply row_ordinary run cursor sources target invariant result
    rw [source]
    exact checked

theorem row (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (after : Tables.State)
    (checked : TableFold.rowStep cursor.block cursor.before
      (cursor.block.source[cursor.offset]'cursor.within,cursor.offset) = some after) :
    RowResult run cursor sources target after := by
  obtain ⟨raw,accepted,reified⟩ := cursor.symbolic_step after checked
  rw [reified]
  exact reify_result run cursor sources target raw (row_raw run cursor sources target invariant raw accepted)

#print axioms row
end SClean.Split.Control
