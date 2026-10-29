import STune.Split.Memory.Steps
import SClean.MemoryEquality
import SClean.PrivateFrame

/-!
[inferred] Live private words may be compared independently of dead spills.
A common scalar store preserves every word that was equal, including overlap;
a direct private store frames all other aligned words.
-- @ref LLP 0002.003#34-producers — retain actual word meanings across routed stores.
-/
namespace STune.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def WordEqual (frame : Addr) (offset : Nat) (source target : FragmentV1Machine.State) : Prop :=
  source.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 =
    target.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8

theorem common_store_word (frame : Addr) (offset : Nat) (source target : FragmentV1Machine.State)
    (size : Size) (leftInput leftBase rightInput rightBase : Reg) (leftMode rightMode : Address)
    (scalar : size ≠ .q) (leftPlain : plain leftMode) (rightPlain : plain rightMode)
    (address : (Arm64.address source.machine leftBase leftMode).1 =
      (Arm64.address target.machine rightBase rightMode).1)
    (payload : source.machine.readX leftInput = target.machine.readX rightInput)
    (equal : WordEqual frame offset source target) :
    WordEqual frame offset
      (Word.exec (.memory false size leftInput leftBase leftMode) source)
      (Word.exec (.memory false size rightInput rightBase rightMode) target) := by
  unfold WordEqual at equal ⊢
  change (Arm64.exec (.memory false size leftInput leftBase leftMode) source.machine).mem.readLE _ 8 =
    (Arm64.exec (.memory false size rightInput rightBase rightMode) target.machine).mem.readLE _ 8
  rw [memory_store source.machine size leftInput leftBase leftMode scalar leftPlain,
    memory_store target.machine size rightInput rightBase rightMode scalar rightPlain,address,payload]
  exact SClean.MemoryEquality.store_word _ _ _ _ equal _ _ _

theorem private_store_visible (run : Run) (source target : FragmentV1Machine.State)
    (left right : Fin 31) (slot : Fin 3238)
    (sourceBase : source.machine.x 6 = run.a.frames) (targetBase : target.machine.x 6 = run.a.frames)
    (equal : EqualOn (Visible run.a) source target) :
    EqualOn (Visible run.a)
      (Word.exec (.memory false .x (Recipe.reg left) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source)
      (Word.exec (.memory false .x (Recipe.reg right) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target) := by
  exact SClean.PrivateFrame.pair run.a run.memory run.contract source target
    (.store left slot) (.store right slot) sourceBase targetBase run.entry.frameNoWrap equal

theorem private_store_other_word (frame : Addr) (state : Arm64.State) (input : Fin 31) (slot other : Fin 3238)
    (base : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64) (different : slot ≠ other) :
    (Arm64.exec (.memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state).mem.readLE
        (frame+BitVec.ofNat 64 (8*other.val)) 8 =
      state.mem.readLE (frame+BitVec.ofNat 64 (8*other.val)) 8 := by
  rw [show (6 : Reg) = Recipe.reg (6 : Fin 31) from rfl,
    Recipe.store_offset state .x input 6 _ (by decide),base]
  exact SPromote.PrivateMemory.read_other_slot frame 3238 state.mem nowrap slot other different _

#print axioms common_store_word
#print axioms private_store_visible
end STune.Split.Memory
