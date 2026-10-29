/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallSpill.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.LinearUpgrade
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.CallRows.CallEntry.SpillExecution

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

theorem encoded_spill_data (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (function : layout.function = ir.frame.function)
    (smallCode : 4*(registerCode layout false layout.homes).length < 2^64)
    (located : Word.Located image (registerCode layout false layout.homes) s) :
    ∃ t, t = Word.execute (registerCode layout false layout.homes) s ∧ PublicSegments.Segment image scopeFrame codeBase s t ∧
      DataRel p image a ir t ∧
      (∀ home ∈ layout.homes, ∀ r, home.register = some r →
        t.machine.mem.readLE (homeAddress a layout home) 8 = s.machine.x r ∧ SlotInitialized t (homeAddress a layout home)) ∧
      (∀ other ∈ image.allocation.frames, other ≠ layout → ∀ offset ∈ other.slots,
        SlotSame s t (a.frames + BitVec.ofNat 64 (other.offset + offset)))  := by
  obtain ⟨target,same,segment,next,spilled,others⟩ := S4Homes.Recipe.CallRows.CallEntry.encoded_spill_data
    p candidate image static a ir s data layout member function located
  subst target
  exact ⟨_,rfl,LinearUpgrade.segment _ segment smallImage smallCode (registerCode_linear _ _ _) located scopeFrame codeBase
    (EntryScope.free_path scopeFrame codeBase _ s
      (FreeRecipes.register_code p image.allocation static.allocation smallFrame layout member false layout.homes (fun _ present => present))),
    next,spilled,others⟩

#print axioms encoded_spill_data
end SClean.Split.Values.Source.ScopedCall
