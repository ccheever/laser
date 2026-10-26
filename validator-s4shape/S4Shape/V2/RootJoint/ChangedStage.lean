import S4Shape.V2.RootJoint.IndentationStage
import S4Shape.V2.RootJoint.PushStage

-- @ref LLP 0002.003.001#3-how-v2s-semantic-rows-are-proved-decision-10-and-the-method-panel — remove the proved push arm from the only remaining lexical root row.
namespace S4Shape.V2.RootJoint.Indentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open RootMemory RootSplit

def PopReplay : Prop := ∀ (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (depth : Nat),
  SnapshotReady a c l s depth → Stages.StatePair a (.afterSnapshot l.header.s.base) c d →
  d.frame.read d.state "refusal@6753" = .ok (u32 0) →
  d.todo = .stmt Stages.afterSnapshot :: Stages.marker l.header.s.base a.n →
  s.depth = 0 → l.tab = false → l.pos-s.base < levelIndent c a.scratch (l.header.count-1) →
  ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites a) c d t u) ∧
    JointStages.Aligned a (.recovery l.header.s.base) t u

theorem changed_of_pop (emits : PushEmit.Calls) (calls : Scan.Calls)
    (emit : EmitRefines) (scan : ScanRefines) (pop : PopReplay) : Changed := by
  intro a c d l s depth ready pair zero todo flat tab different
  by_cases larger : levelIndent c a.scratch (l.header.count-1) < l.pos-s.base
  · exact push_replay emits calls emit scan a c d l s depth ready pair zero todo flat tab larger
  · exact pop a c d l s depth ready pair zero todo flat tab (by omega)

#print axioms changed_of_pop
end S4Shape.V2.RootJoint.Indentation
