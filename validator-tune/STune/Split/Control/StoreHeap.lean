import STune.Split.Control.RowFrame
import STune.Split.Control.ScalarOps

/-!
[inferred] A routed ordinary store preserves data equality at its actual
common address. Source provenance protects each real saved-link cell.
-- @ref LLP 0002.003#34-producers — preserve the control heap through actual routed stores.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle SPromote.Context.proposal

theorem ordinary_store_heap (run : Run) (index : Nat) (bound : index < 6027)
    (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (size : Arm64.Size) (rt rn dst base : Fin 31) (off : Addr) (addr : Address)
    (plain : plainMode addr) (scalar : size ≠ .q)
    (actual : Certificate.source index = .memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset off))
    (chosen : selected index = some (.memory false size (Recipe.reg dst) (Recipe.reg base) addr))
    (addresses : (Arm64.address source.machine (Recipe.reg rn) (.offset off)).1 =
      (Arm64.address target.machine (Recipe.reg base) addr).1)
    (values : source.machine.x rt = target.machine.x dst)
    (outside : SPromote.Scope.Outside run.a.frames SPromote.Context.links (source.machine.x rn+off) size.bytes) :
    Heap run (Word.exec (Certificate.source index) source) (optional (selected index) target) := by
  have bytes := common_store_bytes (readByte run.a) source target size rt rn dst base (.offset off) addr
    trivial plain scalar heap.bytes addresses values
  have leftOutside : ∀ address count,
      (address,count) ∈ Arm64.Conformance.stores (.memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset off)) source.machine →
      SPromote.Scope.Outside run.a.frames SPromote.Context.links address count := by
    intro address count stored
    simp only [Arm64.Conformance.stores,Arm64.address,Recipe.read_reg,List.mem_singleton,Prod.mk.injEq] at stored
    rcases stored with ⟨rfl,rfl⟩
    exact outside
  have rightOutside : ∀ address count,
      (address,count) ∈ Arm64.Conformance.stores (.memory false size (Recipe.reg dst) (Recipe.reg base) addr) target.machine →
      SPromote.Scope.Outside run.a.frames SPromote.Context.links address count := by
    intro address count stored
    simp only [Arm64.Conformance.stores,List.mem_singleton,Prod.mk.injEq] at stored
    rcases stored with ⟨rfl,rfl⟩
    rw [←addresses]
    simpa only [Arm64.address,Recipe.read_reg] using outside
  have words : LinkWords run.a.frames (ReturnOrigin run)
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset off)) source)
      (Word.exec (.memory false size (Recipe.reg dst) (Recipe.reg base) addr) target) := by
    apply link_words_frame run.a.frames (ReturnOrigin run) source target _ _ heap.words
    · intro offset member byte small
      exact link_slot_frame run.a.frames source _ leftOutside offset member byte small
    · intro offset member byte small
      exact (link_slot_frame run.a.frames target _ rightOutside offset member byte small).1
  apply heap_advance run index bound source target heap
  · rw [actual,chosen]
    exact bytes
  · rw [actual,chosen]
    change ReturnOrigin run
      ((Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset off)) source.machine).x 30)
      ((Arm64.exec (.memory false size (Recipe.reg dst) (Recipe.reg base) addr) target.machine).x 30)
    rw [memory_link source.machine false size rt rn (.offset off) trivial scalar (by intro impossible; cases impossible),
      memory_link target.machine false size dst base addr plain scalar (by intro impossible; cases impossible)]
    exact heap.link
  · rw [actual,chosen]
    exact words

end STune.Split.Control
