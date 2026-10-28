import SPromote.ProtectedMemory
import SPromote.OriginMachine

/-!
[inferred] Ordinary scalar loads write outside the pointer-origin domain;
classified stores leave every saved pointer word unchanged.
-- @ref LLP 0002.003#118-s4-the-route — preserve LR origins through actual unchanged memory instructions.
-/
namespace SPromote.OriginMemory
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem write_memory (values : Nat → Addr) (frame : Addr) (facts : Links.Facts) (state : Arm64.State)
    (address : Addr) (bytes : Nat) (value : BitVec (8*bytes))
    (names : facts.known.all (fun pair => OriginShape.allowed pair.1) = true)
    (outside : Scope.Outside frame Context.links address bytes)
    (holds : Links.Holds values frame facts state) :
    Links.Holds values frame facts {state with mem := state.mem.writeLE address bytes value} := by
  intro location tag known
  have allowed := OriginShape.known_allowed facts names location tag known
  have old := holds location tag known
  rcases allowed with rfl | ⟨lower,member⟩
  · exact old
  · change WordView.view 3238 frame _ location = _
    rw [←old]
    unfold Links.view WordView.view
    simp only [show ¬location < 31 by omega,show location ≠ 32 by omega,↓reduceDIte,↓reduceIte]
    split
    · apply readLE_writeLE_frame
      intro byte byteBound written writtenBound
      have different := outside written writtenBound (location-100000) member byte byteBound
      simpa only [BitVec.ofNat_add,BitVec.add_assoc,ne_comm] using different
    · rfl

theorem load (values : Nat → Addr) (frame : Addr) (facts : Links.Facts) (state : Arm64.State)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (ordinary : destination.val ≠ 30)
    (names : facts.known.all (fun pair => OriginShape.allowed pair.1) = true)
    (holds : Links.Holds values frame facts state) :
    Links.Holds values frame facts (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) state) := by
  unfold Links.Holds Links.view at holds ⊢
  rw [Recipe.load_offset _ _ _ _ _ scalar,WordView.pc,WordView.write_register]
  exact OriginMachine.write_preserves values (fun q => Abstract.lookup q facts.known) _ destination.val _
    (OriginMachine.unprotected_absent facts names _ (PrivateOrigins.physical_unprotected destination ordinary)) holds

theorem store (values : Nat → Addr) (frame : Addr) (facts : Links.Facts) (state : Arm64.State)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (names : facts.known.all (fun pair => OriginShape.allowed pair.1) = true)
    (outside : Scope.Outside frame Context.links (state.x base+offset) size.bytes)
    (holds : Links.Holds values frame facts state) :
    Links.Holds values frame facts (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) state) := by
  rw [Recipe.store_offset _ _ _ _ _ scalar]
  exact write_memory values frame facts state (state.x base+offset) size.bytes _ names outside holds

theorem after (facts : Links.Facts) (row : Context.Row) (load : Bool) (size : Arm64.Size)
    (rt rn : Fin 31) (offset : Addr) (ordinary : rt.val ≠ 30) (location : Nat) :
    Links.after facts row (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) location =
      Abstract.lookup location facts.known := by
  rcases rt with ⟨rt,bound⟩
  match rt with
  | 0 => cases size <;> rfl
  | 1 => cases size <;> rfl
  | 2 => cases size <;> rfl
  | 3 => cases size <;> rfl
  | 4 => cases size <;> rfl
  | 5 => cases size <;> rfl
  | 6 => cases size <;> rfl
  | 7 => cases size <;> rfl
  | 8 => cases size <;> rfl
  | 9 => cases size <;> rfl
  | 10 => cases size <;> rfl
  | 11 => cases size <;> rfl
  | 12 => cases size <;> rfl
  | 13 => cases size <;> rfl
  | 14 => cases size <;> rfl
  | 15 => cases size <;> rfl
  | 16 => cases size <;> rfl
  | 17 => cases size <;> rfl
  | 18 => cases size <;> rfl
  | 19 => cases size <;> rfl
  | 20 => cases size <;> rfl
  | 21 => cases size <;> rfl
  | 22 => cases size <;> rfl
  | 23 => cases size <;> rfl
  | 24 => cases size <;> rfl
  | 25 => cases size <;> rfl
  | 26 => cases size <;> rfl
  | 27 => cases size <;> rfl
  | 28 => cases size <;> rfl
  | 29 => cases size <;> rfl
  | 30 => exact False.elim (ordinary rfl)
  | n+31 => omega

#print axioms load
#print axioms store
end SPromote.OriginMemory
