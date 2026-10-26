import S4Shape.V2.RootJoint.NestedPair
import S4Shape.V2.RootJoint.EqualPair

-- @ref LLP 0002.003.001#3-how-v2s-semantic-rows-are-proved-decision-10-and-the-method-panel — one indentation classifier feeds both canonical root fields.
namespace S4Shape.V2.RootJoint.Indentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open RootMemory RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def Changed : Prop := ∀ (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (depth : Nat),
  SnapshotReady a c l s depth → Stages.StatePair a (.afterSnapshot l.header.s.base) c d →
  d.frame.read d.state "refusal@6753" = .ok (u32 0) →
  d.todo = .stmt Stages.afterSnapshot :: Stages.marker l.header.s.base a.n →
  s.depth = 0 → l.tab = false → levelIndent c a.scratch (l.header.count-1) ≠ l.pos-s.base →
  ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites a) c d t u) ∧
    JointStages.Aligned a (.recovery l.header.s.base) t u

theorem replay (calls : Scan.Calls) (changed : Changed) (scan : ScanRefines) (a : EntryInput) (base : Nat) :
    JointStages.StageTransition a (.afterSnapshot base) (fun stage => stage = .recovery base) := by
  intro c d aligned _
  obtain ⟨⟨⟨l,s,depth,baseEq,ready⟩,pair,todoV⟩,zeroV⟩ := aligned
  subst base
  have zero : d.frame.read d.state "refusal@6753" = .ok (u32 0) := zeroV
  have todo : d.todo = .stmt Stages.afterSnapshot :: Stages.marker l.header.s.base a.n := todoV
  have result : ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites a) c d t u) ∧
      JointStages.Aligned a (.recovery l.header.s.base) t u := by
    by_cases flat : s.depth = 0
    · cases tab : l.tab with
      | true => exact tab_replay a c d l s depth ready pair zero todo flat tab
      | false =>
        by_cases same : levelIndent c a.scratch (l.header.count-1) = l.pos-s.base
        · exact equal_replay calls scan a c d l s depth ready pair zero todo flat tab same
        · exact changed a c d l s depth ready pair zero todo flat tab same
    · exact nested_replay calls scan a c d l s depth ready pair zero todo (by omega)
  obtain ⟨t,u,chunk,after⟩ := result
  exact ⟨t,u,chunk,.recovery _,rfl,after⟩

#print axioms replay
end S4Shape.V2.RootJoint.Indentation
