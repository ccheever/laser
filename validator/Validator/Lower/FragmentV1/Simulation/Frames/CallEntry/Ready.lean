import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.SourceArguments
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.SetupFrame
import Validator.Lower.FragmentV1.Simulation.Frames.CellAddress

/-!
[inferred] Prepared bindings retain either canonical value bits or a stable
ancestor-cell address. Alias values are recovered from the old caller data
relation, so setup never assumes that a borrowed cell is initialized.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — relate freshly prepared formals to canonical slots and ancestor owners.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

def StableCell (image : Image) (a : EntryInput) (ir : Config)
    (cell : Nat) (ty : Ty) (addr : Addr) : Prop :=
  ∃ owner : CellAddress image a ir cell ty addr, owner.home.register = none

def ReadyBinding (image : Image) (a : EntryInput) (caller : Config)
    (layout : FunctionFrame) (state : State) (s : FragmentV1Machine.State) (binding : Binding) : Prop :=
  ∃ home ∈ layout.homes, home.name = binding.decl.name ∧ home.ty = binding.decl.ty ∧
    SlotInitialized s (homeAddress a layout home) ∧
    home.ty ≠ .lane128 ∧
    if home.indirect then
      SlotInitialized s (homeAddress a layout home) ∧ ∃ addr,
        StableCell image a caller binding.cell home.ty addr ∧
        s.machine.mem.readLE (homeAddress a layout home) 8 = addr
    else s.machine.mem.readLE (homeAddress a layout home) 8 =
      valueBits (home.ty.read s.machine.mem (homeAddress a layout home)) ∧
      ∀ value, state.cells binding.cell = some value →
      binding.decl.ty.accepts value = true ∧ SlotInitialized s (homeAddress a layout home) ∧
        s.machine.mem.readLE (homeAddress a layout home) 8 = valueBits value

def PreparedBindings (image : Image) (a : EntryInput) (caller : Config)
    (layout : FunctionFrame) (prepared : Prepared) (s : FragmentV1Machine.State) : Prop :=
  ∀ binding ∈ prepared.callee.bindings, binding.decl.name ∈ prepared.supplied →
    ReadyBinding image a caller layout prepared.state s binding

def ReadyDescriptor (a : EntryInput) (layout : FunctionFrame)
    (s : FragmentV1Machine.State) (buffer : Buffer) : Prop :=
  ∃ home ∈ layout.descriptors, home.name = buffer.name ∧
    s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (layout.offset + home.baseOffset)) 8 = buffer.base ∧
    s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (layout.offset + home.lengthOffset)) 8 = BitVec.ofNat 64 buffer.length ∧
    SlotInitialized s (a.frames + BitVec.ofNat 64 (layout.offset + home.baseOffset)) ∧
    SlotInitialized s (a.frames + BitVec.ofNat 64 (layout.offset + home.lengthOffset))

def PreparedDescriptors (a : EntryInput) (layout : FunctionFrame)
    (prepared : Prepared) (s : FragmentV1Machine.State) : Prop :=
  ∀ buffer ∈ prepared.callee.buffers, ReadyDescriptor a layout s buffer

def DescriptorSlotsSame (a : EntryInput) (layout : FunctionFrame)
    (s t : FragmentV1Machine.State) : Prop :=
  ∀ home ∈ layout.descriptors,
    SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + home.baseOffset)) ∧
    SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + home.lengthOffset))

theorem ReadyDescriptor.transport (a : EntryInput) (layout : FunctionFrame)
    (s t : FragmentV1Machine.State) (buffer : Buffer) (ready : ReadyDescriptor a layout s buffer)
    (slots : ∀ home ∈ layout.descriptors, home.name = buffer.name →
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + home.baseOffset)) ∧
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + home.lengthOffset))) :
    ReadyDescriptor a layout t buffer := by
  obtain ⟨home, member, name, base, length, baseInit, lengthInit⟩ := ready
  have same := slots home member name
  exact ⟨home, member, name, same.1.1.trans base, same.2.1.trans length,
    slotSame_initialized s t _ same.1 baseInit, slotSame_initialized s t _ same.2 lengthInit⟩

theorem active_bindingRel (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (function : layout.function = frame.function) : ∃ flag, BindingRel image a ir s frame layout flag := by
  rcases List.mem_cons.mp active with rfl | saved
  · obtain ⟨actual, am, af, bindings, _⟩ := related.current
    have same := layout_unique p candidate image static actual layout am member (af.trans function.symm)
    exact ⟨true, same ▸ bindings⟩
  · obtain ⟨caller, cm, frameEq⟩ := List.mem_map.mp saved
    obtain ⟨actual, am, af, bindings, _⟩ := related.callers caller cm
    have same := layout_unique p candidate image static actual layout am member
      (af.trans ((congrArg Frame.function frameEq).trans function.symm))
    exact ⟨false, frameEq ▸ same ▸ bindings⟩

theorem stableCell_value (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (cell : Nat) (ty : Ty) (addr : Addr) (stable : StableCell image a ir cell ty addr)
    (value : Value) (found : ir.state.cells cell = some value) :
    ty.accepts value = true ∧ SlotInitialized s addr ∧ ty.read s.machine.mem addr = value ∧
      s.machine.mem.readLE addr 8 = valueBits value := by
  obtain ⟨owner, memory⟩ := stable
  obtain ⟨pc, related⟩ := data
  obtain ⟨flag, bindings⟩ := active_bindingRel p candidate image static a ir _ related
    owner.frame owner.active owner.layout owner.member owner.function
  obtain ⟨home, hm, name, homeType, _, values⟩ := bindings owner.binding owner.bound
  have shape := active_frame_shape p image a ir _ related owner.frame owner.active
  have same := home_name_unique p candidate image static ir owner.frame shape owner.layout owner.member
    owner.function home owner.home hm owner.homeMember (name.trans owner.name.symm)
  subst home
  have foundOwner : ir.state.cells owner.binding.cell = some value := by rw [owner.sameCell]; exact found
  have stored := values value foundOwner
  have typeEq : owner.binding.decl.ty = ty := homeType.symm.trans owner.scalarType
  rw [owner.address]
  simpa only [withPC, memory, owner.direct, Option.isSome_none, Bool.and_false,
    Bool.false_and, Bool.false_eq_true, ite_false, typeEq, SlotInitialized] using stored

theorem ReadyBinding.transport (image : Image) (a : EntryInput) (caller : Config)
    (layout : FunctionFrame) (before after : State) (s t : FragmentV1Machine.State) (binding : Binding)
    (ready : ReadyBinding image a caller layout before s binding)
    (cells : after.cells binding.cell = before.cells binding.cell)
    (slots : ∀ home ∈ layout.homes, home.name = binding.decl.name → SlotSame s t (homeAddress a layout home)) :
    ReadyBinding image a caller layout after t binding := by
  obtain ⟨home, member, name, ty, initialized, scalar, stored⟩ := ready
  have same := slots home member name
  refine ⟨home, member, name, ty, slotSame_initialized s t _ same initialized, scalar, ?_⟩
  cases indirect : home.indirect with
  | true =>
    simp only [indirect, ite_true] at stored ⊢
    obtain ⟨initialized, addr, stable, value⟩ := stored
    exact ⟨slotSame_initialized s t _ same initialized, addr, stable, same.1.trans value⟩
  | false =>
    simp only [indirect, Bool.false_eq_true, ite_false] at stored ⊢
    refine ⟨same.1.trans (stored.1.trans (congrArg valueBits (slotSame_read s t _ same home.ty scalar).symm)), ?_⟩
    intro value found
    obtain ⟨typed, initialized, bits⟩ := stored.2 value (cells ▸ found)
    exact ⟨typed, slotSame_initialized s t _ same initialized, same.1.trans bits⟩

theorem value_ready (image : Image) (a : EntryInput) (caller : Config)
    (layout : FunctionFrame) (state : State) (s : FragmentV1Machine.State) (binding : Binding)
    (home : Home) (member : home ∈ layout.homes) (name : home.name = binding.decl.name)
    (ty : home.ty = binding.decl.ty) (scalar : home.ty ≠ .lane128) (direct : home.indirect = false)
    (value : Value) (cell : state.cells binding.cell = some value)
    (typed : binding.decl.ty.accepts value = true)
    (initialized : SlotInitialized s (homeAddress a layout home))
    (bits : s.machine.mem.readLE (homeAddress a layout home) 8 = valueBits value) :
    ReadyBinding image a caller layout state s binding := by
  refine ⟨home, member, name, ty, initialized, scalar, ?_⟩
  simp only [direct, Bool.false_eq_true, ite_false]
  have read := scalar_read_of_bits home.ty value s.machine.mem (homeAddress a layout home) scalar
    (ty.symm ▸ typed) bits
  refine ⟨bits.trans (congrArg valueBits read).symm, ?_⟩
  intro actual found
  have same : actual = value := Option.some.inj (found.symm.trans cell)
  exact same ▸ ⟨typed, initialized, bits⟩

#print axioms stableCell_value
#print axioms ReadyBinding.transport
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
