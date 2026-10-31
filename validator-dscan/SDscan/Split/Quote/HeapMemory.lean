import SDscan.Split.Quote.Source
import SClean.MemoryEquality

/-! [inferred] A byte relation accommodates the different immutable image
bytes, while keeping arbitrary caller storage and the shared constant pool
equal. Common stores preserve it without disjointness assumptions.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — transport real memory and initialized ghosts.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def commonByte (a : EntryInput) (address : Addr) : Prop :=
  ¬ InsideImage (before 2).words a.imageBase address ∨
    ∃ i, i < 312 ∧ address = a.imageBase+24108+BitVec.ofNat 64 i

def CommonMemory (a : EntryInput) (s t : Mem) : Prop := ∀ address, commonByte a address → s address = t address

theorem common_store (a : EntryInput) (s t : Mem) (same : CommonMemory a s t)
    (address : Addr) (bytes : Nat) (value : BitVec (8*bytes)) :
    CommonMemory a (s.writeLE address bytes value) (t.writeLE address bytes value) :=
  SPromote.PrivateMemory.common_store (commonByte a) s t same address bytes value

theorem common_read (a : EntryInput) (s t : Mem) (same : CommonMemory a s t)
    (address : Addr) (bytes : Nat) (scope : ∀ i, i < bytes → commonByte a (address+BitVec.ofNat 64 i)) :
    s.readLE address bytes = t.readLE address bytes :=
  Lower.readLE_congr s t address bytes (fun i hi => same _ (scope i hi))

theorem allowed_congr (s t : FragmentV1Machine.State)
    (regions : s.entry.regions = t.entry.regions) (ghosts : s.initialized = t.initialized) (event : Lower.Access) :
    FragmentV1Machine.AccessAllowed s event ↔ FragmentV1Machine.AccessAllowed t event := by
  simp only [FragmentV1Machine.AccessAllowed,regions,ghosts]

theorem initial_outside (run : Run 2) (address : Addr)
    (outside : ¬ InsideImage (before 2).words run.a.imageBase address) :
    (sourceInitial run).machine.mem address = run.target.machine.mem address := by
  change Overlay (before 2).toArtifact run.a.imageBase run.target.machine.mem address = _
  unfold Overlay
  exact if_neg outside

theorem pool_tail_equal : (before 2).words.drop 6027 = (after 2).words.drop 6027 := by decide +kernel

theorem common_pool (base : Addr) (s t : Mem)
    (sourcePlaced : Placed (before 2).words base s) (targetPlaced : Placed (after 2).words base t)
    (i : Nat) (bound : i < 312) : s (base+24108+BitVec.ofNat 64 i) = t (base+24108+BitVec.ofNat 64 i) := by
  have leftBound : 6027+i/4 < (before 2).words.length := by rw [show (before 2).words.length = 6105 from word_count 2]; omega
  have rightBound : 6027+i/4 < (after 2).words.length := by rw [show (after 2).words.length = 6105 from word_count 3]; omega
  have same := congrArg (fun words : List (BitVec 32) => words[i/4]?) pool_tail_equal
  simp only [List.getElem?_drop,List.getElem?_eq_getElem leftBound,List.getElem?_eq_getElem rightBound,Option.some.injEq] at same
  have left := SClean.Split.Control.placed_byte _ base s sourcePlaced _ leftBound (i%4) (Nat.mod_lt _ (by decide))
  have right := SClean.Split.Control.placed_byte _ base t targetPlaced _ rightBound (i%4) (Nat.mod_lt _ (by decide))
  have address : base+BitVec.ofNat 64 (4*(6027+i/4))+BitVec.ofNat 64 (i%4) = base+24108+BitVec.ofNat 64 i := by
    have numeric : 4*(6027+i/4)+i%4 = 24108+i := by omega
    rw [BitVec.add_assoc,←BitVec.ofNat_add,numeric,BitVec.ofNat_add,←BitVec.add_assoc]
    rfl
  rw [address,same] at left
  rw [address] at right
  exact left.trans right.symm

theorem initial_common (run : Run 2) : CommonMemory run.a (sourceInitial run).machine.mem run.target.machine.mem := by
  intro address member
  rcases member with outside | ⟨i,bound,rfl⟩
  · exact initial_outside run address outside
  · exact common_pool run.a.imageBase _ _ (Reference.artifact 2 run.a run.target run.entry).placed run.entry.placed i bound

theorem initial_ghosts (run : Run 2) : (sourceInitial run).initialized = run.target.initialized :=
  run.machine.2.1.symm

#print axioms initial_common
end SDscan.Split.Quote
