import SInline.RootTabStage
import SInline.RootNestedPair
import SInline.RootEqualPair
import SInline.RootPushStage
import SInline.RootRows

-- @ref LLP 0002.003#118-s4-the-route — discharge every indentation classifier arm except the explicit pop transition, retaining the original joint relation.
namespace SInline.RootIndentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def PopReplay : Prop := ∀ (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (depth : Nat),
  SnapshotReady a c l s depth →
  Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d) →
  LiveFrame inlineRoot d → d.frame.read d.state "refusal@6753" = .ok (u32 0) →
  d.todo = .stmt RootSnapshotCode.afterSnapshot :: RootCode.marker l.header.s.base a.n →
  s.depth=0 → l.tab=false → l.pos-s.base < levelIndent c a.scratch (l.header.count-1) →
  ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.Facts a (.recovery l.header.s.base) t u

theorem replay (calls : RootScan.Calls) (scan : S4Shape.Callee.ScanRefines inlineProgram inlineScan)
    (pop : PopReplay) : RootReplay.IndentationScan := by
  intro a base c d aligned
  obtain ⟨l,s,depth,baseEq,ready⟩ := aligned.source
  subst base
  have todo : d.todo = .stmt RootSnapshotCode.afterSnapshot :: RootCode.marker l.header.s.base a.n := aligned.todo
  have zero : d.frame.read d.state "refusal@6753" = .ok (u32 0) := aligned.extra
  by_cases flat : s.depth=0
  · cases tab : l.tab with
    | true => exact tab_replay a c d l s depth ready aligned.pair aligned.live zero todo flat tab
    | false =>
      by_cases same : levelIndent c a.scratch (l.header.count-1) = l.pos-s.base
      · exact equal_replay calls scan a c d l s depth ready aligned.pair aligned.live zero todo flat tab same
      · by_cases larger : levelIndent c a.scratch (l.header.count-1) < l.pos-s.base
        · exact push_replay calls scan a c d l s depth ready aligned.pair aligned.live zero todo flat tab larger
        · exact pop a c d l s depth ready aligned.pair aligned.live zero todo flat tab (by omega)
  · exact nested_replay calls scan a c d l s depth ready aligned.pair aligned.live zero todo (by omega)

#print axioms replay
end SInline.RootIndentation
