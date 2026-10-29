import STune.Run
import SClean.Split.Control.PoolTail
import SClean.RegionMemory

/-!
[inferred] Data bytes include private caller words, but saved link cells keep
an origin relation. The image pool and its padding are compared separately.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain real read values for control predicates.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def notLinkByte (frame address : Addr) : Prop :=
  ∀ offset ∈ SPromote.Context.links, ∀ byte, byte < 8 →
    address ≠ frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte

def dataByte (a : EntryInput) (address : Addr) : Prop :=
  SClean.MachineMemory.Ordinary a address ∧ notLinkByte a.frames address

def BytesEqual (domain : Addr → Prop) (source target : FragmentV1Machine.State) : Prop :=
  ∀ address, domain address → source.machine.mem address = target.machine.mem address

set_option maxHeartbeats 0 in
theorem pool_tail : SClean.cleanImage.words.drop 6027 = tunedImage.words.drop 6027 := by decide +kernel

theorem pool_word (index : Nat) (bound : index < 78) :
    SClean.cleanImage.words[6027+index]'(by rw [SClean.DecodeFacts.word_count]; omega) =
      tunedImage.words[6027+index]'(by rw [DecodeFacts.word_count]; omega) := by
  have same := congrArg (fun words : List (BitVec 32) => words[index]?) pool_tail
  simpa only [List.getElem?_drop,
    List.getElem?_eq_getElem (show 6027+index < SClean.cleanImage.words.length by rw [SClean.DecodeFacts.word_count]; omega),
    List.getElem?_eq_getElem (show 6027+index < tunedImage.words.length by rw [DecodeFacts.word_count]; omega),
    Option.some.injEq] using same

theorem pool_placed (base : Addr) (source target : Mem)
    (sourcePlaced : Placed SClean.cleanImage.words base source)
    (targetPlaced : Placed tunedImage.words base target) :
    ∀ i, i < 312 → source (base+BitVec.ofNat 64 24108+BitVec.ofNat 64 i) =
      target (base+BitVec.ofNat 64 24108+BitVec.ofNat 64 i) := by
  intro i bound
  have byteBound : i%4 < 4 := Nat.mod_lt _ (by decide)
  have left := SClean.Split.Control.placed_byte SClean.cleanImage.words base source sourcePlaced (6027+i/4)
    (by rw [SClean.DecodeFacts.word_count]; omega) (i%4) byteBound
  have right := SClean.Split.Control.placed_byte tunedImage.words base target targetPlaced (6027+i/4)
    (by rw [DecodeFacts.word_count]; omega) (i%4) byteBound
  rw [pool_word (i/4) (by omega)] at left
  have address : base+BitVec.ofNat 64 (4*(6027+i/4))+BitVec.ofNat 64 (i%4) =
      base+BitVec.ofNat 64 24108+BitVec.ofNat 64 i := by
    have arithmetic : 4*(6027+i/4)+i%4 = 24108+i := by omega
    rw [BitVec.add_assoc,←BitVec.ofNat_add,arithmetic,BitVec.ofNat_add,←BitVec.add_assoc]
  rw [address] at left right
  exact left.trans right.symm

theorem initial_bytes (run : Run) : BytesEqual (dataByte run.a) (Reference.state run.a run.target) run.target := by
  intro address member
  obtain ⟨region,found,inside⟩ := member.1
  exact Reference.preserve run.a run.memory run.target run.contract run.entry region found address inside

theorem initial_pool (run : Run) : ∀ i, i < 312 →
    (Reference.state run.a run.target).machine.mem (run.a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 i) =
      run.target.machine.mem (run.a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 i) :=
  pool_placed run.a.imageBase _ _ (Reference.artifact run.a run.target run.entry).placed run.entry.placed

theorem read_bytes (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (equal : BytesEqual domain source target) (address : Addr) (bytes : Nat)
    (inside : ∀ i, i < bytes → domain (address+BitVec.ofNat 64 i)) :
    source.machine.mem.readLE address bytes = target.machine.mem.readLE address bytes := by
  apply Lower.readLE_congr
  intro i bound
  exact equal _ (inside i bound)

#print axioms initial_bytes
#print axioms initial_pool
end STune.Split.Control
