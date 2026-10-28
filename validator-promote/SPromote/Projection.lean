import SPromote.Placement
import SPromote.PrivateMemory
import Validator.Lower.FragmentV1.Locations

/-!
[inferred] Concrete Arm64 load/store-to-copy laws for arbitrary private slots.
All loads/stores here are the actual scalar executable semantics. No relation
to a complete program, fetch certificate or call stack is asserted here.
-- @ref LLP 0002.003#118-s4-the-route — generic private-home execution adapters instead of per-access proofs.
-/
namespace SPromote.Projection
open Validator Showcase.FragmentV1 Lower.FragmentV1

inductive Location (words : Nat) where
  | register (r : Fin 31)
  | slot (index : Fin words)
  deriving Repr, DecidableEq

def view (base : Addr) (state : Arm64.State) : Placement.Store (Location words) Addr
  | .register r => state.x r
  | .slot index => state.mem.readLE (base+BitVec.ofNat 64 (8*index.val)) 8

@[simp] theorem view_pc (base : Addr) (state : Arm64.State) (pc : Addr) :
    view (words := words) base {state with pc := pc} = view base state := rfl

theorem view_write_register (base : Addr) (state : Arm64.State) (r : Fin 31) (value : Addr) :
    view (words := words) base (state.writeX (Recipe.reg r) value) =
      Placement.write (view base state) (.register r) value := by
  funext location
  cases location with
  | register q =>
    by_cases same : q = r
    · subst q
      simp [view, Placement.write]
    · simp [view, Placement.write, same]
  | slot index => simp [view, Placement.write]

theorem view_write_slot (base : Addr) (state : Arm64.State) (words : Nat)
    (nowrap : base.toNat+8*words ≤ 2^64) (index : Fin words) (value : Addr) :
    view base {state with mem := state.mem.writeLE (base+BitVec.ofNat 64 (8*index.val)) 8 value} =
      Placement.write (view base state) (.slot index) value := by
  funext location
  cases location with
  | register r => simp [view, Placement.write]
  | slot other =>
    by_cases same : other = index
    · subst other
      simp [view, Placement.write, readLE_writeLE]
    · simp only [view, Placement.write, Location.slot.injEq, same, ↓reduceIte]
      exact PrivateMemory.read_other_slot base words state.mem nowrap index other (fun equal => same equal.symm) value

theorem load (base : Addr) (state : Arm64.State) (destination : Fin 31)
    (index : Fin words) (frameBase : state.x 6 = base) :
    view base (Arm64.exec
      (.memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*index.val)))) state) =
      Placement.copy (.register destination) (.slot index) (view base state) := by
  rw [show (6 : Arm64.Reg) = Recipe.reg 6 from rfl, Recipe.load_offset _ _ _ _ _ (by decide)]
  simp only [Arm64.Size.bytes, BitVec.setWidth_eq, frameBase, view_pc, view_write_register]
  rfl

theorem store (base : Addr) (state : Arm64.State) (source : Fin 31) (index : Fin words)
    (frameBase : state.x 6 = base) (nowrap : base.toNat+8*words ≤ 2^64) :
    view base (Arm64.exec
      (.memory false .x (Recipe.reg source) 6 (.offset (BitVec.ofNat 64 (8*index.val)))) state) =
      Placement.copy (.slot index) (.register source) (view base state) := by
  rw [show (6 : Arm64.Reg) = Recipe.reg 6 from rfl, Recipe.store_offset _ _ _ _ _ (by decide)]
  simp only [Arm64.Size.bytes, BitVec.setWidth_eq, frameBase, view_pc]
  exact view_write_slot base state words nowrap index _

theorem move (base : Addr) (state : Arm64.State) (destination source : Fin 31) :
    view (words := words) base (Arm64.exec (Recipe.move destination source) state) =
      Placement.copy (.register destination) (.register source) (view base state) := by
  rw [Recipe.move_correct, view_pc, view_write_register]
  rfl

theorem promoted_load (base : Addr) (source target : Arm64.State)
    (plan : Location words → Location words) (before after : List (Location words))
    (destination allocated : Fin 31) (index : Fin words)
    (frameBase : source.x 6 = base)
    (registerPlan : plan (.register destination) = .register destination)
    (slotPlan : plan (.slot index) = .register allocated)
    (inputLive : Location.slot index ∈ before)
    (related : Placement.Related plan before (view base source) (view base target))
    (carried : ∀ q ∈ after, q ≠ .register destination → q ∈ before)
    (safe : Placement.WriteSafe plan (.register destination) after) :
    Placement.Related plan after
      (view base (Arm64.exec (.memory true .x (Recipe.reg destination) 6
        (.offset (BitVec.ofNat 64 (8*index.val)))) source))
      (view base (Arm64.exec (Recipe.move destination allocated) target)) := by
  rw [load base source destination index frameBase, move]
  have h := Placement.copy_sound plan before after (view base source) (view base target)
    (.register destination) (.slot index) inputLive related carried safe
  simpa only [registerPlan, slotPlan] using h

theorem promoted_store (base : Addr) (source target : Arm64.State)
    (plan : Location words → Location words) (before after : List (Location words))
    (input allocated : Fin 31) (index : Fin words)
    (frameBase : source.x 6 = base) (nowrap : base.toNat+8*words ≤ 2^64)
    (registerPlan : plan (.register input) = .register input)
    (slotPlan : plan (.slot index) = .register allocated)
    (inputLive : Location.register input ∈ before)
    (related : Placement.Related plan before (view base source) (view base target))
    (carried : ∀ q ∈ after, q ≠ .slot index → q ∈ before)
    (safe : Placement.WriteSafe plan (.slot index) after) :
    Placement.Related plan after
      (view base (Arm64.exec (.memory false .x (Recipe.reg input) 6
        (.offset (BitVec.ofNat 64 (8*index.val)))) source))
      (view base (Arm64.exec (Recipe.move allocated input) target)) := by
  rw [store base source input index frameBase nowrap, move]
  have h := Placement.copy_sound plan before after (view base source) (view base target)
    (.slot index) (.register input) inputLive related carried safe
  simpa only [registerPlan, slotPlan] using h

#print axioms promoted_load
#print axioms promoted_store
end SPromote.Projection
