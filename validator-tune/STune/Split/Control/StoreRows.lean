import STune.Split.Control.StoreHeap
import STune.Split.Control.History

/-!
[inferred] Ordinary stores use source provenance for protected link cells
and the interpreted common payload for all data bytes.
-- @ref LLP 0002.003#34-producers — preserve actual store effects during control replay.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem row_store (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (rest : List Instr)
    (history : History run (Certificate.source cursor.index::rest) source)
    (size : Arm64.Size) (rt rn dst base : Fin 31) (off : Addr) (addr : Address)
    (plain : plainMode addr) (scalar : size ≠ .q) (ordinary : rt.val ≠ 30)
    (actual : Certificate.source cursor.index = .memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset off))
    (chosen : selected cursor.index = some (.memory false size (Recipe.reg dst) (Recipe.reg base) addr))
    (addresses : (Arm64.address source.machine (Recipe.reg rn) (.offset off)).1 =
      (Arm64.address target.machine (Recipe.reg base) addr).1)
    (values : source.machine.x rt = target.machine.x dst) :
    CoreResult run cursor.index source target invariant.meaning.environment cursor.before := by
  have outside := history_store_outside run cursor.index cursor.bounds.2.2 rest source history size rt rn off scalar ordinary actual invariant.heap.sourceBase
  refine ⟨ordinary_store_heap run cursor.index cursor.bounds.2.2 source target invariant.heap size rt rn dst base off addr plain scalar actual chosen addresses values outside,?_,?_⟩
  · rw [actual]
    intro q valid
    change (cursor.before.source q).eval invariant.meaning.environment = view (Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset off)) source.machine) q
    rw [memory_store_view source.machine size rt rn (.offset off) trivial scalar q valid.1]
    exact invariant.meaning.sourceData q valid
  · rw [chosen]
    intro q valid
    change (cursor.before.target q).eval invariant.meaning.environment = view (Arm64.exec (.memory false size (Recipe.reg dst) (Recipe.reg base) addr) target.machine) q
    rw [memory_store_view target.machine size dst base addr plain scalar q valid.1]
    exact invariant.meaning.targetData q valid

end STune.Split.Control
