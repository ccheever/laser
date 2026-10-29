import SClean.Split.Memory.ReplayLinks
import STune.Sound

/-!
[observed] The slot-byte proof below is adapted from
SClean/Split/Memory/ReplayLinks.lean. [inferred] Parameterizing its relation
retains the same actual load/store proof for the new shrinking coordinates.
-- @ref LLP 0002.003#34-producers — transport saved links without equating code addresses.
-/
namespace STune.Split.Values.Links
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def sourceOrigin (base host : Addr) (tag : Nat) : Addr :=
  if tag = 0 then host else base+BitVec.ofNat 64 (4*tag)

def targetOrigin (base host : Addr) (tag : Nat) : Addr :=
  if tag = 0 then host else base+BitVec.ofNat 64 (4*Certificate.point tag)

def Tagged (base host left right : Addr) : Prop :=
  ∃ tag, tag ≤ 6027 ∧ left = sourceOrigin base host tag ∧ right = targetOrigin base host tag

def LinkPairs (frame : Addr) (relation : Addr → Addr → Prop)
    (source target : FragmentV1Machine.State) : Prop :=
  ∀ offset ∈ SPromote.Context.links,
    source.initialized (frame+BitVec.ofNat 64 offset) = true →
      relation (source.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8)
        (target.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8)

theorem private_store_other (frame : Addr) (source : FragmentV1Machine.State)
    (input : Fin 31) (slot other : Fin 3238) (different : other ≠ slot)
    (frameBase : source.machine.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (byte : Nat) (bound : byte < 8) :
    (Word.exec (.memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.mem
        (frame+BitVec.ofNat 64 (8*other.val)+BitVec.ofNat 64 byte) =
      source.machine.mem (frame+BitVec.ofNat 64 (8*other.val)+BitVec.ofNat 64 byte) ∧
    (Word.exec (.memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).initialized
        (frame+BitVec.ofNat 64 (8*other.val)+BitVec.ofNat 64 byte) =
      source.initialized (frame+BitVec.ofNat 64 (8*other.val)+BitVec.ofNat 64 byte) := by
  apply SPromote.MemoryFrame.exec_frame
    (fun address => address = frame+BitVec.ofNat 64 (8*other.val)+BitVec.ofNat 64 byte)
    _ source ?_ _ rfl
  intro location same address bytes stored written writtenBound
  subst location
  simp only [Arm64.Conformance.stores,Arm64.address,Arm64.Size.bytes,List.mem_singleton,
    Prod.mk.injEq,show source.machine.readX 6 true = source.machine.x 6 from rfl,frameBase] at stored
  rcases stored with ⟨rfl,rfl⟩
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
    SPromote.PrivateMemory.slot_bytes_disjoint frame 3238 nowrap other slot different
      byte written bound writtenBound

theorem private_link_store (frame : Addr) (relation : Addr → Addr → Prop)
    (source target : FragmentV1Machine.State) (slot : Fin 3238)
    (sourceBase : source.machine.x 6 = frame) (targetBase : target.machine.x 6 = frame)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (pairs : LinkPairs frame relation source target)
    (link : relation (source.machine.x 30) (target.machine.x 30)) :
    LinkPairs frame relation
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source)
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target) := by
  intro offset member initialized
  by_cases same : offset = 8*slot.val
  · rw [same]
    have left := SPromote.Ghost.spilled_value source.machine (30 : Fin 31) (8*slot.val)
    have right := SPromote.Ghost.spilled_value target.machine (30 : Fin 31) (8*slot.val)
    rw [sourceBase,show Recipe.reg (30 : Fin 31) = (30 : Arm64.Reg) from rfl] at left
    rw [targetBase,show Recipe.reg (30 : Fin 31) = (30 : Arm64.Reg) from rfl] at right
    change relation ((Arm64.exec _ source.machine).mem.readLE _ 8)
      ((Arm64.exec _ target.machine).mem.readLE _ 8)
    rw [left,right]
    exact link
  · have bounds := SPromote.ProtectedMemory.link_bounds offset member
    let other : Fin 3238 := ⟨offset/8,by omega⟩
    have otherOffset : 8*other.val = offset := by dsimp [other]; omega
    have different : other ≠ slot := by
      intro equal
      exact same (by rw [←otherOffset,equal])
    have left := fun byte bound => private_store_other frame source 30 slot other different sourceBase nowrap byte bound
    have right := fun byte bound => private_store_other frame target 30 slot other different targetBase nowrap byte bound
    simp only [show Recipe.reg (30 : Fin 31) = (30 : Arm64.Reg) from rfl] at left right
    have first : (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).initialized
        (frame+BitVec.ofNat 64 offset) = source.initialized (frame+BitVec.ofNat 64 offset) := by
      have first := (left 0 (by decide)).2
      rw [otherOffset] at first
      have zero : frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 0 = frame+BitVec.ofNat 64 offset := by bv_omega
      rw [zero] at first
      exact first
    have before := pairs offset member (first.symm.trans initialized)
    have sourceWord : (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.mem.readLE
        (frame+BitVec.ofNat 64 offset) 8 = source.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
      apply Lower.readLE_congr
      intro byte bound
      simpa only [otherOffset] using (left byte bound).1
    have targetWord : (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target).machine.mem.readLE
        (frame+BitVec.ofNat 64 offset) 8 = target.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
      apply Lower.readLE_congr
      intro byte bound
      simpa only [otherOffset] using (right byte bound).1
    rw [sourceWord,targetWord]
    exact before

theorem private_link_load (frame : Addr) (relation : Addr → Addr → Prop)
    (source target : FragmentV1Machine.State) (slot : Fin 3238)
    (sourceBase : source.machine.x 6 = frame) (targetBase : target.machine.x 6 = frame)
    (member : 8*slot.val ∈ SPromote.Context.links)
    (pairs : LinkPairs frame relation source target)
    (initialized : source.initialized (frame+BitVec.ofNat 64 (8*slot.val)) = true) :
    relation
      ((Word.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.x 30)
      ((Word.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target).machine.x 30) := by
  have before := pairs (8*slot.val) member initialized
  have value (state : Arm64.State) (base : state.x 6 = frame) :
      (Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state).x 30 =
        state.mem.readLE (frame+BitVec.ofNat 64 (8*slot.val)) 8 := by
    rw [show (30 : Arm64.Reg) = Recipe.reg (30 : Fin 31) from rfl,
      show (6 : Arm64.Reg) = Recipe.reg (6 : Fin 31) from rfl,
      Recipe.load_offset state .x 30 6 _ (by decide)]
    simp only [Arm64.Size.bytes,BitVec.setWidth_eq,Recipe.write_reg_same,base]
  change relation
    ((Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source.machine).x 30)
    ((Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target.machine).x 30)
  rw [value source.machine sourceBase,value target.machine targetBase]
  exact before

theorem link_pairs_outside (frame : Addr) (relation : Addr → Addr → Prop)
    (source target : FragmentV1Machine.State) (left right : Arm64.Instr)
    (pairs : LinkPairs frame relation source target)
    (sourceOutside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores left source.machine →
      SPromote.Scope.Outside frame SPromote.Context.links address bytes)
    (targetOutside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores right target.machine →
      SPromote.Scope.Outside frame SPromote.Context.links address bytes) :
    LinkPairs frame relation (Word.exec left source) (Word.exec right target) := by
  intro offset member initialized
  have first : (Word.exec left source).initialized (frame+BitVec.ofNat 64 offset) =
      source.initialized (frame+BitVec.ofNat 64 offset) := by
    have first := (SClean.Split.Memory.Replay.link_byte_frame frame source left sourceOutside offset member 0 (by decide)).2
    have zero : frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 0 = frame+BitVec.ofNat 64 offset := by bv_omega
    rw [zero] at first
    exact first
  have before := pairs offset member (first.symm.trans initialized)
  have sourceWord : (Word.exec left source).machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 =
      source.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
    apply Lower.readLE_congr
    intro byte bound
    exact (SClean.Split.Memory.Replay.link_byte_frame frame source left sourceOutside offset member byte bound).1
  have targetWord : (Word.exec right target).machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 =
      target.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
    apply Lower.readLE_congr
    intro byte bound
    exact (SClean.Split.Memory.Replay.link_byte_frame frame target right targetOutside offset member byte bound).1
  rw [sourceWord,targetWord]
  exact before

theorem sequential (base : Addr) (index : Nat) (bound : index < 6027)
    (kept : Certificate.kept index = true) :
    (base+BitVec.ofNat 64 (4*Certificate.point index))+4 =
      base+BitVec.ofNat 64 (4*Certificate.point (index+1)) := by
  rw [Sound.step index bound,kept]
  simp only [↓reduceIte,Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  rfl

theorem call_tagged (base host : Addr) (source target : Arm64.State) (index : Nat)
    (bound : index < 6027) (kept : Certificate.kept index = true)
    (left : source.pc = base+BitVec.ofNat 64 (4*index))
    (right : target.pc = base+BitVec.ofNat 64 (4*Certificate.point index)) :
    Tagged base host (source.pc+4) (target.pc+4) := by
  refine ⟨index+1,by omega,?_,?_⟩
  · simp only [sourceOrigin,show index+1 ≠ 0 by omega,↓reduceIte,left,
      Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
    rfl
  · simp only [targetOrigin,show index+1 ≠ 0 by omega,↓reduceIte,right]
    exact sequential base index bound kept

#print axioms private_link_store
#print axioms private_link_load
#print axioms call_tagged
end STune.Split.Values.Links
