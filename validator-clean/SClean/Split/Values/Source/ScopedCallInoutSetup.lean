/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallInoutSetup.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedCallPointer
import SClean.Split.Values.Source.ScopedCallStoreRegister
import S4Homes.Recipe.CallRows.CallEntry.InoutSetup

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

theorem pointer_setup (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : S4Homes.Context) (context : S4Homes.Recipe.CallRows.ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (name actual : Name) (start finish : Nat)
    (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (S4Homes.Recipe.CallRows.CallEntry.pointerArgument ctx callee name actual) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ source target t, contextHome ctx actual = .ok source ∧ FragmentV1Alloc.home callee name = .ok target ∧
      source.register = none ∧ PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem.readLE (homeAddress a callee target) 8 = resultTarget a s ctx.frame source ∧
      SlotInitialized t (homeAddress a callee target) ∧
      (∀ previous ∈ callee.slots, previous ≠ target.offset →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous))) ∧
      LiveSlotsSame image a ir s t := by
  obtain ⟨source, target, sourceFound, targetFound, sourceMemory⟩ :=
    S4Homes.Recipe.CallRows.CallEntry.pointerArgument_homes whole ctx callee name actual start finish window
  have sourceMember := (S4Homes.Recipe.CallRows.CallEntry.contextHome_member p image ir ctx context actual source sourceFound).1
  have targetMember := (S4Homes.Recipe.CallRows.CallEntry.home_lookup callee name target targetFound).1
  have slice := S4Homes.Recipe.CallRows.CallEntry.window_resolved p candidate image static whole labels all bytes gathered pools resolved
    _ start finish window
  obtain ⟨finishAt, aligned, _, instructions⟩ := S4Homes.Recipe.CallRows.CallEntry.ActionSliceAt.code image labels all _ start finish _
    (S4Homes.Recipe.CallRows.CallEntry.pointerArgument_code ctx callee name actual source target sourceFound targetFound sourceMemory)
    slice
  obtain ⟨ghostPC, original⟩ := data
  have located := Simulation.Expressions.located_slice image a s start _
    (forwardAddress_linear ctx.frame source callee target.offset) instructions aligned original.snapshot.1 pc
  have parts := (Word.located_append image (compactHomePointer ctx.frame source)
    (compactMemoryAt false .x 0 6 (callee.offset + target.offset)) s).mp located
  obtain ⟨middle, middleEq, pointerSegment, middleData, memory, initialized, pointer⟩ :=
    encoded_homePointer scopeFrame codeBase p candidate image static smallFrame smallImage a ir s ⟨ghostPC, original⟩ ctx.frame context.2.2.2.2.2.1
      context.2.2.2.2.2.2.1 source sourceMember parts.1
  have storeLocated : Word.Located image (compactMemoryAt false .x 0 6 (callee.offset + target.offset)) middle := by
    simpa only [middleEq] using parts.2
  obtain ⟨t, same, storeSegment, resultData, stored, targetInitialized⟩ :=
    encoded_argument_store scopeFrame codeBase p candidate image static smallFrame smallImage a ir middle middleData callee member fresh
      target.offset (home_is_slot callee target targetMember) 0 (by decide) storeLocated
  have wholeEq : t = Word.execute (forwardAddress ctx.frame source callee target.offset) s := by
    rw [same, middleEq, forwardAddress, Word.execute_append]
  refine ⟨source, target, t, sourceFound, targetFound, sourceMemory,
    PublicSegments.trans pointerSegment storeSegment, resultData, ?_, stored.trans pointer, targetInitialized, ?_, ?_⟩
  · rw [wholeEq, Word.execute_machine, linear_pc _ _ (forwardAddress_linear _ _ _ _), pc, finishAt]
    rw [BitVec.ofNat_add, BitVec.add_assoc]
  · intro previous hp different
    have before : SlotSame s middle (a.frames + BitVec.ofNat 64 (callee.offset + previous)) :=
      ⟨congrArg (fun mem : Mem => mem.readLE _ 8) memory, fun j hj => congrFun initialized _⟩
    have base : middle.machine.x 6 = a.frames := by obtain ⟨_, related⟩ := middleData; exact related.frameBase
    have afterStore : SlotSame middle t (a.frames + BitVec.ofNat 64 (callee.offset + previous)) := by
      rw [same]
      exact store_slotSame a middle 0 _ _ base (by decide)
        (allocation_local_slot_separate p image.allocation static.allocation a.frames original.artifactEntry.frameNoWrap
          callee member previous target.offset hp (home_is_slot callee target targetMember) different)
    exact slotSame_trans s middle t _ before afterStore
  · apply liveSlotsSame_trans image a ir s middle t
    · exact liveSlotsSame_readOnly image a ir s middle memory initialized
    · rw [same]
      exact S4Homes.Recipe.CallRows.CallEntry.argument_store_liveSlotsSame p candidate image static a ir middle middleData callee member fresh
        target.offset (home_is_slot callee target targetMember) 0 (by decide)

#print axioms pointer_setup
end SClean.Split.Values.Source.ScopedCall
