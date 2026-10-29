import STune.Split.Safety.LoadRows
import STune.Split.Safety.StoreRows
import STune.Split.Safety.ADR
import STune.Split.Safety.ControlRows

/-! [inferred] Successful replay steps expose precisely the constructor-level
cases consumed by the semantic row proofs. Failure branches cannot enter the
actual reached replay prefix.
-- @ref LLP 0002.003#34-producers — exhaust the optional instruction replay without admissions.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks
  SClean.Position.point SClean.Position.source SClean.Position.target SClean.Position.kept
  Certificate.point Certificate.kept Certificate.source Certificate.target

def scalarPair (instruction : Instr) (target : Option Instr) (values : Replay.Pair) : Option Replay.Pair := do
  let left ← Symbolic.scalar instruction values.source
  let right ← match target with | none => some values.target | some candidate => Symbolic.scalar candidate values.target
  pure ⟨left,right⟩

theorem scalar_dispatch (run : Run) (cursor : Cursor) (before : Replay.State) (source target : FragmentV1Machine.State)
    (active : Active run cursor before source target) (instruction : Instr) (result : Replay.Pair)
    (actual : Local.sourceOption cursor.index = some instruction)
    (checked : scalarPair instruction (Local.targetOption cursor.index) (Replay.interpret before) = some result)
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index)) :
    RawResult run cursor result source target := by
  obtain ⟨environment,sourceMeaning,targetMeaning,bases⟩ := active.values
  cases proposed : Local.targetOption cursor.index with
  | none =>
    cases first : Symbolic.scalar instruction (Replay.interpret before).source with
    | none => simp only [scalarPair,proposed,first,Bind.bind,Option.bind] at checked; contradiction
    | some left =>
      simp only [scalarPair,proposed,first,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
      subst result
      exact row_scalar run cursor (Replay.interpret before) environment source target instruction left (Replay.interpret before).target
        actual first (by rw [proposed]) sourceMeaning targetMeaning bases active.heap active.origins sourcePC active.pc
  | some candidate =>
    cases first : Symbolic.scalar instruction (Replay.interpret before).source with
    | none => simp only [scalarPair,proposed,first,Bind.bind,Option.bind] at checked; contradiction
    | some left =>
      cases second : Symbolic.scalar candidate (Replay.interpret before).target with
      | none => simp only [scalarPair,proposed,first,second,Bind.bind,Option.bind] at checked; contradiction
      | some right =>
        simp only [scalarPair,proposed,first,second,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
        subst result
        exact row_scalar run cursor (Replay.interpret before) environment source target instruction left right actual first
          (by rw [proposed]; exact second) sourceMeaning targetMeaning bases active.heap active.origins sourcePC active.pc

theorem memory_target (cursor : Cursor) (values result : Replay.Pair) (load : Bool) (size : Size) (rt rn : Reg) (off : Addr)
    (actual : Local.sourceOption cursor.index = some (.memory load size rt rn (.offset off)))
    (checked : Replay.step cursor.block.context cursor.index values = some result) :
    (load = true ∧ Local.targetOption cursor.index = none) ∨
      ∃ otherLoad otherSize otherRt otherRn otherMode,
        Local.targetOption cursor.index = some (.memory otherLoad otherSize otherRt otherRn otherMode) := by
  cases proposed : Local.targetOption cursor.index with
  | none =>
    cases load with
    | true => exact Or.inl ⟨rfl,rfl⟩
    | false =>
      unfold Replay.step at checked
      rw [actual,proposed] at checked
      dsimp only [Symbolic.scalar,SClean.Scalar.compile,Bind.bind,Option.bind] at checked
      contradiction
  | some instruction =>
    cases instruction with
    | memory otherLoad otherSize otherRt otherRn otherMode => exact Or.inr ⟨otherLoad,otherSize,otherRt,otherRn,otherMode,rfl⟩
    | _ =>
      unfold Replay.step at checked
      rw [actual,proposed] at checked
      dsimp only [Symbolic.scalar,SClean.Scalar.compile,Bind.bind,Option.bind] at checked
      contradiction

theorem guard_pair (instruction other : Instr) (values result : Replay.Pair)
    (checked : (do
      let first ← Guards.guard instruction values.source
      let second ← Guards.guard other values.target
      if first = second then some values else none) = some result) :
    ∃ guard, Guards.guard instruction values.source = some guard ∧ Guards.guard other values.target = some guard ∧ result = values := by
  cases first : Guards.guard instruction values.source with
  | none => simp only [first,Bind.bind,Option.bind] at checked; contradiction
  | some firstGuard =>
    cases second : Guards.guard other values.target with
    | none => simp only [first,second,Bind.bind,Option.bind] at checked; contradiction
    | some secondGuard =>
      simp only [first,second,Bind.bind,Option.bind] at checked
      split at checked
      · rename_i equal
        subst secondGuard
        exact ⟨firstGuard,rfl,rfl,(Option.some.inj checked).symm⟩
      · contradiction

theorem conditional_checked (cursor : Cursor) (instruction : Instr) (off : Addr) (values result : Replay.Pair)
    (actual : Local.sourceOption cursor.index = some instruction)
    (sourceOffset : ControlFacts.offset instruction = some off)
    (checked : Replay.step cursor.block.context cursor.index values = some result) :
    ∃ other guard, Local.targetOption cursor.index = some other ∧
      Guards.guard instruction values.source = some guard ∧ Guards.guard other values.target = some guard ∧ result = values := by
  let original := instruction
  cases instruction <;> simp only [ControlFacts.offset] at sourceOffset
  all_goals first | contradiction | skip
  all_goals
    cases proposed : Local.targetOption cursor.index with
    | none =>
      unfold Replay.step at checked
      rw [actual,proposed] at checked
      dsimp only [Symbolic.scalar,SClean.Scalar.compile,Bind.bind,Option.bind] at checked
      contradiction
    | some other =>
      have paired : (do
        let first ← Guards.guard original values.source
        let second ← Guards.guard other values.target
        if first = second then some values else none) = some result := by
          unfold Replay.step at checked
          rw [actual,proposed] at checked
          exact checked
      obtain ⟨guard,first,second,equal⟩ := guard_pair original other values result paired
      exact ⟨other,guard,rfl,first,second,equal⟩

end STune.Split.Safety
