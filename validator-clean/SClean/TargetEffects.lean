import SClean.TargetDemandSound
import SClean.DemandSound

/-!
[inferred] Adapt actual target demand to the same checked-effect interface as
source demand. Replacing uses/definitions records does not affect demand
computation, which reads only the row's live output set.
-- @ref LLP 0002.003#34-producers — reuse generic ordinary semantics for both sides of forwarding.
-/
namespace SClean.TargetEffects
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Demand.proposal

def row (source : Demand.Row) (target : TargetDemand.Row) (effect : SPromote.Static.Effects) : Demand.Row :=
  {source with live := target.live,out := target.out,uses := effect.uses,definitions := effect.definitions}

theorem unchanged (source : Demand.Row) (target : TargetDemand.Row) (effect : SPromote.Static.Effects) (instruction : Arm64.Instr) :
    Demand.effects (row source target effect) instruction = Demand.effects {source with live := target.live,out := target.out} instruction := rfl

theorem checked (source : Demand.Row) (next : List Nat) (target : TargetDemand.Row) (instruction : Arm64.Instr)
    (checked : TargetDemand.rowCheck source next target (some instruction) = true) :
    ∃ effect, DemandSound.CheckedEffects (row source target effect) instruction := by
  obtain ⟨effect,computed,uses,carry⟩ := TargetDemandSound.effects source next target instruction checked
  exact ⟨effect,⟨(unchanged source target effect instruction).trans computed,uses,carry⟩⟩

#print axioms checked
end SClean.TargetEffects
