import S4Shape.V2.RootJoint.ScanCopy
import S4Shape.V2.RootJoint.VariantPath

-- @ref LLP 0002.003#118-s4-the-route — join any proved indentation prefix to the same actual prepared scan call.
namespace S4Shape.V2.RootJoint.Indentation.Scan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem finish (calls : Calls) (scan : ScanRefines) (a : EntryInput) (c d p q : Config)
    (l : Line) (s : LexState) (count savedDepth : Nat)
    (pathF : Path a c p) (pathV : VariantPath a shapeRoot (rootWrites a) [] d q)
    (positive : 0 < pathF.count)
    (todoF : p.todo = .stmt (scanTail scanSite) :: recoveryTasks l.header.s.base a.n)
    (todoV : q.todo = .stmt tailV :: .stmt Stages.recovery :: .stmt Stages.advance :: Stages.marker l.header.s.base a.n)
    (ready : ScanBoundary a {p with todo := recoveryTasks l.header.s.base a.n} l s count savedDepth)
    (pair : Stages.StatePair a (.recovery l.header.s.base) p q) :
    ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites a) c d t u) ∧
      JointStages.Aligned a (.recovery l.header.s.base) t u := by
  let cf := {p with todo := recoveryTasks l.header.s.base a.n}
  let dv := {q with todo := .stmt Stages.recovery :: .stmt Stages.advance :: Stages.marker l.header.s.base a.n}
  obtain ⟨t,u,after,code,badCol,h,g,e,f,scanned,paired⟩ := tail_pair calls scan a cf dv l s count savedDepth ready
    (AttributeStep.pair_todo pair _ _) rfl
  have startF : {cf with todo := .stmt (scanTail scanSite) :: cf.todo} = p := Split.restore_todo todoF
  have startV : {dv with todo := .stmt tailV :: dv.todo} = q := Split.restore_todo todoV
  have restF : Steps lexerS3 h.count p t := by simpa only [startF] using h.segment.path
  have restV : Steps shapeProgram g.count q u := by simpa only [startV] using g.segment.path
  refine ⟨t,u,⟨⟨pathF.count+h.count,by omega,pathF.steps.trans restF,
    ⟨pathV.count+g.count,pathV.steps.trans restV,?_⟩⟩⟩,?_,trivial⟩
  · exact (CallLockstep.effect_bytes pathV.effect).trans (CallLockstep.effect_bytes f)
  · refine ⟨⟨l,after,count,savedDepth,code,badCol,rfl,scanned⟩,paired,?_⟩
    cases g.segment <;> assumption

#print axioms finish
end S4Shape.V2.RootJoint.Indentation.Scan
