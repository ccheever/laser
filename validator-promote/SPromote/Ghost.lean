import Validator.Lower.FragmentV1.CompactSafety
import Validator.Lower.FragmentV1.SlotValues

/-!
[inferred] Removed private accesses need no target initialization. Added call
reloads instead use eight bytes initialized by an actual spill and preserved
through the intervening run. No zero-filled private arena is assumed.
-- @ref LLP 0002.003#118-s4-the-route — reuse defined-only ghosts for call-live promotion spills.
-/
namespace SPromote.Ghost
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine

theorem step_initialized (source target : FragmentV1Machine.State)
    (stepped : FragmentV1Machine.step source = some target) (address : Addr)
    (initialized : source.initialized address = true) : target.initialized address = true := by
  cases decoded : Arm64.decode (source.machine.mem.readLE source.machine.pc 4) with
  | none => simp [FragmentV1Machine.step, Arm64.step, decoded] at stepped
  | some instruction =>
    have same : Word.exec instruction source = target :=
      Option.some.inj ((Word.step_eq source instruction decoded).symm.trans stepped)
    rw [← same]
    simp [Word.exec, initialized]

theorem run_initialized (fuel : Nat) (source target : FragmentV1Machine.State)
    (executed : FragmentV1Machine.run fuel source = some target) (address : Addr)
    (initialized : source.initialized address = true) : target.initialized address = true := by
  induction fuel generalizing source with
  | zero => simpa only [← Option.some.inj executed] using initialized
  | succ fuel ih =>
    cases stepped : FragmentV1Machine.step source with
    | none => simp [FragmentV1Machine.run, stepped] at executed
    | some next =>
      apply ih next (by simpa [FragmentV1Machine.run, stepped] using executed)
      exact step_initialized source next stepped address initialized

theorem spill_initializes (state : FragmentV1Machine.State) (source base : Fin 31) (offset : Nat) :
    SlotInitialized (Word.exec (.memory false .x (Recipe.reg source) (Recipe.reg base)
      (.offset (BitVec.ofNat 64 offset))) state)
      (state.machine.x base+BitVec.ofNat 64 offset) := by
  simpa only [Arm64.address, Recipe.read_reg] using
    store_slotInitialized state (Recipe.reg source) (Recipe.reg base) (BitVec.ofNat 64 offset)

theorem reload_initialized (state middle : FragmentV1Machine.State) (source base : Fin 31)
    (offset fuel : Nat)
    (executed : FragmentV1Machine.run fuel
      (Word.exec (.memory false .x (Recipe.reg source) (Recipe.reg base) (.offset (BitVec.ofNat 64 offset))) state) = some middle) :
    SlotInitialized middle (state.machine.x base+BitVec.ofNat 64 offset) := by
  intro byte bound
  exact run_initialized fuel _ middle executed _ (spill_initializes state source base offset byte bound)

theorem spill_safe (p : Program) (a : EntryInput) (state : FragmentV1Machine.State)
    (source : Fin 31) (offset : Nat)
    (base : state.machine.x 6 = a.frames)
    (region : Recipe.frameRegion p a ∈ state.entry.regions)
    (nowrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (bound : offset+8 ≤ p.entry.frameBytes) :
    ∀ event ∈ Lower.accesses (.memory false .x (Recipe.reg source) 6
      (.offset (BitVec.ofNat 64 offset))) state.machine, AccessAllowed state event := by
  exact Recipe.slot_instruction_safe p a state source offset false base region nowrap bound (by simp)

theorem reload_safe (p : Program) (a : EntryInput) (state : FragmentV1Machine.State)
    (destination : Fin 31) (offset : Nat)
    (base : state.machine.x 6 = a.frames)
    (region : Recipe.frameRegion p a ∈ state.entry.regions)
    (nowrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (bound : offset+8 ≤ p.entry.frameBytes)
    (initialized : SlotInitialized state (a.frames+BitVec.ofNat 64 offset)) :
    ∀ event ∈ Lower.accesses (.memory true .x (Recipe.reg destination) 6
      (.offset (BitVec.ofNat 64 offset))) state.machine, AccessAllowed state event := by
  exact Recipe.slot_instruction_safe p a state destination offset true base region nowrap bound (fun _ => initialized)

theorem spilled_value (state : Arm64.State) (source : Fin 31) (offset : Nat) :
    (Arm64.exec (.memory false .x (Recipe.reg source) 6 (.offset (BitVec.ofNat 64 offset))) state).mem.readLE
      (state.x 6+BitVec.ofNat 64 offset) 8 = state.x source := by
  rw [show (6 : Arm64.Reg) = Recipe.reg 6 from rfl, Recipe.store_offset _ _ _ _ _ (by decide)]
  simp [Arm64.Size.bytes, readLE_writeLE]

theorem restored_value (state saved middle : Arm64.State) (source : Fin 31) (offset : Nat)
    (spill : saved = Arm64.exec (.memory false .x (Recipe.reg source) 6
      (.offset (BitVec.ofNat 64 offset))) state)
    (base : middle.x 6 = state.x 6)
    (preserved : middle.mem.readLE (state.x 6+BitVec.ofNat 64 offset) 8 =
      saved.mem.readLE (state.x 6+BitVec.ofNat 64 offset) 8) :
    (Arm64.exec (.memory true .x (Recipe.reg source) 6 (.offset (BitVec.ofNat 64 offset))) middle).x source =
      state.x source := by
  rw [show (6 : Arm64.Reg) = Recipe.reg 6 from rfl, Recipe.load_offset _ _ _ _ _ (by decide)]
  simp only [Arm64.Size.bytes, BitVec.setWidth_eq, Recipe.write_reg_same]
  rw [base, preserved, spill]
  exact spilled_value state source offset

#print axioms reload_initialized
#print axioms restored_value
end SPromote.Ghost
