import SDscan.Split.Line.LinkProtocol
import SDscan.Split.Line.ContextEffects
import SDscan.Split.Line.SourceFacts

-- @ref LLP 0002.003#34-producers — isolate the root descriptor, length and saved-link slots from ordinary data stores.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def rootSlots : List Nat := [18944,19616]
def protectedSlots : List Nat := rootSlots++SPromote.Context.links

theorem root_slots_not_links : 18944 ∉ SPromote.Context.links ∧ 19616 ∉ SPromote.Context.links := by decide +kernel

theorem root_slot_bounds (offset : Nat) (member : offset ∈ rootSlots) : offset%8 = 0 ∧ offset+8 ≤ 25904 := by
  simp only [rootSlots,List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl <;> decide

theorem outside_subset (frame address : Addr) (bytes : Nat) (before after : List Nat)
    (subset : ∀ offset ∈ after, offset ∈ before) (outside : SPromote.Scope.Outside frame before address bytes) :
    SPromote.Scope.Outside frame after address bytes := by
  intro byte bound offset member other small
  exact outside byte bound offset (subset offset member) other small

theorem direct_store_scope (frame : Addr) (state : Arm64.State) (rt : Reg) (slot : Fin 3238)
    (base : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64) (slots : List Nat)
    (aligned : ∀ offset ∈ slots, offset%8 = 0) (bounded : ∀ offset ∈ slots, offset+8 ≤ 25904)
    (ordinary : 8*slot.val ∉ slots) :
    ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores
      (.memory false .x rt 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state →
      SPromote.Scope.Outside frame slots address bytes := by
  intro address bytes member
  change (address,bytes) ∈ [(state.x 6+BitVec.ofNat 64 (8*slot.val),8)] at member
  have same := List.mem_singleton.mp member
  have addressEq : address = state.x 6+BitVec.ofNat 64 (8*slot.val) := congrArg Prod.fst same
  have bytesEq : bytes = 8 := congrArg Prod.snd same
  subst address bytes
  rw [base]
  exact SPromote.Scope.direct_slot frame 3238 slots nowrap aligned bounded slot ordinary

theorem protected_byte (frame : Addr) (slots : List Nat) (instruction : Instr) (state : FragmentV1Machine.State)
    (outside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      SPromote.Scope.Outside frame slots address bytes)
    (offset : Nat) (member : offset ∈ slots) (byte : Nat) (bound : byte < 8) :
    (Word.exec instruction state).machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
      state.machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
    (Word.exec instruction state).initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
      state.initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) := by
  apply SPromote.MemoryFrame.exec_frame (fun address => address = frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)
    instruction state ?_ _ rfl
  intro location same address bytes stored written small
  subst location
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
    ((outside address bytes stored) written small offset member byte bound).symm

theorem protected_word (frame : Addr) (slots : List Nat) (instruction : Instr) (state : FragmentV1Machine.State)
    (outside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      SPromote.Scope.Outside frame slots address bytes) (offset : Nat) (member : offset ∈ slots) :
    (Word.exec instruction state).machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 =
      state.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
  apply read_equal
  intro byte bound
  exact (protected_byte frame slots instruction state outside offset member byte bound).1

theorem home_frame_outside (run : Run 3) (instruction : Instr) (state : FragmentV1Machine.State)
    (outside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      SPromote.Scope.Outside run.a.frames rootSlots address bytes) : HomeFrame run.a instruction state.machine := by
  intro slot lower upper _assigned
  have cases : slot = 31 ∨ slot = 32 := by omega
  rcases cases with rfl | rfl
  · exact protected_word run.a.frames rootSlots instruction state outside 18944 (by simp [rootSlots])
  · exact protected_word run.a.frames rootSlots instruction state outside 19616 (by simp [rootSlots])

#print axioms protected_word
#print axioms home_frame_outside
end SDscan.Split.Line
