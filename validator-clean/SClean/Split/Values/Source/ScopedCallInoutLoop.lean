/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallInoutLoop.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedCallInoutSetup
import S4Homes.Recipe.CallRows.CallEntry.InoutLoop

/-!
[inferred] Strengthen actual call-entry storage paths with public scope while
retaining the configured source, allocation and complete home-relation proofs.
-- @ref LLP 0002.003#118-s4-the-route — retain scope through private call setup and callee ingress.
-/
namespace SClean.Split.Values.Source.ScopedCall
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc FragmentV1Machine
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.CallRows S4Homes.Recipe.CallRows.CallEntry
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Frames.CallEntry
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem pointer_loop (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : S4Homes.Context) (context : S4Homes.Recipe.CallRows.ContextAt p image ir ctx)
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
    (start finish : Nat) (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (S4Homes.Recipe.CallRows.CallEntry.pointerLoop ctx callee pairs) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧ S4Homes.Recipe.CallRows.CallEntry.PointerClaims image a ir callee pairs t ∧
      (∀ home ∈ callee.homes, home.name ∉ pairs.map (fun pair => pair.1.decl.name) →
        SlotSame s t (homeAddress a callee home)) ∧
      DescriptorSlotsSame a callee s t ∧ LiveSlotsSame image a ir s t := by
  induction pairs generalizing s start with
  | nil =>
    obtain ⟨fresh, value, output, before, after, run, items, hs, hf, _⟩ := window
    have outputEq : output = {fresh} := by cases run; rfl
    have finishEq : finish = start := by simpa only [outputEq, List.reverse_nil, itemBytes, Nat.add_zero] using hf
    refine ⟨s, PublicSegments.refl image scopeFrame codeBase s, data, finishEq.symm ▸ pc, ?_, ?_, ?_, ?_⟩
    · intro pair impossible; cases impossible
    · intro home hm absent; exact ⟨rfl, by intros; rfl⟩
    · intro home hm; exact ⟨⟨rfl, by intros; rfl⟩, ⟨rfl, by intros; rfl⟩⟩
    · intro owner active layout lm function offset slot; exact ⟨rfl, by intros; rfl⟩
  | cons pair pairs ih =>
    rw [S4Homes.Recipe.CallRows.CallEntry.pointerLoop_cons] at window
    obtain ⟨_, middleByte, firstWindow, restWindow⟩ := S4Homes.Recipe.CallRows.CallEntry.window_bind whole _ _ (S4Homes.Recipe.CallRows.CallEntry.tail_pointerArgument _ _ _ _)
      (fun _ => S4Homes.Recipe.CallRows.CallEntry.tail_pointerLoop _ _ _) start finish window
    obtain ⟨source, target, middle, sourceFound, targetFound, sourceMemory,
      firstSegment, middleData, middlePC, stored, initialized, preserved, firstLive⟩ :=
      pointer_setup scopeFrame codeBase p candidate image static smallFrame smallImage a ir s ctx context data whole labels all bytes gathered pools resolved
        callee member fresh pair.1.decl.name pair.2.decl.name start middleByte firstWindow pc
    have targetFacts := S4Homes.Recipe.CallRows.CallEntry.home_lookup callee pair.1.decl.name target targetFound
    have targetType := S4Homes.Recipe.CallRows.CallEntry.formal_home_type p candidate image static fn fnMember callee member function frame declarations names
      pair.1 (targets pair (by simp)) target targetFacts.1 targetFacts.2
    obtain ⟨ghostPC, original⟩ := data
    have callerNames := S4Homes.Recipe.CallRows.CallEntry.frame_binding_names static ir original.frameShape.1
    have sourceLookup := binding_lookup_of_member ir.frame callerNames pair.2 (sources pair (by simp))
    obtain ⟨sourceType, stable⟩ := S4Homes.Recipe.CallRows.CallEntry.borrowed_input p candidate image static a ir s ctx context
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
    refine ⟨t, PublicSegments.trans firstSegment restSegment, tData, tPC, ?_, ?_, ?_,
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
      have offsetDifferent := S4Homes.Recipe.CallRows.CallEntry.home_offsets_ne p candidate image static callee member home target hm targetFacts.1 headDifferent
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
end SClean.Split.Values.Source.ScopedCall
