import Validator.Lower.FragmentV1.Simulation.Frames.Results
import Validator.Lower.FragmentV1.Simulation.Frames.ReadOnly

/-!
[inferred] Frame preservation needs agreement on live slots, rather than
equality of all private memory. Prepared callee slots and expression/result
slots may change while old bindings, descriptors and saved links stay fixed.
-- @ref LLP 0002.003#34-producers — preserve aliases through writes outside the live frame storage.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Recipe
set_option backward.isDefEq.respectTransparency false

def liveSlots (layout : FunctionFrame) : List Nat :=
  layout.homes.map (·.offset) ++ layout.descriptors.flatMap (fun d => [d.baseOffset, d.lengthOffset]) ++ [layout.savedLink]

def SlotSame (s t : FragmentV1Machine.State) (addr : Addr) : Prop :=
  t.machine.mem.readLE addr 8 = s.machine.mem.readLE addr 8 ∧
    ∀ j, j < 8 → t.initialized (addr + BitVec.ofNat 64 j) = s.initialized (addr + BitVec.ofNat 64 j)

def LiveSlotsSame (image : Image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State) : Prop :=
  ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), ∀ layout ∈ image.allocation.frames,
    layout.function = frame.function → ∀ offset ∈ liveSlots layout,
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + offset))

theorem live_home (layout : FunctionFrame) (home : Home) (member : home ∈ layout.homes) :
    home.offset ∈ liveSlots layout := by
  simp only [liveSlots, List.mem_append, List.mem_map, List.mem_singleton]
  exact Or.inl (Or.inl ⟨home, member, rfl⟩)

theorem live_link (layout : FunctionFrame) : layout.savedLink ∈ liveSlots layout := by
  simp [liveSlots]

theorem slotSame_initialized (s t : FragmentV1Machine.State) (addr : Addr)
    (same : SlotSame s t addr) (initialized : SlotInitialized s addr) : SlotInitialized t addr := by
  intro j hj
  exact (same.2 j hj).trans (initialized j hj)

theorem slotSame_bytes (s t : FragmentV1Machine.State) (addr : Addr) (same : SlotSame s t addr)
    (j : Nat) (bound : j < 8) :
    t.machine.mem (addr + BitVec.ofNat 64 j) = s.machine.mem (addr + BitVec.ofNat 64 j) := by
  have extracted := congrArg (fun bits : Addr => bits.extractLsb' (8*j) 8) same.1
  simpa only [Showcase.readLE_byte _ addr 8 j bound] using extracted

theorem slotSame_read (s t : FragmentV1Machine.State) (addr : Addr) (same : SlotSame s t addr)
    (ty : Ty) (scalar : ty ≠ .lane128) : ty.read t.machine.mem addr = ty.read s.machine.mem addr := by
  cases ty with
  | bool =>
    have byte : t.machine.mem addr = s.machine.mem addr := by
      simpa using slotSame_bytes s t addr same 0 (by decide)
    simp only [Ty.read, byte]
  | int width sign kind =>
    have bound : width.bits / 8 ≤ 8 := by cases width <;> decide
    have bytes := Lower.readLE_congr t.machine.mem s.machine.mem addr (width.bits/8)
      (fun j hj => slotSame_bytes s t addr same j (by omega))
    exact congrArg (fun v => Value.bits width (v.setWidth width.bits)) bytes
  | lane128 => exact False.elim (scalar rfl)

theorem bindingRel_memoryFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (same : LiveSlotsSame image a ir s t)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (function : layout.function = frame.function) (flag : Bool)
    (registers : ∀ home ∈ layout.homes, ∀ r, home.register = some r → t.machine.x r = s.machine.x r)
    (related : BindingRel image a ir s frame layout flag) : BindingRel image a ir t frame layout flag := by
  intro binding hb
  obtain ⟨home, hm, name, ty, aliases, values⟩ := related binding hb
  have slot : SlotSame s t (homeAddress a layout home) :=
    same frame active layout member function home.offset (live_home layout home hm)
  have targetSame : SlotSame s t (resultTarget a s layout home) := by
    cases indirect : home.indirect with
    | false => simpa only [resultTarget, indirect, Bool.false_eq_true, ite_false] using slot
    | true =>
      obtain ⟨_, caller, older, ancestor, ha, af, ah, hah, _, _, _, address, _⟩ := aliases indirect
      have ancestorActive : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
        List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, olderCallers_mem ir frame caller older, rfl⟩)
      have target := same caller.frame ancestorActive ancestor ha af ah.offset (live_home ancestor ah hah)
      simp only [resultTarget, indirect, ite_true]
      simp only [indirect, ite_true] at address
      rw [address]
      exact target
  have targetEq : resultTarget a t layout home = resultTarget a s layout home := by
    simp only [resultTarget, slot.1]
  refine ⟨home, hm, name, ty, ?_, ?_⟩
  · intro indirect
    obtain ⟨initialized, caller, older, ancestor, ha, af, ah, hah, direct, register, aty, address, owner⟩ := aliases indirect
    refine ⟨slotSame_initialized s t _ slot initialized, caller, older, ancestor, ha, af,
      ah, hah, direct, register, aty, ?_, owner⟩
    simpa only [slot.1] using address
  · intro value hv
    obtain ⟨typed, stored⟩ := values value hv
    refine ⟨typed, ?_⟩
    rw [← ty] at stored ⊢
    by_cases allocated : (flag && home.register.isSome && !home.indirect) = true
    · simp only [allocated, ite_true] at stored ⊢
      cases register : home.register with
      | none => simp [register] at allocated
      | some r =>
        simp only [register, Option.getD_some] at stored ⊢
        exact (registers home hm r register).trans stored
    · simp only [allocated, Bool.false_eq_true, ite_false] at stored ⊢
      change SlotInitialized t (resultTarget a t layout home) ∧
        home.ty.read t.machine.mem (resultTarget a t layout home) = value ∧
        t.machine.mem.readLE (resultTarget a t layout home) 8 = valueBits value
      rw [targetEq]
      exact ⟨slotSame_initialized s t _ targetSame stored.1,
        (slotSame_read s t _ targetSame home.ty (home_scalar p candidate image static layout member home hm)).trans stored.2.1,
        targetSame.1.trans stored.2.2⟩

#print axioms bindingRel_memoryFrame

end Validator.Lower.FragmentV1.Simulation.Frames
