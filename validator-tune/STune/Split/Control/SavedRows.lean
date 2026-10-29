import STune.Split.Control.RowFrame
import STune.Split.Control.ScalarOps
import STune.Split.Control.MemoryForms

/-!
[inferred] Saved LR loads use the initialized source cell's code-origin
relation. Saved stores retain that relation without equating pointer bits.
-- @ref LLP 0002.003#34-producers — lift actual link memory operations separately from scalar loads.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle SPromote.Context.proposal

theorem loaded_link (state : Arm64.State) (frame off : Addr) (base : state.x 6 = frame) :
    (Arm64.exec (.memory true .x 30 6 (.offset off)) state).x 30 = state.mem.readLE (frame+off) 8 := by
  have value := Recipe.load_offset state .x (30 : Fin 31) (6 : Fin 31) off (by decide)
  rw [show Recipe.reg (30 : Fin 31) = (30 : Reg) from rfl,
    show Recipe.reg (6 : Fin 31) = (6 : Reg) from rfl] at value
  rw [value]
  change (state.mem.readLE (state.x 6+off) 8).setWidth 64 = state.mem.readLE (frame+off) 8
  rw [base,BitVec.setWidth_eq]

theorem row_saved_load (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (off : Addr)
    (actual : Certificate.source cursor.index = .memory true .x 30 6 (.offset off))
    (member : off.toNat ∈ SPromote.Context.links)
    (initialized : source.initialized (run.a.frames+off) = true) (after : Symbolic.Pair)
    (result : after = ⟨update cursor.before.source 30 (atom 2 cursor.index 0),
      update cursor.before.target 30 (atom 2 cursor.index 0)⟩) :
    CoreResult run cursor.index source target invariant.meaning.environment after := by
  cases result
  have chosen := selected_saved cursor.index cursor.bounds.2.2 true off actual
  have relation : ReturnOrigin run (source.machine.mem.readLE (run.a.frames+off) 8)
      (target.machine.mem.readLE (run.a.frames+off) 8) := by
    have known := invariant.heap.words off.toNat member (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using initialized)
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using known
  refine ⟨?_,?_,?_⟩
  · apply no_stores_heap run cursor.index cursor.bounds.2.2 source target invariant.heap
    · rw [actual]; rfl
    · intro instruction found
      have equal := Option.some.inj (chosen.symm.trans found)
      cases equal
      rfl
    · rw [actual,chosen]
      change ReturnOrigin run
        ((Arm64.exec (.memory true .x 30 6 (.offset off)) source.machine).x 30)
        ((Arm64.exec (.memory true .x 30 6 (.offset off)) target.machine).x 30)
      rw [loaded_link source.machine run.a.frames off invariant.heap.sourceBase,
        loaded_link target.machine run.a.frames off invariant.heap.targetBase]
      exact relation
  · rw [actual]
    exact load_fixed_data cursor.before.source invariant.meaning.environment source.machine invariant.meaning.sourceData cursor.index .x (30 : Fin 31) (6 : Fin 31) (.offset off) trivial (by decide) (by intro impossible; exact False.elim (impossible rfl))
  · rw [chosen]
    exact load_fixed_data cursor.before.target invariant.meaning.environment target.machine invariant.meaning.targetData cursor.index .x (30 : Fin 31) (6 : Fin 31) (.offset off) trivial (by decide) (by intro impossible; exact False.elim (impossible rfl))

theorem row_saved_store (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (off : Addr)
    (actual : Certificate.source cursor.index = .memory false .x 30 6 (.offset off))
    (alignment : off.toNat%8 = 0) (bound : off.toNat+8 ≤ 25904)
    (member : off.toNat ∈ SPromote.Context.links) :
    CoreResult run cursor.index source target invariant.meaning.environment cursor.before := by
  have chosen := selected_saved cursor.index cursor.bounds.2.2 false off actual
  let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
  have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
  have encoded : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have words := link_words_store run.a.frames (ReturnOrigin run) source target slot
    invariant.heap.sourceBase invariant.heap.targetBase run.entry.frameNoWrap invariant.heap.words invariant.heap.link
  rw [encoded] at words
  have bytes := saved_store_bytes run source target off member invariant.heap.sourceBase invariant.heap.targetBase invariant.heap.bytes
  refine ⟨heap_advance run cursor.index cursor.bounds.2.2 source target invariant.heap ?_ ?_ ?_,?_,?_⟩
  · rw [actual,chosen]
    exact bytes
  · rw [actual,chosen]
    change ReturnOrigin run
      ((Arm64.exec (.memory false .x 30 6 (.offset off)) source.machine).x 30)
      ((Arm64.exec (.memory false .x 30 6 (.offset off)) target.machine).x 30)
    have left := memory_link source.machine false .x (30 : Fin 31) (6 : Fin 31) (.offset off) trivial (by decide) (by intro impossible; cases impossible)
    have right := memory_link target.machine false .x (30 : Fin 31) (6 : Fin 31) (.offset off) trivial (by decide) (by intro impossible; cases impossible)
    rw [show Recipe.reg (30 : Fin 31) = (30 : Reg) from rfl,
      show Recipe.reg (6 : Fin 31) = (6 : Reg) from rfl] at left right
    rw [left,right]
    exact invariant.heap.link
  · rw [actual,chosen]
    exact words
  · rw [actual]
    intro q valid
    change (cursor.before.source q).eval invariant.meaning.environment = view (Arm64.exec (.memory false .x 30 6 (.offset off)) source.machine) q
    have value := memory_store_view source.machine .x (30 : Fin 31) (6 : Fin 31) (.offset off) trivial (by decide) q valid.1
    rw [show Recipe.reg (30 : Fin 31) = (30 : Reg) from rfl,
      show Recipe.reg (6 : Fin 31) = (6 : Reg) from rfl] at value
    rw [value]
    exact invariant.meaning.sourceData q valid
  · rw [chosen]
    intro q valid
    change (cursor.before.target q).eval invariant.meaning.environment = view (Arm64.exec (.memory false .x 30 6 (.offset off)) target.machine) q
    have value := memory_store_view target.machine .x (30 : Fin 31) (6 : Fin 31) (.offset off) trivial (by decide) q valid.1
    rw [show Recipe.reg (30 : Fin 31) = (30 : Reg) from rfl,
      show Recipe.reg (6 : Fin 31) = (6 : Reg) from rfl] at value
    rw [value]
    exact invariant.meaning.targetData q valid

end STune.Split.Control
