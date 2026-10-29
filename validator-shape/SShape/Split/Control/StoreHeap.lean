import SShape.Split.Control.MemoryData
import SShape.Split.Control.Saved

/-! [inferred] Common ordinary stores share their actual payloads and protect
saved-link cells by source provenance. Saved LR stores instead write the two
related code origins into the same protected slot.
-- @ref LLP 0002.003#34-producers — preserve actual control memory through stores.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem ordinary_store_words (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (addresses : (Arm64.address source.machine (Recipe.reg rn) mode).1 = (Arm64.address target.machine (Recipe.reg rn) mode).1)
    (outside : SPromote.Scope.Outside run.a.frames SPromote.Context.links (Arm64.address source.machine (Recipe.reg rn) mode).1 size.bytes) :
    STune.Split.Control.LinkWords run.a.frames (ReturnOrigin run)
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source)
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target) := by
  have leftOutside : ∀ address bytes,
      (address,bytes) ∈ Arm64.Conformance.stores (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine →
      SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes := by
    intro address bytes stored
    simp only [Arm64.Conformance.stores,List.mem_singleton,Prod.mk.injEq] at stored
    rcases stored with ⟨rfl,rfl⟩
    exact outside
  have rightOutside : ∀ address bytes,
      (address,bytes) ∈ Arm64.Conformance.stores (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target.machine →
      SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes := by
    intro address bytes stored
    simp only [Arm64.Conformance.stores,List.mem_singleton,Prod.mk.injEq] at stored
    rcases stored with ⟨rfl,rfl⟩
    rw [←addresses]
    exact outside
  apply STune.Split.Control.link_words_frame _ _ source target _ _ heap.words
  · intro offset member byte bound
    exact STune.Split.Control.link_slot_frame _ source _ leftOutside offset member byte bound
  · intro offset member byte bound
    exact (STune.Split.Control.link_slot_frame _ target _ rightOutside offset member byte bound).1

 theorem ordinary_store_heap (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (size : Arm64.Size) (rt rn : Fin 31) (mode : Address) (plain : STune.Split.Control.plainMode mode) (scalar : size ≠ .q)
    (leftLocated : Word.Located STune.tunedImage [.memory false size (Recipe.reg rt) (Recipe.reg rn) mode] source)
    (rightLocated : Word.Located shapedImage [.memory false size (Recipe.reg rt) (Recipe.reg rn) mode] target)
    (addresses : (Arm64.address source.machine (Recipe.reg rn) mode).1 = (Arm64.address target.machine (Recipe.reg rn) mode).1)
    (values : source.machine.x rt = target.machine.x rt)
    (outside : SPromote.Scope.Outside run.a.frames SPromote.Context.links (Arm64.address source.machine (Recipe.reg rn) mode).1 size.bytes) :
    Heap run (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source)
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target) := by
  apply heap_advance run source target heap _ _ leftLocated rightLocated
  · exact STune.Split.Control.common_store_bytes (readByte run.a) source target size rt rn rt rn mode mode
      plain plain scalar heap.bytes addresses values
  · change ReturnOrigin run ((Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine).x 30) ((Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target.machine).x 30)
    rw [store_register source.machine size rt rn mode plain scalar (30 : Fin 31),
      store_register target.machine size rt rn mode plain scalar (30 : Fin 31)]
    exact heap.link
  · exact ordinary_store_words run source target heap size rt rn mode addresses outside

 theorem saved_store_bytes (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (off : Addr) (member : off.toNat ∈ SPromote.Context.links) :
    BytesEqual (readByte run.a)
      (Word.exec (.memory false .x 30 6 (.offset off)) source)
      (Word.exec (.memory false .x 30 6 (.offset off)) target) := by
  obtain ⟨old,input,_target,_instructions⟩ := tuned_run run
  have leftBase : source.machine.x 6 = old.a.frames := by rw [input]; exact heap.sourceBase
  have rightBase : target.machine.x 6 = old.a.frames := by rw [input]; exact heap.targetBase
  have bytes : BytesEqual (readByte old.a) source target := by rw [input]; exact heap.bytes
  have result := STune.Split.Control.saved_store_bytes old source target off member leftBase rightBase bytes
  simpa only [input] using result

 theorem saved_store_words (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (off : Addr) (alignment : off.toNat%8 = 0) (bound : off.toNat+8 ≤ 25904) :
    STune.Split.Control.LinkWords run.a.frames (ReturnOrigin run)
      (Word.exec (.memory false .x 30 6 (.offset off)) source)
      (Word.exec (.memory false .x 30 6 (.offset off)) target) := by
  let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
  have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
  have encoded : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have result := STune.Split.Control.link_words_store run.a.frames (ReturnOrigin run) source target slot
    heap.sourceBase heap.targetBase run.entry.frameNoWrap heap.words heap.link
  rw [encoded] at result
  exact result

 theorem saved_store_heap (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (off : Addr) (alignment : off.toNat%8 = 0) (bound : off.toNat+8 ≤ 25904)
    (member : off.toNat ∈ SPromote.Context.links)
    (leftLocated : Word.Located STune.tunedImage [.memory false .x 30 6 (.offset off)] source)
    (rightLocated : Word.Located shapedImage [.memory false .x 30 6 (.offset off)] target) :
    Heap run (Word.exec (.memory false .x 30 6 (.offset off)) source)
      (Word.exec (.memory false .x 30 6 (.offset off)) target) := by
  apply heap_advance run source target heap _ _ leftLocated rightLocated
  · exact saved_store_bytes run source target heap off member
  · change ReturnOrigin run (source.machine.x 30) (target.machine.x 30)
    exact heap.link
  · exact saved_store_words run source target heap off alignment bound

end SShape.Split.Control
