import SInline.RootScanCopy
import SInline.RootTrace
import SInline.RootCheckpoints
import SInline.RootSuccessCode

-- @ref LLP 0002.003#118-s4-the-route — join any proved indentation prefix to the same actual prepared scan call.
namespace SInline.RootScan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem finish (calls : Calls) (scan : S4Shape.Callee.ScanRefines inlineProgram inlineScan) (a : EntryInput) (c d p q : Config)
    (l : Line) (s : LexState) (count savedDepth : Nat)
    (pathF : Path a c p) (pathV : RootTrace a inlineRoot (rootWrites a) [] d q)
    (liveV : LiveFrame inlineRoot d)
    (positive : 0 < pathF.count)
    (todoF : p.todo = .stmt (scanTail scanSite) :: recoveryTasks l.header.s.base a.n)
    (todoV : q.todo = .stmt tailV :: .stmt RootSuccessCode.recovery :: .stmt RootSuccessCode.advance :: RootCode.marker l.header.s.base a.n)
    (ready : ScanBoundary a {p with todo := recoveryTasks l.header.s.base a.n} l s count savedDepth)
    (pair : Stages.StatePair a (.recovery l.header.s.base) p (Projection.config S4Shape.V2.shapeRoot.locals.length q)) :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧
      RootCheckpoints.Facts a (.recovery l.header.s.base) t u := by
  let cf := {p with todo := recoveryTasks l.header.s.base a.n}
  let dv := {q with todo := .stmt RootSuccessCode.recovery :: .stmt RootSuccessCode.advance :: RootCode.marker l.header.s.base a.n}
  obtain ⟨t,u,after,code,badCol,h,g,e,f,scanned,paired⟩ := tail_pair calls scan a cf dv l s count savedDepth ready
    (AttributeStep.pair_todo pair _ _) (Split.live_todo (Split.live_after liveV pathV.effect) _) rfl
  have startF : {cf with todo := .stmt (scanTail scanSite) :: cf.todo} = p := Split.restore_todo todoF
  have startV : {dv with todo := .stmt tailV :: dv.todo} = q := Split.restore_todo todoV
  have restF : Steps lexerS3 h.count p t := by simpa only [startF] using h.segment.path
  have restV : Steps inlineProgram g.count q u := by simpa only [startV] using g.segment.path
  refine ⟨t,u,⟨⟨pathF.count+h.count,by omega,pathF.steps.trans restF,
    ⟨pathV.count+g.count,pathV.steps.trans restV,?_⟩⟩⟩,?_⟩
  · exact (CallLockstep.effect_bytes pathV.effect).trans (CallLockstep.effect_bytes f)
  · refine ⟨⟨l,after,count,savedDepth,code,badCol,rfl,scanned⟩,paired,
      Split.live_after (Split.live_todo (Split.live_after liveV pathV.effect) _) f,?_,trivial⟩
    have taskShape : RootCode.stageTasks a (.recovery l.header.s.base) = dv.todo := rfl
    rw [taskShape]
    cases g.segment <;> assumption

#print axioms finish
end SInline.RootScan
