import S4Shape.V2.ScanJoint.Trace

-- @ref LLP 0002.003#118-s4-the-route — retain ordered traces in the closed scalar comment replay.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (Origin Sync Header BodyPoint Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- All scalar formals are unchanged by a comment. Both functions finish at
their own literal success return after checking their own loop annotation. -/
theorem comment : Route ScanProgress.Comment := by
  intro o b select
  let cf := {b.frozen with todo := ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)}
  have slashF : cf.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) = 47 :=
    BitVec.eq_of_toNat_eq select.2.1
  have nextF : cf.state.mem (o.af.source+BitVec.ofNat 64 (b.cursor+1)) = 47 :=
    BitVec.eq_of_toNat_eq select.2.2
  obtain ⟨f,countF,stepsF,safeF,immutableF,liveF,inv,effectF,endRead,todoF⟩ :=
    Scan.Comment.body_exit o.af (helper_summaries o.af) cf o.initial b.current o.start o.finish b.cursor
      o.available (ScanProgress.frozenTail o) (Split.live_todo b.sync.frozenLive _)
      b.sync.frozenInv b.sync.endRead b.inside slashF nextF rfl
  change Steps lexerS3 countF {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)} f at stepsF
  change AccessSafe lexerS3 o.af countF {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)} at safeF
  rw [Split.restore_todo b.frozenTodo] at stepsF safeF
  have pathF : Path lexerS3 o.af b.frozen f := ⟨countF,stepsF,safeF,immutableF,effectF.1,effectF.2.1⟩
  obtain ⟨middle,checkedV,frameV,readV,cursorV,stack⟩ := ScanValues.Comment.body_checked b select
  have callersV : middle.callers = b.variant.callers := by cases checkedV.segment <;> assumption
  have readV' : Hoare.AllocReadEffect (shapeScan.params.flatMap paramNames)
      b.variant.frame b.variant.state middle.state := by
    simpa only [ScanProgress.params_eq,Scan.scan_readonly] using readV
  have effectV : Effect shapeScan b.variant middle (fun _ => False) :=
    ScanValues.Lockstep.effect_of_alloc_read b.sync.variantLive frameV callersV readV'
  have sync : Sync o f middle b.current b.cursor := by
    refine ⟨liveF,b.sync.variantLive.after frameV callersV effectV.2.2.1 effectV.2.2.2.1,
      inv,b.sync.flags,endRead,effectF.1.trans b.sync.frozenFrame,frameV.trans b.sync.variantFrame,
      effectF.2.1.trans b.sync.frozenCallers,callersV.trans b.sync.variantCallers,?_,cursorV,?_,
      b.sync.frozenEffect.trans ((effectF.weaken (fun _ h => False.elim h)).allow_mutable (by simp)),
      b.sync.variantEffect.trans ((effectV.weaken (fun _ h => False.elim h)).allow_mutable (by simp)),
      immutable_trans b.sync.frozenImmutable immutableF,
      immutable_trans b.sync.variantImmutable checkedV.immutable,
      by rw [readV.memory]; exact b.sync.contract,
      by unfold PoolsReady; rw [frameV,readV.memory,readV.initialized]; exact b.sync.pools⟩
    · intro name member
      exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
        ((b.sync.formals name member).trans
          (effectV.2.2.2.2.2.2.2.1 name (by rw [ScanProgress.params_eq]; exact member) (by simp)).symm)
    · intro addr member
      obtain ⟨mem,init⟩ := b.sync.memory addr member
      obtain ⟨memF,initF⟩ := effectF.2.2.2.2.1 addr (by simp)
      exact ⟨memF.trans (mem.trans (congrFun readV.memory addr).symm),
        initF.trans (init.trans (congrFun readV.initialized addr).symm)⟩
  have pending : ∃ rest, middle.todo = .stmt .breakLoop :: rest := by
    cases checkedV.segment with | breakLoop _ pending _ => exact ⟨_,pending⟩
  obtain ⟨rest,pending⟩ := pending
  have nearest : loopExit false rest = .ok (.loopBreak ScanProgress.annotation :: ScanProgress.variantTail o) := by
    simpa only [pending,ScanProgress.marker,loopExit,Bool.false_eq_true,ite_false,
      Pure.pure,Except.pure] using stack false
  let atBreak := {middle with todo := .loopBreak ScanProgress.annotation :: ScanProgress.variantTail o}
  have breakStep : step shapeProgram middle = .next atBreak := by
    simp only [step,perform,pending,performStmt,nearest,Bind.bind,Except.bind,Pure.pure,Except.pure]
    rfl
  let v := {middle with todo := ScanProgress.variantTail o}
  have leaveStep : step shapeProgram atBreak = .next v :=
    step_loopBreak shapeProgram {middle with todo := ScanProgress.variantTail o}
      (ScanProgress.target_checks (sync.with_todo f.todo (ScanProgress.variantTail o)))
  have pathV0 : Path shapeProgram o.av b.variant middle := by
    have steps := checkedV.segment.path
    have safe := checkedV.safe
    change Steps shapeProgram _ {b.variant with todo := .stmt ScanProgress.body :: ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o)} middle at steps
    change AccessSafe shapeProgram o.av _ {b.variant with todo := .stmt ScanProgress.body :: ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o)} at safe
    rw [Split.restore_todo b.variantTodo] at steps safe
    exact ⟨checkedV.count,steps,safe,checkedV.immutable,frameV,callersV⟩
  have pathV := pathV0.trans ((Path.todoStep shapeProgram o.av middle breakStep).trans
    (Path.todoStep shapeProgram o.av atBreak leaveStep))
  exact Or.inl ⟨f,v,paired_read pathF pathV effectF effectV,natural_finish (sync.with_todo f.todo v.todo) todoF rfl⟩

#print axioms comment
end S4Shape.V2.ScanJoint
