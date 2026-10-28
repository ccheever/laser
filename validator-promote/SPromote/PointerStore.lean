import SPromote.PointerSound
import SPromote.BorrowedFacts
import SPromote.Scope

/-!
[inferred] Pointer-containing slots are distinct from borrowed scalar cells.
Public writes miss the private arena; borrowed writes miss those pointer slots.
-- @ref LLP 0002.003#118-s4-the-route — retain checked pointer origins through unchanged memory stores.
-/
namespace SPromote.PointerStore
open Validator Showcase.FragmentV1 Lower.FragmentV1 Pointers
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem name (facts : Facts) (names : facts.known.all (fun pair => allowed pair.1) = true)
    (location tag : Nat) (found : Abstract.lookup location facts.known = some tag) :
    location < 31 ∨ 100000 ≤ location ∧ (location-100000)%8 = 0 ∧
      location-100000+8 ≤ 25904 ∧ location-100000 ∉ Context.proposal.taken := by
  have member := AbstractSound.lookup_member location tag facts.known found
  have valid := List.all_eq_true.mp names (location,tag) member
  simp only [allowed,Bool.or_eq_true,Bool.and_eq_true,decide_eq_true_eq,Bool.not_eq_true] at valid
  rcases valid with physical | ⟨⟨⟨lower,aligned⟩,bound⟩,outside⟩
  · exact Or.inl physical
  · exact Or.inr ⟨lower,aligned,bound,ShapeSound.not_contains _ _ outside⟩

theorem write_memory (frame code : Addr) (facts : Facts) (state : Arm64.State)
    (address : Addr) (bytes : Nat) (value : BitVec (8*bytes))
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (names : facts.known.all (fun pair => allowed pair.1) = true)
    (classified : AccessClass.Classified frame code Context.proposal.taken ⟨false,address,bytes⟩)
    (holds : Holds frame facts state) : Holds frame facts {state with mem := state.mem.writeLE address bytes value} := by
  rcases classified with data | ⟨word,offset,member,pointer⟩
  · intro location tag known
    rw [MemoryMachine.view_public_write frame 3238 state address bytes value
      (AccessClass.data_outside frame code address bytes nowrap data)]
    exact holds location tag known
  · change bytes = 8 at word
    subst bytes
    change address = frame+BitVec.ofNat 64 offset at pointer
    obtain ⟨borrowed,offsetValue,_fixed,_notLink⟩ := BorrowedFacts.slot offset member
    intro location tag known
    have old := holds location tag known
    rcases name facts names location tag known with physical | ⟨lower,aligned,bound,outside⟩
    · simpa only [WordView.view,physical,↓reduceDIte] using old
    · let slot : Fin 3238 := ⟨(location-100000)/8,by omega⟩
      have locationValue : location = 100000+8*slot.val := by dsimp [slot]; omega
      have different : borrowed ≠ slot := by
        intro equal
        apply outside
        have same : location-100000 = offset := by rw [locationValue,offsetValue,equal]; omega
        exact same.symm ▸ member
      rw [←old]
      change WordView.view 3238 frame {state with mem := state.mem.writeLE address 8 value} location = WordView.view 3238 frame state location
      rw [locationValue,WordView.slot,WordView.slot,pointer,offsetValue]
      exact PrivateMemory.read_other_slot frame 3238 state.mem nowrap borrowed slot different value

theorem store (frame code : Addr) (facts : Facts) (state : Arm64.State) (size : Arm64.Size)
    (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (names : facts.known.all (fun pair => allowed pair.1) = true)
    (classified : AccessClass.Classified frame code Context.proposal.taken ⟨false,state.x base+offset,size.bytes⟩)
    (holds : Holds frame facts state) :
    PointerSound.After frame facts (.store size input base offset) state
      (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) := by
  change Holds frame facts (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) state)
  rw [Recipe.store_offset _ _ _ _ _ scalar]
  exact write_memory frame code facts state _ _ _ nowrap names classified holds

#print axioms write_memory
#print axioms store
end SPromote.PointerStore
