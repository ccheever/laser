import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Source
import S4Homes.Recipe.CallRows.CallEntry.ArgumentWindows

/-!
[observed] Reuse S3 prepared-binding witnesses; undefined locals require no slot.
-- @ref LLP 0002.003#118-s4-the-route — retain defined formal values and stable ancestor aliases.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1
open Simulation.Frames
open Simulation.Frames.CallEntry (StableCell ReadyBinding PreparedBindings ReadyDescriptor PreparedDescriptors
  DescriptorSlotsSame SourcePrepared UnsuppliedUndefined prepareArgs_supplied parameterNames sourcePrepared_args)
set_option backward.isDefEq.respectTransparency false

theorem home_name_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (ir : Config) (frame : Frame) (shape : ControlContext.FrameShape p frame)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (left right : Home) (hl : left ∈ layout.homes) (hr : right ∈ layout.homes) (same : left.name = right.name) :
    left = right := by
  obtain ⟨fn, lookup, _⟩ := shape
  obtain ⟨ctx, context⟩ := lookup_context static {ir with frame} fn lookup
  have fnEq : ctx.fn = fn := Except.ok.inj (context.2.2.2.1.symm.trans lookup)
  have names := Simulation.Frames.context_local_names p image {ir with frame} (oldContext ctx) (context_s3 context)
  change (ctx.fn.locals.map (·.name)).Nodup at names
  rw [fnEq] at names
  have fnFacts := function_lookup p frame.function fn lookup
  have checked := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnFacts.1 (fnFacts.2.trans function.symm)
  have homeNames : (layout.homes.map (·.name)).Nodup := checked.1.symm ▸ names
  exact key_injective (·.name) layout.homes homeNames left right hl hr same
theorem active_frame_shape (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (frame : Frame) (member : frame ∈ ir.frame :: ir.callers.map (·.frame)) : ControlContext.FrameShape p frame := by
  rcases List.mem_cons.mp member with rfl | saved
  · exact related.frameShape.1
  · obtain ⟨caller, callerMember, rfl⟩ := List.mem_map.mp saved
    exact related.frameShape.2 caller callerMember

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
theorem allocate_unsupplied (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s) (fn : Function)
    (frame : Frame) (state : State) (run : allocateFrame fn ir.state = .ok (frame, state)) :
    UnsuppliedUndefined {callee := frame, state} := by
  intro binding member _
  have lower := (allocateFrame_cell_bounds fn ir.state state frame run binding member).1
  have effect := (allocateFrame_effect fn ir.state frame state run).2.2.2
  rw [effect]
  exact related.cellShape.2.1 binding.cell lower
theorem sourcePrepared_allocate (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (fn : Function) (lookup : p.function fn.name = .ok fn) (frame : Frame) (state : State)
    (run : allocateFrame fn ir.state = .ok (frame, state)) :
    SourcePrepared fn ir.state.nextCell ir.frame ir.state {callee := frame, state} := by
  have declarations := allocateFrame_declarations fn ir.state state frame run
  let ghost : Config := {ir with frame := {ir.frame with function := fn.name}}
  obtain ⟨ctx, context⟩ := lookup_context static ghost fn lookup
  have fnEq : ctx.fn = fn := Except.ok.inj (context.2.2.2.1.symm.trans lookup)
  have fnNames := Simulation.Frames.context_local_names p image ghost (oldContext ctx) (context_s3 context)
  change (ctx.fn.locals.map (·.name)).Nodup at fnNames
  rw [fnEq] at fnNames
  refine ⟨declarations, ?_, allocateFrame_cells_nodup fn ir.state state frame run, ?_,
    allocate_unsupplied p image a ir s related fn frame state run, ?_⟩
  · have names := congrArg (List.map Local.name) declarations
    have names : frame.bindings.map (·.decl.name) = fn.locals.map (·.name) := by
      simpa only [List.map_map, Function.comp_def] using names
    rw [names]
    exact fnNames
  · intro binding member old
    have bound := (allocateFrame_cell_bounds fn ir.state state frame run binding member).1
    omega
  · intro cell old
    rw [(allocateFrame_effect fn ir.state frame state run).2.2.2]
theorem formal_home_type (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (fn : Function) (fnMember : fn ∈ p.functions)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = fn.name)
    (frame : Frame) (declarations : frame.bindings.map (·.decl) = fn.locals)
    (names : (frame.bindings.map (·.decl.name)).Nodup)
    (binding : Binding) (bound : binding ∈ frame.bindings) (home : Home) (hm : home ∈ layout.homes)
    (name : home.name = binding.decl.name) : home.ty = binding.decl.ty := by
  have checked := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnMember function.symm
  obtain ⟨decl, declMember, declName, declType⟩ := (checked.2.2.1 home hm).2.1
  have mapped : decl ∈ frame.bindings.map (·.decl) := by rw [declarations]; exact declMember
  obtain ⟨other, otherMember, otherDecl⟩ := List.mem_map.mp mapped
  have equal := key_injective (·.decl.name) frame.bindings names other binding otherMember bound
    ((congrArg Local.name otherDecl).trans (declName.symm.trans name))
  exact declType.trans (congrArg Local.ty ((congrArg Binding.decl equal).symm.trans otherDecl).symm)

theorem formal_home_exists (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (fn : Function) (fnMember : fn ∈ p.functions)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = fn.name)
    (frame : Frame) (declarations : frame.bindings.map (·.decl) = fn.locals)
    (names : (frame.bindings.map (·.decl.name)).Nodup)
    (binding : Binding) (bound : binding ∈ frame.bindings) :
    ∃ home ∈ layout.homes, home.name = binding.decl.name ∧ home.ty = binding.decl.ty := by
  have checked := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnMember function.symm
  have declMember : binding.decl ∈ fn.locals := declarations ▸ List.mem_map.mpr ⟨binding, bound, rfl⟩
  have nameMember : binding.decl.name ∈ layout.homes.map (·.name) := by
    rw [checked.1]
    exact List.mem_map.mpr ⟨binding.decl, declMember, rfl⟩
  obtain ⟨home, hm, name⟩ := List.mem_map.mp nameMember
  exact ⟨home, hm, name, formal_home_type p candidate image static fn fnMember layout member function
    frame declarations names binding bound home hm name⟩

#print axioms stableCell_value
#print axioms sourcePrepared_allocate
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
