import SInline.RootFinal
import SInline.RootPhysicalFront
import SInline.RootPhysicalExit
import SInline.RootSnapshotStage
import SInline.RootSuccessStage
import SInline.RootEofStage

-- @ref LLP 0002.003#118-s4-the-route — reuse one joint root relation; only indentation/scanner composition and refusal recovery remain explicit local transitions.
namespace SInline.RootReplay
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

structure Rows : Prop where
  indentationScan : ∀ a base c d, RootCheckpoints.Facts a (.afterSnapshot base) c d →
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.Facts a (.recovery base) t u
  refusal : ∀ a base c d, RootCheckpoints.Facts a (.recovery base) c d →
    c.frame.read c.state "refusal@6753" ≠ .ok (u32 0) →
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.To a Stages.HeaderOrExit t u

 theorem after_chunk (o : S4Shape.V2.RootJoint.Origin) (before : RootRelation.State o stage c d)
    (chunk : RootCheckpoints.Chunk o.af c d t u) (facts : RootCheckpoints.Facts o.af next t u) :
    RootRelation.State o next t u := by
  obtain ⟨_,authority⟩ := RootRelation.protect o chunk.variant before.authority
  exact RootCheckpoints.state o facts authority

 def Advance (o : S4Shape.V2.RootJoint.Origin) : Prop :=
   ∀ stage c d, RootRelation.State o stage c d → stage = .returned ∨
     ∃ next t u, Nonempty (RootCheckpoints.Chunk o.af c d t u) ∧ RootRelation.State o next t u

 theorem from_to (o : S4Shape.V2.RootJoint.Origin) (before : RootRelation.State o stage c d)
    (transition : ∃ t u, Nonempty (RootCheckpoints.Chunk o.af c d t u) ∧ RootCheckpoints.To o.af allowed t u) :
    ∃ next t u, Nonempty (RootCheckpoints.Chunk o.af c d t u) ∧ RootRelation.State o next t u := by
  obtain ⟨t,u,⟨chunk⟩,next,_,facts⟩ := transition
  exact ⟨next,t,u,⟨chunk⟩,after_chunk o before chunk facts⟩

 private theorem header_length (facts : RootCheckpoints.Facts a (.header previous) c d) : c.todo.length = 3 := by
   obtain ⟨h,equal,_,inv⟩ := facts.source
   rw [←equal,inv.2.2.2.2.2.1]
   rfl

 private theorem eof_length (facts : RootCheckpoints.Facts a .eof c d) : c.todo.length = 2 := by
   obtain ⟨_,_,_,_,_,_,_,_,_,_,_,todo⟩ := facts.source
   rw [todo]
   rfl

 theorem advance_of_rows (rows : Rows) (o : S4Shape.V2.RootJoint.Origin) : Advance o := by
  intro stage c d before
  have facts := RootCheckpoints.facts before
  cases stage with
  | header previous =>
    by_cases empty : c.frame.read c.state "s@5117.base" = c.frame.read c.state "n@4773"
    · obtain ⟨t,u,⟨prefix_⟩,after⟩ := RootPhysicalExit.replay o previous c d before empty
      have positive : 0 < prefix_.frozen.count := by
        cases number : prefix_.frozen.count with
        | zero =>
          have path := prefix_.frozen.steps
          rw [number] at path
          cases path
          have left := header_length facts
          have right := eof_length (RootCheckpoints.facts after)
          omega
        | succ n => omega
      exact Or.inr ⟨.eof,t,u,⟨⟨prefix_.frozen.count,positive,prefix_.frozen.steps,
        ⟨prefix_.variant.count,prefix_.variant.steps,prefix_.bytes⟩⟩⟩,after⟩
    · exact Or.inr (from_to o before (RootNormal.physical o.af previous c d facts empty))
  | lineTail base =>
    obtain ⟨t,u,⟨chunk⟩,after⟩ := RootSnapshotCopy.snapshot_joint o.af base c d facts
    exact Or.inr ⟨.afterSnapshot base,t,u,⟨chunk⟩,after_chunk o before chunk after⟩
  | afterSnapshot base =>
    obtain ⟨t,u,⟨chunk⟩,after⟩ := rows.indentationScan o.af base c d facts
    exact Or.inr ⟨.recovery base,t,u,⟨chunk⟩,after_chunk o before chunk after⟩
  | recovery base =>
    by_cases zero : c.frame.read c.state "refusal@6753" = .ok (u32 0)
    · exact Or.inr (from_to o before (RootSuccessStage.replay o.af base c d facts zero))
    · exact Or.inr (from_to o before (rows.refusal o.af base c d facts zero))
  | eof =>
    obtain ⟨t,u,⟨chunk⟩,after⟩ := RootEofStage.replay o.af c d facts
    exact Or.inr ⟨.returned,t,u,⟨chunk⟩,after_chunk o before chunk after⟩
  | returned => exact Or.inl rfl

 theorem replay_to_boundary (o : S4Shape.V2.RootJoint.Origin) (advance : Advance o)
    (fuel : Nat) (stage : Stages.Stage) (c d : Config) (frozen : Result)
    (paired : RootRelation.State o stage c d) (executed : run lexerS3 fuel c = frozen)
    (returned : frozen.outcome = .returned values) :
    Nonempty (Replayed (Public o.af) (rootWrites o.af) frozen d) := by
  induction fuel using Nat.strongRecOn generalizing stage c d with
  | ind fuel ih =>
    rcases advance stage c d paired with final | ⟨next,t,u,⟨chunk⟩,after⟩
    · subst stage
      exact RootFinal.replay o.af c d (RootCheckpoints.facts paired) executed returned
    · have bound := prefix_shorter chunk.frozen executed returned
      have smaller : fuel-chunk.count < fuel := by have := chunk.positive; omega
      have remaining := returned_after_prefix chunk.frozen executed returned
      obtain ⟨tail⟩ := ih _ smaller next t u after remaining
      exact ⟨tail.prepend chunk.variant⟩

 theorem replay_of_rows (rows : Rows) (af av : EntryInput) (c d : Config) (pre : S4Shape.RootPre af c)
    (entries : S4Shape.EntryPair LaserFragment.fn_935 inlineRoot (Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract inlineProgram av d.state.mem) (pools : Callee.PoolsReady inlineProgram av d)
    (prepared : d.todo = [.stmt inlineRoot.body]) (fuel : Nat) (frozen : Result)
    (executed : run lexerS3 fuel c = frozen) (returned : frozen.outcome = .returned values) :
    Nonempty (Replayed (Public af) (rootWrites af) frozen d) := by
  obtain ⟨t,u,⟨prefix_⟩,after⟩ := RootInitialization.initialization af av c d pre entries same contract pools prepared
  have remaining := returned_after_prefix prefix_.frozen.steps executed returned
  obtain ⟨tail⟩ := replay_to_boundary _ (advance_of_rows rows _) _ _ t u frozen after remaining returned
  exact ⟨tail.prepend ⟨prefix_.variant.count,prefix_.variant.steps,prefix_.bytes⟩⟩

#print axioms advance_of_rows
#print axioms replay_to_boundary
#print axioms replay_of_rows
end SInline.RootReplay
