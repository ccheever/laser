import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.BorrowInputs
import S4Homes.Recipe.CallRows.CallEntry.Value

/-!
[inferred] A complete inout bundle forwards each typed field, retaining
earlier fields and all previously supplied names outside the bundle.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose real address forwarding in source field order.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Frames
open Simulation.Frames.CallEntry (StableCell SourcePrepared PreparedBindings ReadyBinding DescriptorSlotsSame
  rootBindings_mapM rootBindings_names_eq binding_lookup_of_member liveSlotsSame_trans home_descriptor_ne)
set_option backward.isDefEq.respectTransparency false

def pointerLoop (ctx : Context) (callee : FunctionFrame) (pairs : List (Binding × Binding)) : Build PUnit :=
  forIn pairs PUnit.unit fun (target, source) _ => do
    pointerArgument ctx callee target.decl.name source.decl.name
    pure (.yield PUnit.unit)

def PointerClaims (image : Image) (a : EntryInput) (ir : Config) (callee : FunctionFrame)
    (pairs : List (Binding × Binding)) (s : FragmentV1Machine.State) : Prop :=
  ∀ pair ∈ pairs, ∃ home ∈ callee.homes,
    home.name = pair.1.decl.name ∧ home.ty = pair.1.decl.ty ∧
    SlotInitialized s (homeAddress a callee home) ∧ ∃ addr,
      StableCell image a ir pair.2.cell home.ty addr ∧ s.machine.mem.readLE (homeAddress a callee home) 8 = addr

theorem tail_pointerArgument (ctx : Context) (callee : FunctionFrame) (name actual : Name) :
    Tail (pointerArgument ctx callee name actual) := by
  unfold pointerArgument
  repeat' first
    | exact tail_lift _
    | exact tail_error _
    | exact tail_pure _
    | exact tail_homePointer _ _ _
    | exact tail_slot _ _ _ _
    | refine tail_bind _ _ ?_ (fun value => ?_) <;> (try dsimp only)
    | split

theorem tail_pointerLoop (ctx : Context) (callee : FunctionFrame) (pairs : List (Binding × Binding)) :
    Tail (pointerLoop ctx callee pairs) := by
  unfold pointerLoop
  apply tail_forIn
  intro pair acc
  exact tail_bind _ _ (tail_pointerArgument _ _ _ _) (fun _ => tail_pure _)

theorem pointerLoop_cons (ctx : Context) (callee : FunctionFrame) (pair : Binding × Binding)
    (pairs : List (Binding × Binding)) : pointerLoop ctx callee (pair :: pairs) = (do
      pointerArgument ctx callee pair.1.decl.name pair.2.decl.name
      pointerLoop ctx callee pairs) := by
  simp only [pointerLoop, List.forIn_cons, bind_assoc, pure_bind]

theorem pointer_loop (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (fn : Function) (fnMember : fn ∈ p.functions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (frame : Frame) (declarations : frame.bindings.map (·.decl) = fn.locals)
    (names : (frame.bindings.map (·.decl.name)).Nodup)
    (pairs : List (Binding × Binding)) (unique : (pairs.map (fun pair => pair.1.decl.name)).Nodup)
    (targets : ∀ pair ∈ pairs, pair.1 ∈ frame.bindings)
    (sources : ∀ pair ∈ pairs, pair.2 ∈ ir.frame.bindings)
    (typed : ∀ pair ∈ pairs, pair.1.decl.ty = pair.2.decl.ty)
    (start finish : Nat) (window : Window whole (pointerLoop ctx callee pairs) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧ PointerClaims image a ir callee pairs t ∧
      (∀ home ∈ callee.homes, home.name ∉ pairs.map (fun pair => pair.1.decl.name) →
        SlotSame s t (homeAddress a callee home)) ∧
      DescriptorSlotsSame a callee s t ∧ LiveSlotsSame image a ir s t := by
  induction pairs generalizing s start with
  | nil =>
    obtain ⟨fresh, value, output, before, after, run, items, hs, hf, _⟩ := window
    have outputEq : output = {fresh} := by cases run; rfl
    have finishEq : finish = start := by simpa only [outputEq, List.reverse_nil, itemBytes, Nat.add_zero] using hf
    refine ⟨s, Word.Segment.refl image s, data, finishEq.symm ▸ pc, ?_, ?_, ?_, ?_⟩
    · intro pair impossible; cases impossible
    · intro home hm absent; exact ⟨rfl, by intros; rfl⟩
    · intro home hm; exact ⟨⟨rfl, by intros; rfl⟩, ⟨rfl, by intros; rfl⟩⟩
    · intro owner active layout lm function offset slot; exact ⟨rfl, by intros; rfl⟩
  | cons pair pairs ih =>
    rw [pointerLoop_cons] at window
    obtain ⟨_, middleByte, firstWindow, restWindow⟩ := window_bind whole _ _ (tail_pointerArgument _ _ _ _)
      (fun _ => tail_pointerLoop _ _ _) start finish window
    obtain ⟨source, target, middle, sourceFound, targetFound, sourceMemory,
      firstSegment, middleData, middlePC, stored, initialized, preserved, firstLive⟩ :=
      pointer_setup p candidate image static a ir s ctx context data whole labels all bytes gathered pools resolved
        callee member fresh pair.1.decl.name pair.2.decl.name start middleByte firstWindow pc
    have targetFacts := home_lookup callee pair.1.decl.name target targetFound
    have targetType := formal_home_type p candidate image static fn fnMember callee member function frame declarations names
      pair.1 (targets pair (by simp)) target targetFacts.1 targetFacts.2
    obtain ⟨ghostPC, original⟩ := data
    have callerNames := frame_binding_names static ir original.frameShape.1
    have sourceLookup := binding_lookup_of_member ir.frame callerNames pair.2 (sources pair (by simp))
    obtain ⟨sourceType, stable⟩ := borrowed_input p candidate image static a ir s ctx context
      ⟨ghostPC, original⟩ pair.2.decl.name pair.2 source sourceLookup sourceFound sourceMemory
    have sameType : source.ty = target.ty := sourceType.trans ((typed pair (by simp)).symm.trans targetType.symm)
    have stable : StableCell image a ir pair.2.cell target.ty (resultTarget a s ctx.frame source) := by
      simpa only [sameType] using stable
    have uniqueTail : (pairs.map (fun pair => pair.1.decl.name)).Nodup := (List.nodup_cons.mp unique).2
    obtain ⟨t, restSegment, tData, tPC, claims, untouched, descriptors, restLive⟩ := ih
      middle middleData uniqueTail (fun p hp => targets p (by simp [hp])) (fun p hp => sources p (by simp [hp]))
      (fun p hp => typed p (by simp [hp])) middleByte restWindow middlePC
    have targetUntouched := untouched target targetFacts.1 (by
      rw [targetFacts.2]
      exact (List.nodup_cons.mp unique).1)
    refine ⟨t, firstSegment.trans restSegment, tData, tPC, ?_, ?_, ?_,
      liveSlotsSame_trans image a ir s middle t firstLive restLive⟩
    · intro other member
      rcases List.mem_cons.mp member with rfl | older
      · exact ⟨target, targetFacts.1, targetFacts.2, targetType,
          slotSame_initialized middle t _ targetUntouched initialized,
          resultTarget a s ctx.frame source, stable, targetUntouched.1.trans stored⟩
      · exact claims other older
    · intro home hm absent
      have headDifferent : home.name ≠ target.name := by
        rw [targetFacts.2]
        intro same
        exact absent (by simp [same])
      have offsetDifferent := home_offsets_ne p candidate image static callee member home target hm targetFacts.1 headDifferent
      have firstSame := preserved home.offset (home_is_slot callee home hm) offsetDifferent
      exact slotSame_trans s middle t _ firstSame (untouched home hm (fun member => absent (by simp [member])))
    · intro home hm
      have different := home_descriptor_ne p image.allocation static.allocation callee member target targetFacts.1 home hm
      have slots := live_descriptor callee home hm
      exact ⟨slotSame_trans s middle t _
        (preserved home.baseOffset (live_is_slot callee _ slots.1) (Ne.symm different.1)) (descriptors home hm).1,
        slotSame_trans s middle t _
        (preserved home.lengthOffset (live_is_slot callee _ slots.2) (Ne.symm different.2)) (descriptors home hm).2⟩

#print axioms pointer_loop
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
