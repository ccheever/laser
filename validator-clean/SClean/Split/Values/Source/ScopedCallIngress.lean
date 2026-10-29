/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallIngress.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedCallStoreRegister
import S4Homes.Recipe.CallRows.CallEntry.Ingress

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

theorem prologue_prefix (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (fn : Function) (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (prepared : Prepared) (ready : PreparedBindings image a ir callee prepared s)
    (descriptors : PreparedDescriptors a callee prepared s)
    (start finish : Nat) (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (S4Homes.Recipe.CallRows.CallEntry.prologue fn callee) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t loadStart, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 loadStart ∧
      S4Homes.Recipe.CallRows.CallEntry.Window whole (S4Homes.Recipe.CallRows.CallEntry.loadLoop callee fn.params) loadStart finish ∧
      PreparedBindings image a ir callee prepared t ∧ PreparedDescriptors a callee prepared t ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + callee.savedLink)) 8 = s.machine.x 30 ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + callee.savedLink)) ∧
      LiveSlotsSame image a ir s t := by
  rw [S4Homes.Recipe.CallRows.CallEntry.prologue_factor] at window
  obtain ⟨_, loadStart, saveWindow, loadWindow⟩ := S4Homes.Recipe.CallRows.CallEntry.window_bind whole _ _ (S4Homes.Recipe.CallRows.CallEntry.tail_slot _ _ _ _)
    (fun _ => S4Homes.Recipe.CallRows.CallEntry.tail_loadLoop _ _) start finish window
  obtain ⟨t, segment, data, endPC, saved, initialized, same, live, _⟩ :=
    register_store_window scopeFrame codeBase p candidate image static smallFrame smallImage a ir s data whole labels all bytes gathered pools resolved
      callee member fresh 30 (by decide) callee.savedLink (live_is_slot callee _ (live_link callee))
      start loadStart saveWindow pc
  refine ⟨t, loadStart, segment, data, endPC, loadWindow, ?_, ?_, saved, initialized, live⟩
  · intro binding bm supplied
    apply ReadyBinding.transport image a ir callee prepared.state prepared.state s t binding
      (ready binding bm supplied) rfl
    intro home hm name
    exact same home.offset (home_is_slot callee home hm)
      (home_nonHome_ne p image.allocation static.allocation callee member home hm callee.savedLink
        (by simp [Simulation.Frames.CallEntry.nonHomeSlots]))
  · intro buffer bm
    apply ReadyDescriptor.transport a callee s t buffer (descriptors buffer bm)
    intro home hm name
    have slots := live_descriptor callee home hm
    exact ⟨same _ (live_is_slot callee _ slots.1)
      (descriptor_link_ne p image.allocation static.allocation callee member home hm).1,
      same _ (live_is_slot callee _ slots.2)
      (descriptor_link_ne p image.allocation static.allocation callee member home hm).2⟩

#print axioms prologue_prefix
end SClean.Split.Values.Source.ScopedCall
