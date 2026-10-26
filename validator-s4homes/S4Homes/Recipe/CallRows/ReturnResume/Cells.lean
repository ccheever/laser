import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.Context
import S4Homes.Recipe.CallRows.ReturnResumeRuntime
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.MetadataUpdate

/-!
[observed] Ownership and aliased binding updates transported from S3. These
proofs use live BindingRel, frame/cell shape and checked allocation alone.
-- @ref LLP 0002.003#118-s4-the-route — update canonical cells without unused-home backing.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 Simulation.Frames
open Simulation.Frames.ReturnResume
set_option backward.isDefEq.respectTransparency false
theorem active_frame_shape (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : S4Homes.StateRel p image a ir s)
    (frame : Frame) (member : frame ∈ ir.frame :: ir.callers.map (·.frame)) : ControlContext.FrameShape p frame := by
  rcases List.mem_cons.mp member with rfl | saved
  · exact related.frameShape.1
  · obtain ⟨caller, callerMember, rfl⟩ := List.mem_map.mp saved
    exact related.frameShape.2 caller callerMember

theorem direct_binding_owned (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (frame : Frame) (shape : ControlContext.FrameShape p frame)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (binding : Binding) (hb : binding ∈ frame.bindings) (home : Home) (hm : home ∈ layout.homes)
    (name : home.name = binding.decl.name) (direct : home.indirect = false) :
    binding ∈ ControlContext.ownedBindings p frame := by
  obtain ⟨fn, lookup, _⟩ := shape
  have fnFacts := function_lookup p frame.function fn lookup
  have checked := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnFacts.1 (fnFacts.2.trans function.symm)
  have kind := (checked.2.2.1 home hm).1
  simp only [ControlContext.ownedBindings, lookup]
  apply List.mem_filter.mpr
  refine ⟨hb, ?_⟩
  rw [← name, ← kind, direct]
  rfl

theorem direct_owner_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : S4Homes.StateRel p image a ir s)
    (left right : Frame) (hl : left ∈ ir.frame :: ir.callers.map (·.frame))
    (hr : right ∈ ir.frame :: ir.callers.map (·.frame))
    (ll rl : FunctionFrame) (lm : ll ∈ image.allocation.frames) (rm : rl ∈ image.allocation.frames)
    (lf : ll.function = left.function) (rf : rl.function = right.function)
    (lb rb : Binding) (bl : lb ∈ left.bindings) (br : rb ∈ right.bindings)
    (lh rh : Home) (lhm : lh ∈ ll.homes) (rhm : rh ∈ rl.homes)
    (ln : lh.name = lb.decl.name) (rn : rh.name = rb.decl.name)
    (ld : lh.indirect = false) (rd : rh.indirect = false) (cell : lb.cell = rb.cell) :
    left = right ∧ lb = rb := by
  have leftShape := active_frame_shape p image a ir s related left hl
  have rightShape := active_frame_shape p image a ir s related right hr
  have leftOwned := direct_binding_owned p candidate image static left leftShape ll lm lf lb bl lh lhm ln ld
  have rightOwned := direct_binding_owned p candidate image static right rightShape rl rm rf rb br rh rhm rn rd
  by_cases frames : left = right
  · subst right
    refine ⟨rfl, ?_⟩
    obtain ⟨_, _, _, _, unique, _⟩ := leftShape
    exact key_injective (·.cell) left.bindings unique lb rb bl br cell
  · have allUnique : ((ir.frame :: ir.callers.map (·.frame)).flatMap
        (fun frame => (ControlContext.ownedBindings p frame).map (·.cell))).Nodup := by
      simpa only [List.map_flatMap, Function.comp_def] using related.cellShape.2.2
    have different := nodup_flatMap_separate (ir.frame :: ir.callers.map (·.frame))
      (fun frame => (ControlContext.ownedBindings p frame).map (·.cell)) allUnique left right hl hr frames
      lb.cell rb.cell (List.mem_map.mpr ⟨lb, leftOwned, rfl⟩) (List.mem_map.mpr ⟨rb, rightOwned, rfl⟩)
    exact False.elim (different cell)

theorem home_name_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (ir : Config) (frame : Frame) (shape : ControlContext.FrameShape p frame)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (left right : Home) (hl : left ∈ layout.homes) (hr : right ∈ layout.homes) (same : left.name = right.name) :
    left = right := by
  obtain ⟨fn, lookup, _⟩ := shape
  obtain ⟨ctx, context⟩ := lookup_context static {ir with frame} fn lookup
  have fnEq : ctx.fn = fn := Except.ok.inj (context.2.2.2.1.symm.trans lookup)
  have names := context_local_names p image {ir with frame} ctx context
  rw [fnEq] at names
  have fnFacts := function_lookup p frame.function fn lookup
  have checked := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnFacts.1 (fnFacts.2.trans function.symm)
  have homeNames : (layout.homes.map (·.name)).Nodup := checked.1.symm ▸ names
  exact key_injective (·.name) layout.homes homeNames left right hl hr same

theorem active_frame_unique (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : S4Homes.StateRel p image a ir s)
    (left right : Frame) (hl : left ∈ ir.frame :: ir.callers.map (·.frame))
    (hr : right ∈ ir.frame :: ir.callers.map (·.frame)) (same : left.function = right.function) : left = right := by
  have names : ((ir.frame :: ir.callers.map (·.frame)).map (·.function)).Nodup := by
    simpa only [List.Nodup, List.map_cons, List.map_map, Function.comp_def] using related.activeDistinct
  exact key_injective (·.function) _ names left right hl hr same

theorem direct_owner_home_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : S4Homes.StateRel p image a ir s)
    (left right : Frame) (hl : left ∈ ir.frame :: ir.callers.map (·.frame))
    (hr : right ∈ ir.frame :: ir.callers.map (·.frame))
    (ll rl : FunctionFrame) (lm : ll ∈ image.allocation.frames) (rm : rl ∈ image.allocation.frames)
    (lf : ll.function = left.function) (rf : rl.function = right.function)
    (lb rb : Binding) (bl : lb ∈ left.bindings) (br : rb ∈ right.bindings)
    (lh rh : Home) (lhm : lh ∈ ll.homes) (rhm : rh ∈ rl.homes)
    (ln : lh.name = lb.decl.name) (rn : rh.name = rb.decl.name)
    (ld : lh.indirect = false) (rd : rh.indirect = false) (cell : lb.cell = rb.cell) :
    ll = rl ∧ lh = rh := by
  obtain ⟨frames, bindings⟩ := direct_owner_unique p candidate image static a ir s related
    left right hl hr ll rl lm rm lf rf lb rb bl br lh rh lhm rhm ln rn ld rd cell
  subst right
  subst rb
  have layouts := layout_unique p candidate image static ll rl lm rm (lf.trans rf.symm)
  subst rl
  refine ⟨rfl, ?_⟩
  exact home_name_unique p candidate image static ir left (active_frame_shape p image a ir s related left hl)
    ll lm lf lh rh lhm rhm (ln.trans rn.symm)

theorem direct_cells_separate (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : S4Homes.StateRel p image a ir s)
    (left right : Frame) (hl : left ∈ ir.frame :: ir.callers.map (·.frame))
    (hr : right ∈ ir.frame :: ir.callers.map (·.frame))
    (ll rl : FunctionFrame) (lm : ll ∈ image.allocation.frames) (rm : rl ∈ image.allocation.frames)
    (lf : ll.function = left.function) (rf : rl.function = right.function)
    (lb rb : Binding) (bl : lb ∈ left.bindings) (br : rb ∈ right.bindings)
    (lh rh : Home) (lhm : lh ∈ ll.homes) (rhm : rh ∈ rl.homes)
    (ln : lh.name = lb.decl.name) (rn : rh.name = rb.decl.name) (cell : lb.cell ≠ rb.cell) :
    SlotSeparate a.frames (ll.offset + lh.offset) (rl.offset + rh.offset) := by
  by_cases layouts : ll = rl
  · subst rl
    have frames := active_frame_unique p image a ir s related left right hl hr (lf.symm.trans rf)
    subst right
    have homes : lh ≠ rh := by
      intro equal
      have names := frame_binding_names static {ir with frame := left} (active_frame_shape p image a ir s related left hl)
      have bindingEq := key_injective (·.decl.name) left.bindings names lb rb bl br
        (ln.symm.trans ((congrArg Home.name equal).trans rn))
      exact cell (congrArg Binding.cell bindingEq)
    have offsets : lh.offset ≠ rh.offset := by
      intro equal
      exact homes (home_offset_unique p image.allocation static.allocation ll lm lh rh lhm rhm equal)
    exact allocation_local_slot_separate p image.allocation static.allocation a.frames related.artifactEntry.frameNoWrap
      ll lm lh.offset rh.offset (home_is_slot ll lh lhm) (home_is_slot ll rh rhm) offsets
  · exact allocation_slot_separate p image.allocation static.allocation a.frames related.artifactEntry.frameNoWrap
      ll rl lm rm layouts lh.offset rh.offset (home_is_slot ll lh lhm) (home_is_slot rl rh rhm)


theorem cell_address_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : S4Homes.StateRel p image a ir s) (cell : Nat) (leftTy rightTy : Ty) (left right : Addr)
    (lhs : CellAddress image a ir cell leftTy left) (rhs : CellAddress image a ir cell rightTy right) :
    left = right ∧ leftTy = rightTy := by
  obtain ⟨layouts, homes⟩ := direct_owner_home_unique p candidate image static a ir s related
    lhs.frame rhs.frame lhs.active rhs.active lhs.layout rhs.layout lhs.member rhs.member lhs.function rhs.function
    lhs.binding rhs.binding lhs.bound rhs.bound lhs.home rhs.home lhs.homeMember rhs.homeMember lhs.name rhs.name
    lhs.direct rhs.direct (lhs.sameCell.trans rhs.sameCell.symm)
  have address : homeAddress a lhs.layout lhs.home = homeAddress a rhs.layout rhs.home := by rw [layouts, homes]
  exact ⟨lhs.address.trans (address.trans rhs.address.symm),
    lhs.scalarType.symm.trans ((congrArg Home.ty homes).trans rhs.scalarType)⟩

theorem cell_address_separate (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : S4Homes.StateRel p image a ir s) (leftCell rightCell : Nat) (different : leftCell ≠ rightCell)
    (leftTy rightTy : Ty) (left right : Addr)
    (lhs : CellAddress image a ir leftCell leftTy left) (rhs : CellAddress image a ir rightCell rightTy right) :
    ∀ i, i < 8 → ∀ j, j < 8 → left + BitVec.ofNat 64 i ≠ right + BitVec.ofNat 64 j := by
  have differentOwners : lhs.binding.cell ≠ rhs.binding.cell := by
    simpa only [lhs.sameCell, rhs.sameCell] using different
  have separate := direct_cells_separate p candidate image static a ir s related
    lhs.frame rhs.frame lhs.active rhs.active lhs.layout rhs.layout lhs.member rhs.member lhs.function rhs.function
    lhs.binding rhs.binding lhs.bound rhs.bound lhs.home rhs.home lhs.homeMember rhs.homeMember lhs.name rhs.name differentOwners
  simpa only [SlotSeparate, lhs.address, rhs.address, homeAddress] using separate


theorem bindingRel_setCell (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (related : S4Homes.StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr) (value : Value)
    (owner : CellAddress image a ir cell ty addr) (ownerMemory : owner.home.register = none)
    (typed : ty.accepts value = true) (initialized : SlotInitialized t addr)
    (read : ty.read t.machine.mem addr = value) (bits : t.machine.mem.readLE addr 8 = valueBits value)
    (others : ∀ other otherTy target, other ≠ cell →
      CellAddress image a ir other otherTy target → SlotSame s t target)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (pointers : ∀ home ∈ layout.homes, home.indirect = true → SlotSame s t (homeAddress a layout home))
    (registers : ∀ home ∈ layout.homes, ∀ r, home.register = some r → t.machine.x r = s.machine.x r)
    (flag : Bool) (bindings : BindingRel image a ir s frame layout flag) :
    BindingRel image a (withCell ir cell value) t frame layout flag := by
  intro binding hb
  obtain ⟨home, hm, name, homeTy, aliases, values⟩ := bindings binding hb
  obtain ⟨location⟩ := binding_cell_address image a ir s frame active layout member function binding hb home hm name aliases
  have targetEq : resultTarget a t layout home = resultTarget a s layout home := by
    cases indirect : home.indirect with
    | false => simp only [resultTarget, indirect, Bool.false_eq_true, ite_false]
    | true => simp only [resultTarget, indirect, ite_true, (pointers home hm indirect).1]
  refine ⟨home, hm, name, homeTy, ?_, ?_⟩
  · intro indirect
    obtain ⟨oldInit, caller, older, ancestor, ha, function, ah, hah, direct, memory, aty, address, b⟩ := aliases indirect
    refine ⟨slotSame_initialized s t _ (pointers home hm indirect) oldInit,
      caller, older, ancestor, ha, function, ah, hah, direct, memory, aty, ?_, b⟩
    simpa only [(pointers home hm indirect).1] using address
  · intro observed observedCell
    by_cases sameCell : binding.cell = cell
    · have observedValue : value = observed := by
        simpa only [withCell, State.setCell, sameCell, ite_true, Option.some.injEq] using observedCell
      subst observed
      have ownerAt : CellAddress image a ir binding.cell ty addr := sameCell.symm ▸ owner
      obtain ⟨target, typeEq⟩ := cell_address_unique p candidate image static a ir s related
        binding.cell home.ty ty (resultTarget a s layout home) addr location ownerAt
      have type : binding.decl.ty = ty := homeTy.symm.trans typeEq
      refine ⟨type.symm ▸ typed, ?_⟩
      by_cases allocated : (flag && home.register.isSome && !home.indirect) = true
      · have direct : home.indirect = false := by
          simpa only [Bool.not_eq_true'] using (Bool.and_eq_true_iff.mp allocated).2
        have homes := (direct_owner_home_unique p candidate image static a ir s related frame owner.frame active owner.active
          layout owner.layout member owner.member function owner.function binding owner.binding hb owner.bound
          home owner.home hm owner.homeMember name owner.name direct owner.direct (sameCell.trans owner.sameCell.symm)).2
        have none : home.register = none := homes ▸ ownerMemory
        simp only [none, Option.isSome_none, Bool.and_false, Bool.false_and, Bool.false_eq_true] at allocated
      · simp only [allocated, Bool.false_eq_true, ite_false]
        change SlotInitialized t (resultTarget a t layout home) ∧
          binding.decl.ty.read t.machine.mem (resultTarget a t layout home) = value ∧
          t.machine.mem.readLE (resultTarget a t layout home) 8 = valueBits value
        rw [targetEq, target, type]
        exact ⟨initialized, read, bits⟩
    · have oldCell : ir.state.cells binding.cell = some observed := by
        simpa only [withCell, State.setCell, sameCell, ite_false] using observedCell
      obtain ⟨accepted, stored⟩ := values observed oldCell
      refine ⟨accepted, ?_⟩
      by_cases allocated : (flag && home.register.isSome && !home.indirect) = true
      · simp only [allocated, ite_true] at stored ⊢
        cases register : home.register with
        | none => simp [register] at allocated
        | some r =>
          simp only [register, Option.getD_some] at stored ⊢
          exact (registers home hm r register).trans stored
      · simp only [allocated, Bool.false_eq_true, ite_false] at stored ⊢
        have same := others binding.cell home.ty (resultTarget a s layout home) sameCell location
        change SlotInitialized t (resultTarget a t layout home) ∧
          binding.decl.ty.read t.machine.mem (resultTarget a t layout home) = observed ∧
          t.machine.mem.readLE (resultTarget a t layout home) 8 = valueBits observed
        rw [targetEq]
        have scalar : binding.decl.ty ≠ .lane128 := homeTy ▸ home_scalar p candidate image static layout member home hm
        exact ⟨slotSame_initialized s t _ same stored.1,
          (slotSame_read s t _ same binding.decl.ty scalar).trans stored.2.1, same.1.trans stored.2.2⟩



#print axioms cell_address_unique
#print axioms bindingRel_setCell
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
