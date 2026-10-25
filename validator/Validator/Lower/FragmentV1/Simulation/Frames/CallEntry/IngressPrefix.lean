import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.ZeroLoop
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.Branch

/-!
[inferred] Callee ingress first captures LR, then initializes only local
homes. Supplied parameter storage, descriptors and all caller slots survive.
The remaining builder window is exactly the parameter-register loading loop.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — separate memory initialization from register activation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

def parameterLoads (fn : Function) (frame : FunctionFrame) : Build Unit := do
  for param in fn.params do
    if let .value name := param then
      let h ← home frame name
      if let some reg := h.register then
        memoryAt true (← sizeOf h.ty) (homeRegister reg) 6 (frame.offset + h.offset)

theorem tail_parameterLoads (fn : Function) (frame : FunctionFrame) : Tail (parameterLoads fn frame) := by
  unfold parameterLoads
  repeat' first
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_memoryAt _ _ _ _ _
    | refine tail_forIn _ _ _ (fun value acc => ?_)
    | refine tail_bind _ _ ?_ (fun value => ?_) <;> (try dsimp only)
    | split

theorem prologue_factor (fn : Function) (frame : FunctionFrame) :
    prologue fn frame = (do
      slot false 30 frame frame.savedLink
      constant 0 0
      zeroLoop fn frame frame.homes
      parameterLoads fn frame) := by
  unfold prologue zeroLoop zeroHome parameterLoads
  simp only [bind_assoc, build_bind_ite]
  rfl

theorem parameterHome_of_supplied (fn : Function) (home : Home)
    (supplied : home.name ∈ fn.params.flatMap parameterNames) : parameterHome fn home = true := by
  obtain ⟨param, member, contains⟩ := List.mem_flatMap.mp supplied
  apply List.any_eq_true.mpr
  refine ⟨param, member, ?_⟩
  cases param with
  | value name =>
    have same : home.name = name := List.mem_singleton.mp contains
    simp only [← same, beq_self_eq_true]
  | inout names => simpa [parameterNames] using contains
  | buffer spec => cases contains

theorem home_offsets_unique (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (layout : FunctionFrame) (member : layout ∈ allocation.frames) :
    layout.homes.Pairwise (fun left right => left.offset ≠ right.offset) := by
  have checked := (valid.2.2.1 layout member).2.2.2.2.2.2.1
  have first := (List.pairwise_append.mp checked).1
  have second := (List.pairwise_append.mp first).1
  have third := (List.pairwise_append.mp second).1
  have homes := (List.pairwise_append.mp third).1
  exact (List.pairwise_map.mp homes).imp (by intro left right sep same; rw [same] at sep; rcases sep with h | h <;> omega)

theorem descriptor_link_ne (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (layout : FunctionFrame) (member : layout ∈ allocation.frames)
    (home : DescriptorHome) (hm : home ∈ layout.descriptors) :
    home.baseOffset ≠ layout.savedLink ∧ home.lengthOffset ≠ layout.savedLink := by
  have checked := (valid.2.2.1 layout member).2.2.2.2.2.2.1
  have cross := (List.pairwise_append.mp checked).2.2
  have separate (offset : Nat) (inside : offset ∈ [home.baseOffset, home.lengthOffset]) : offset ≠ layout.savedLink := by
    have offsetMember : offset ∈ layout.homes.map (·.offset) ++
        layout.descriptors.flatMap (fun d => [d.baseOffset, d.lengthOffset]) ++ layout.results ++ layout.temporaries := by
      simp only [List.mem_append, List.mem_flatMap, List.mem_cons, List.not_mem_nil, or_false]
      exact Or.inl (Or.inl (Or.inr ⟨home, hm, by simpa using inside⟩))
    have separate := cross _ offsetMember layout.savedLink (by simp)
    intro same
    rw [same] at separate
    rcases separate with h | h <;> omega
  exact ⟨separate _ (by simp), separate _ (by simp)⟩

theorem prologue_prefix (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (fn : Function) (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (prepared : Prepared) (ready : PreparedBindings image a ir callee prepared s)
    (descriptors : PreparedDescriptors a callee prepared s)
    (supplied : ∀ name ∈ prepared.supplied, name ∈ fn.params.flatMap parameterNames)
    (start finish : Nat) (window : Window whole (prologue fn callee) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t loadStart, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 loadStart ∧
      Window whole (parameterLoads fn callee) loadStart finish ∧
      PreparedBindings image a ir callee prepared t ∧ PreparedDescriptors a callee prepared t ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + callee.savedLink)) 8 = s.machine.x 30 ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + callee.savedLink)) ∧
      (∀ home ∈ callee.homes, parameterHome fn home = false →
        t.machine.mem.readLE (homeAddress a callee home) 8 = 0 ∧ SlotInitialized t (homeAddress a callee home)) ∧
      LiveSlotsSame image a ir s t := by
  rw [prologue_factor] at window
  obtain ⟨_, savedEnd, saveWindow, rest⟩ := window_bind whole _ _ (tail_slot _ _ _ _)
    (fun _ => tail_bind _ _ (tail_constant _ _) (fun _ => tail_bind _ _ (tail_zeroLoop _ _ _)
      (fun _ => tail_parameterLoads _ _))) start finish window
  obtain ⟨_, zeroStart, constantWindow, rest⟩ := window_bind whole _ _ (tail_constant _ _)
    (fun _ => tail_bind _ _ (tail_zeroLoop _ _ _) (fun _ => tail_parameterLoads _ _)) savedEnd finish rest
  obtain ⟨_, loadStart, zeroWindow, loadWindow⟩ := window_bind whole _ _ (tail_zeroLoop _ _ _)
    (fun _ => tail_parameterLoads _ _) zeroStart finish rest
  obtain ⟨u, saveSegment, uData, uPC, saved, linkInit, saveSame, saveLive, _⟩ :=
    register_store_window p candidate image static a ir s data whole labels all bytes gathered pools resolved
      callee member fresh 30 (by decide) callee.savedLink (live_is_slot callee _ (live_link callee))
      start savedEnd saveWindow pc
  obtain ⟨v, constantSegment, vData, vPC, zero, memory, initialized⟩ :=
    constant_zero_window p candidate image static a ir u uData whole labels all bytes gathered pools resolved
      savedEnd zeroStart constantWindow uPC
  obtain ⟨t, zeroSegment, tData, tPC, _, cleared, zeroSame, zeroLive⟩ :=
    zero_loop p candidate image static a ir v vData whole labels all bytes gathered pools resolved fn callee member fresh
      callee.homes (fun _ hm => hm) (home_offsets_unique p image.allocation static.allocation callee member)
      zeroStart loadStart zeroWindow vPC zero
  have nonHomeSame (offset : Nat) (slot : offset ∈ nonHomeSlots callee) :
      SlotSame v t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) := by
    apply zeroSame offset (nonHome_slot callee offset slot)
    intro home hm _
    exact Ne.symm (home_nonHome_ne p image.allocation static.allocation callee member home hm offset slot)
  have linkSame := slotSame_trans u v t _ (slotSame_readOnly u v _ memory initialized)
    (nonHomeSame callee.savedLink (by simp [nonHomeSlots]))
  refine ⟨t, loadStart, (saveSegment.trans constantSegment).trans zeroSegment, tData, tPC, loadWindow,
    ?_, ?_, linkSame.1.trans saved, slotSame_initialized u t _ linkSame linkInit, cleared,
    liveSlotsSame_trans image a ir s v t
      (liveSlotsSame_trans image a ir s u v saveLive (liveSlotsSame_readOnly image a ir u v memory initialized)) zeroLive⟩
  · intro binding bm suppliedName
    apply ReadyBinding.transport image a ir callee prepared.state prepared.state s t binding (ready binding bm suppliedName) rfl
    intro home hm name
    have param : parameterHome fn home = true := parameterHome_of_supplied fn home
      (by rw [name]; exact supplied binding.decl.name suppliedName)
    have saveFrame := saveSame home.offset (home_is_slot callee home hm)
      (home_nonHome_ne p image.allocation static.allocation callee member home hm callee.savedLink (by simp [nonHomeSlots]))
    have zeroFrame := zeroSame home.offset (home_is_slot callee home hm) (by
      intro other om nonparam equal
      have same := home_offset_unique p image.allocation static.allocation callee member home other hm om equal
      rw [← same, param] at nonparam
      contradiction)
    exact slotSame_trans s v t _
      (slotSame_trans s u v _ saveFrame (slotSame_readOnly u v _ memory initialized)) zeroFrame
  · intro buffer bm
    apply ReadyDescriptor.transport a callee s t buffer (descriptors buffer bm)
    intro home hm name
    have slots := live_descriptor callee home hm
    constructor
    all_goals
      apply slotSame_trans s v t _
      · apply slotSame_trans s u v _
        · apply saveSame
          · first | exact live_is_slot callee _ slots.1 | exact live_is_slot callee _ slots.2
          · first
              | exact (descriptor_link_ne p image.allocation static.allocation callee member home hm).1
              | exact (descriptor_link_ne p image.allocation static.allocation callee member home hm).2
        · exact slotSame_readOnly u v _ memory initialized
      · apply nonHomeSame
        simp only [nonHomeSlots, List.mem_append, List.mem_flatMap, List.mem_cons, List.not_mem_nil, or_false]
        first
          | exact Or.inl (Or.inl (Or.inl ⟨home, hm, Or.inl rfl⟩))
          | exact Or.inl (Or.inl (Or.inl ⟨home, hm, Or.inr rfl⟩))

#print axioms prologue_prefix
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
