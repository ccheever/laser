import Validator.Lower.FragmentV1.CompactSafety
import Validator.Lower.FragmentV1.SlotValues

/-!
[inferred] The new home recipes always access eight bytes, including through
an inout pointer. Stores may be first writes; no initialized destination or
zero-filled prefix is assumed.
-- @ref LLP 0002.003#118-s4-the-route — wide homes and defined-only initialization.
-/
namespace Validator.Lower.FragmentV1.S4Homes
open Showcase.FragmentV1 FragmentV1Machine

def wideLoad (dst base : Fin 31) (off : Nat) : List Arm64.Instr :=
  Recipe.compactMemoryAt true .x dst base off

def wideStore (src base : Fin 31) (off : Nat) : List Arm64.Instr :=
  Recipe.compactMemoryAt false .x src base off

structure HomeLaws : Prop where
  load : ∀ (s : Arm64.State) (value : Value) (dst base : Fin 31) (off : Nat),
    base ≠ 17 → s.mem.readLE (s.x base+BitVec.ofNat 64 off) 8 = valueBits value →
    (Lower.execList (wideLoad dst base off) s).x dst = valueBits value
  store : ∀ (s : Arm64.State) (value : Value) (src base : Fin 31) (off : Nat),
    base ≠ 17 → src ≠ 17 → s.x src = valueBits value →
    (Lower.execList (wideStore src base off) s).mem =
      s.mem.writeLE (s.x base+BitVec.ofNat 64 off) 8 (valueBits value)
  initializes : ∀ (s : FragmentV1Machine.State) (src base : Fin 31) (off : Nat),
    base ≠ 17 → SlotInitialized (Word.execute (wideStore src base off) s)
      (s.machine.x base+BitVec.ofNat 64 off)
  safe : ∀ (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
      (src : Fin 31) (off : Nat),
    s.machine.x 6 = a.frames → Recipe.frameRegion p a ∈ s.entry.regions →
    a.frames.toNat+p.entry.frameBytes ≤ 2^64 → off+8 ≤ p.entry.frameBytes →
    Word.Safe (wideStore src 6 off) s

-- Isolated split row R2. No S3 module imports this attempt.
theorem home_laws : HomeLaws := by
  constructor
  · intro s value dst base off hb canonical
    unfold wideLoad
    rw [Recipe.compactMemoryAt_load s .x dst base off (by decide) hb]
    simpa only [Arm64.Size.bytes, BitVec.setWidth_eq] using canonical
  · intro s value src base off hb hr hv
    unfold wideStore
    rw [Recipe.compactMemoryAt_store s .x src base off (by decide) hb hr, hv]
    rfl
  · intro s src base off hb
    exact Recipe.compactMemoryAt_initializes s src base off hb
  · intro p a s src off hb hm hn ho
    exact Recipe.compactSlot_safe p a s src off false hb hm hn ho (by simp)

#print axioms home_laws
end Validator.Lower.FragmentV1.S4Homes
