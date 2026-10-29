/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallSetupContract.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExpressions
import S4Homes.Recipe.CallRows.CallEntry.SetupComplete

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

def SetupCorrect (scopeFrame codeBase : Addr) (p : Program) (image : Image) : Prop :=
  ∀ (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (related : S4Homes.StateRel p image a ir s)
    (destinations : List Name) (name : Name) (args : List CallArg) (tail : List Task)
    (preparedCall : prepareCall p {ir with todo := tail} destinations name args = .ok next)
    (syn : S4Homes.Recipe.CallRows.CallEntry.Syntax p image a ir s destinations name args tail),
    ∃ frame state prepared spilled t,
      allocateFrame syn.fn ir.state = .ok (frame, state) ∧
      prepareArgs ir.frame {callee := frame, state} syn.fn.params args = .ok prepared ∧
      next = ⟨prepared.state,
        {prepared.callee with buffers := prepared.callee.buffers ++ ir.frame.buffers.filter (·.role == .constant)},
        [.stmt syn.fn.body], ⟨ir.frame, tail, destinations⟩ :: ir.callers⟩ ∧
      PublicSegments.Segment image scopeFrame codeBase s spilled ∧ PublicSegments.Segment image scopeFrame codeBase spilled t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 syn.argumentsEnd ∧
      SourcePrepared syn.fn ir.state.nextCell ir.frame ir.state prepared ∧
      PreparedBindings image a ir syn.callee prepared t ∧ PreparedDescriptors a syn.callee prepared t ∧
      (∀ home ∈ syn.ctx.frame.homes, ∀ r, home.register = some r →
        spilled.machine.mem.readLE (homeAddress a syn.ctx.frame home) 8 = s.machine.x r ∧ SlotInitialized spilled (homeAddress a syn.ctx.frame home)) ∧
      LiveSlotsSame image a ir spilled t
end SClean.Split.Values.Source.ScopedCall
