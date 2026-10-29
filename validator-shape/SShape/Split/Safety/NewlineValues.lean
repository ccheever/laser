import SShape.Split.Safety.NewlineData

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — check the cursor and unchanged live register obligations at both guarded-loop exits.
namespace SShape.Split.Safety.Newline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem exit_demands : (Local.live 91).all (fun q => decide (q ∉ [0,1,3] ∧ q ∈ Local.live 76)) = true ∧
    (32 ∉ Local.live 91) := by decide +kernel

theorem continue_demands : (Local.live 76).all (fun q => decide (q = 13 ∨ q ∉ [0,1,3,13])) = true ∧
    (32 ∉ Local.live 76) := by decide +kernel

theorem exit_values (run : Run) (source target : FragmentV1Machine.State) (old new : List Instr)
    (related : Related run 76 source target) (oldFrames : old.all frameOnly = true) (newFrames : new.all frameOnly = true)
    (oldChanges : old.all (changesOnly [0,1,3]) = true) (newChanges : new.all (changesOnly [0,1,3]) = true) :
    EqualLive (Local.live 91) (Word.execute old source).machine (Word.execute new target).machine := by
  constructor
  · intro q member
    have demand := of_decide_eq_true (List.all_eq_true.mp exit_demands.1 q.val member)
    rw [frameOnly_register old [0,1,3] source oldFrames oldChanges q demand.1,
      frameOnly_register new [0,1,3] target newFrames newChanges q demand.1]
    exact related.values.1 q demand.2
  · intro member
    exact False.elim (exit_demands.2 member)

theorem continue_values (run : Run) (source target : FragmentV1Machine.State) (old new : List Instr)
    (related : Related run 76 source target) (oldFrames : old.all frameOnly = true) (newFrames : new.all frameOnly = true)
    (oldChanges : old.all (changesOnly [0,1,3,13]) = true) (newChanges : new.all (changesOnly [0,1,3,13]) = true)
    (oldCursor : (Word.execute old source).machine.x 13 = source.machine.x 13+1)
    (newCursor : (Word.execute new target).machine.x 13 = target.machine.x 13+1) :
    EqualLive (Local.live 76) (Word.execute old source).machine (Word.execute new target).machine := by
  constructor
  · intro q member
    rcases of_decide_eq_true (List.all_eq_true.mp continue_demands.1 q.val member) with cursor | outside
    · have same : q = (13 : Fin 31) := Fin.ext cursor
      subst q
      rw [oldCursor,newCursor,related.values.1 13 (by decide +kernel)]
    · rw [frameOnly_register old [0,1,3,13] source oldFrames oldChanges q outside,
        frameOnly_register new [0,1,3,13] target newFrames newChanges q outside]
      exact related.values.1 q member
  · intro member
    exact False.elim (continue_demands.2 member)

end SShape.Split.Safety.Newline
