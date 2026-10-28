import SPromote.Projection

/-!
[inferred] The checker's natural-number names are only an encoding of actual
scalar registers, flags and aligned eight-byte private cells. Invalid names
have no machine interpretation and must be rejected by the instance checker.
-- @ref LLP 0002.003#118-s4-the-route — connect finite placement names to the concrete Arm64 state.
-/
namespace SPromote.WordView
open Validator Showcase.FragmentV1 Lower.FragmentV1

def flagsWord (flags : Arm64.Flags) : Addr := BitVec.ofNat 64
  ((if flags.n then 8 else 0)+(if flags.z then 4 else 0)+
   (if flags.c then 2 else 0)+(if flags.v then 1 else 0))

theorem flagsWord_injective (left right : Arm64.Flags)
    (same : flagsWord left = flagsWord right) : left = right := by
  rcases left with ⟨ln,lz,lc,lv⟩
  rcases right with ⟨rn,rz,rc,rv⟩
  cases ln <;> cases lz <;> cases lc <;> cases lv <;>
    cases rn <;> cases rz <;> cases rc <;> cases rv <;>
    first | rfl | contradiction

def valid (words location : Nat) : Bool :=
  decide (location < 31) || location == 32 ||
    (decide (100000 ≤ location) && decide ((location-100000)%8 = 0) &&
      decide ((location-100000)/8 < words))

def view (words : Nat) (base : Addr) (state : Arm64.State) : Nat → Addr :=
  fun location =>
    if physical : location < 31 then state.x ⟨location,physical⟩
    else if location = 32 then flagsWord state.flags
    else if slot : 100000 ≤ location ∧ (location-100000)%8 = 0 ∧ (location-100000)/8 < words then
      state.mem.readLE (base+BitVec.ofNat 64 (location-100000)) 8
    else 0

@[simp] theorem register (words : Nat) (base : Addr) (state : Arm64.State) (r : Fin 31) :
    view words base state r.val = state.x r := by simp [view,r.isLt]

@[simp] theorem flags (words : Nat) (base : Addr) (state : Arm64.State) :
    view words base state 32 = flagsWord state.flags := by simp [view]

@[simp] theorem slot (words : Nat) (base : Addr) (state : Arm64.State) (index : Fin words) :
    view words base state (100000+8*index.val) =
      state.mem.readLE (base+BitVec.ofNat 64 (8*index.val)) 8 := by
  simp [view,index.isLt,show ¬100000+8*index.val < 31 by omega,
    show 100000+8*index.val ≠ 32 by omega]

@[simp] theorem pc (words : Nat) (base : Addr) (state : Arm64.State) (next : Addr) :
    view words base {state with pc := next} = view words base state := rfl

theorem write_register (words : Nat) (base : Addr) (state : Arm64.State)
    (r : Fin 31) (value : Addr) :
    view words base (state.writeX (Recipe.reg r) value) =
      Placement.write (view words base state) r.val value := by
  funext location
  by_cases physical : location < 31
  · simp only [view,physical,↓reduceDIte,Placement.write]
    by_cases same : location = r.val
    · simp [Arm64.State.writeX,r.isLt,same]
    · simp [Arm64.State.writeX,r.isLt,same]
  · have different : location ≠ r.val := by intro same; subst location; exact physical r.isLt
    simp [view,physical,Placement.write,different,Arm64.State.writeX,r.isLt]

theorem write_flags (words : Nat) (base : Addr) (state : Arm64.State) (next : Arm64.Flags) :
    view words base {state with flags := next} =
      Placement.write (view words base state) 32 (flagsWord next) := by
  funext location
  by_cases equal : location = 32
  · subst location; simp [view,Placement.write]
  · by_cases physical : location < 31
    · simp [view,Placement.write,equal,physical]
    · simp [view,Placement.write,equal,physical]

theorem write_slot (words : Nat) (base : Addr) (state : Arm64.State)
    (nowrap : base.toNat+8*words ≤ 2^64) (index : Fin words) (value : Addr) :
    view words base {state with mem := state.mem.writeLE (base+BitVec.ofNat 64 (8*index.val)) 8 value} =
      Placement.write (view words base state) (100000+8*index.val) value := by
  funext location
  by_cases physical : location < 31
  · have different : location ≠ 100000+8*index.val := by omega
    simp [view,physical,Placement.write,different]
  · by_cases isFlags : location = 32
    · subst location
      simp [view,Placement.write,show 32 ≠ 100000+8*index.val by omega]
    · by_cases validSlot : 100000 ≤ location ∧ (location-100000)%8 = 0 ∧ (location-100000)/8 < words
      · let other : Fin words := ⟨(location-100000)/8,validSlot.2.2⟩
        have locationEq : location = 100000+8*other.val := by dsimp [other]; omega
        rw [locationEq]
        simp only [slot,Placement.write]
        by_cases same : other = index
        · rw [same]
          simp [readLE_writeLE]
        · have different : 100000+8*other.val ≠ 100000+8*index.val := by
            intro equal
            apply same
            apply Fin.ext
            omega
          simp only [different,↓reduceIte]
          exact PrivateMemory.read_other_slot base words state.mem nowrap index other (Ne.symm same) value
      · have different : location ≠ 100000+8*index.val := by
          intro equal
          subst location
          exact validSlot (by simp [index.isLt])
        simp [view,physical,isFlags,validSlot,Placement.write,different]

#print axioms flagsWord_injective
#print axioms write_register
#print axioms write_slot
end SPromote.WordView
