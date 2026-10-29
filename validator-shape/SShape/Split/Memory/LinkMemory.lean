import SShape.Split.Memory.Links

/-!
[inferred] Executed loads and stores preserve the numerical return-address
relation. Only initialized source words are read into LR; other stores frame
all protected slots at the byte and ghost levels.
-- @ref LLP 0002.003#34-producers — interpret the actual saved-link load/store protocol.
-/
namespace SShape.Split.Memory.Links
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem outside (run : Run) (source target : FragmentV1Machine.State) (left right : Instr)
    (related : Related run source target)
    (leftLink : (Arm64.exec left source.machine).x 30 = source.machine.x 30)
    (rightLink : (Arm64.exec right target.machine).x 30 = target.machine.x 30)
    (leftOutside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores left source.machine →
      ∀ byte, byte < bytes → OutsideLinks run.a.frames (address+BitVec.ofNat 64 byte))
    (rightOutside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores right target.machine →
      ∀ byte, byte < bytes → OutsideLinks run.a.frames (address+BitVec.ofNat 64 byte)) :
    Related run (Word.exec left source) (Word.exec right target) := by
  have framed (state : FragmentV1Machine.State) (instruction : Instr)
      (separate : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
        ∀ byte, byte < bytes → OutsideLinks run.a.frames (address+BitVec.ofNat 64 byte))
      (offset : Nat) (member : offset ∈ SClean.Links.proposal.links) (byte : Nat) (bound : byte < 8) :
      (Word.exec instruction state).machine.mem (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
        state.machine.mem (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
      (Word.exec instruction state).initialized (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
        state.initialized (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) := by
    apply SPromote.MemoryFrame.exec_frame
      (fun address => address = run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)
      instruction state ?_ _ rfl
    intro location same address bytes stored written writtenBound
    subst location
    simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
      ((separate address bytes stored written writtenBound) offset member byte bound).symm
  exact frame run source target _ _ related leftLink rightLink
    (framed source left leftOutside)
    (fun offset member byte bound => (framed target right rightOutside offset member byte bound).1)

theorem no_stores (run : Run) (source target : FragmentV1Machine.State) (left right : Instr)
    (related : Related run source target)
    (leftLink : (Arm64.exec left source.machine).x 30 = source.machine.x 30)
    (rightLink : (Arm64.exec right target.machine).x 30 = target.machine.x 30)
    (leftEmpty : Arm64.Conformance.stores left source.machine = [])
    (rightEmpty : Arm64.Conformance.stores right target.machine = []) :
    Related run (Word.exec left source) (Word.exec right target) := by
  apply outside run source target left right related leftLink rightLink
  · intro address bytes member
    rw [leftEmpty] at member
    contradiction
  · intro address bytes member
    rw [rightEmpty] at member
    contradiction

theorem store_other (run : Run) (source : FragmentV1Machine.State) (slot : Fin 3238)
    (base : source.machine.x 6 = run.a.frames) (offset : Nat)
    (member : offset ∈ SClean.Links.proposal.links) (different : offset ≠ 8*slot.val) :
    ∀ byte, byte < 8 →
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.mem
        (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
          source.machine.mem (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).initialized
        (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
          source.initialized (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) := by
  have bounds : offset%8 = 0 ∧ offset+8 ≤ 25904 := of_decide_eq_true (List.all_eq_true.mp link_bounds offset member)
  let other : Fin 3238 := ⟨offset/8,by omega⟩
  have otherOffset : 8*other.val = offset := by dsimp [other]; omega
  have separate : other ≠ slot := by
    intro equal
    apply different
    rw [←otherOffset,equal]
  intro byte bound
  apply SPromote.MemoryFrame.exec_frame
    (fun address => address = run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)
    _ source ?_ _ rfl
  intro location same address bytes stored written writtenBound
  subst location
  simp only [Arm64.Conformance.stores,Arm64.address,Arm64.Size.bytes,List.mem_singleton,Prod.mk.injEq,
    show source.machine.readX 6 true = source.machine.x 6 from rfl,base] at stored
  rcases stored with ⟨rfl,rfl⟩
  rw [←otherOffset]
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
    SPromote.PrivateMemory.slot_bytes_disjoint run.a.frames 3238 run.entry.frameNoWrap other slot separate
      byte written bound writtenBound

theorem save (run : Run) (source target : FragmentV1Machine.State) (slot : Fin 3238)
    (sourceBase : source.machine.x 6 = run.a.frames) (targetBase : target.machine.x 6 = run.a.frames)
    (related : Related run source target) :
    Related run
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source)
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target) := by
  refine ⟨related.link,?_⟩
  intro offset member initialized
  by_cases same : offset = 8*slot.val
  · rw [same]
    have left := SPromote.Ghost.spilled_value source.machine (30 : Fin 31) (8*slot.val)
    have right := SPromote.Ghost.spilled_value target.machine (30 : Fin 31) (8*slot.val)
    rw [sourceBase] at left
    rw [targetBase] at right
    rw [show Recipe.reg (30 : Fin 31) = (30 : Reg) from rfl] at left right
    change Pair run ((Arm64.exec _ source.machine).mem.readLE _ 8) ((Arm64.exec _ target.machine).mem.readLE _ 8)
    rw [left,right]
    exact related.link
  · have left := store_other run source slot sourceBase offset member same
    have right := store_other run target slot targetBase offset member same
    have first := (left 0 (by decide)).2
    rw [show run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 0 =
      run.a.frames+BitVec.ofNat 64 offset by bv_omega] at first
    have before := related.words offset member (first.symm.trans initialized)
    have leftWord := Lower.readLE_congr _ _ (run.a.frames+BitVec.ofNat 64 offset) 8
      (fun byte bound => (left byte bound).1)
    have rightWord := Lower.readLE_congr _ _ (run.a.frames+BitVec.ofNat 64 offset) 8
      (fun byte bound => (right byte bound).1)
    rw [leftWord,rightWord]
    exact before

theorem restore (run : Run) (source target : FragmentV1Machine.State) (slot : Fin 3238)
    (sourceBase : source.machine.x 6 = run.a.frames) (targetBase : target.machine.x 6 = run.a.frames)
    (member : 8*slot.val ∈ SClean.Links.proposal.links)
    (initialized : source.initialized (run.a.frames+BitVec.ofNat 64 (8*slot.val)) = true)
    (related : Related run source target) :
    Related run
      (Word.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source)
      (Word.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target) := by
  have word := related.words (8*slot.val) member initialized
  refine ⟨?_,?_⟩
  · change Pair run
      ((Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source.machine).x 30)
      ((Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target.machine).x 30)
    rw [show (30 : Reg) = Recipe.reg (30 : Fin 31) from rfl,
      show (6 : Reg) = Recipe.reg (6 : Fin 31) from rfl,
      Recipe.load_offset target.machine .x 30 6 _ (by decide),
      Recipe.load_offset source.machine .x 30 6 _ (by decide),sourceBase,targetBase]
    simpa only [Arm64.State.writeX,Recipe.reg_toNat,show (30 : Fin 31).val = 30 from rfl,
      show (30 : Nat) < 31 by decide,↓reduceDIte,↓reduceIte,Size.bytes,BitVec.setWidth_eq] using word
  · intro offset present after
    have frame := SPromote.MemoryFrame.no_stores (fun _ => True)
      (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source rfl
      (run.a.frames+BitVec.ofNat 64 offset) trivial
    exact related.words offset present (frame.2.symm.trans after)

#print axioms outside
#print axioms save
#print axioms restore
end SShape.Split.Memory.Links
