import SInline.ScanComment
import SInline.ScanSync
import S4Shape.V2.ScanJoint.Comment

-- @ref LLP 0002.003#118-s4-the-route — close both actual comment exits, including the nearest inline loop marker and final invariant check.
namespace SInline.ScanCommentRoute
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem comment (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry)
    (select : S4Shape.V2.ScanProgress.Comment
      (byteAt o.af b.logical.frozen.state.mem b.logical.cursor)
      (byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1))) :
    ∃ f v, ScanRelation.PairedPath o b.logical.frozen b.actual f v ∧ Returned f ∧ Returned v ∧
      f.todo = frozenTail o ∧ v.todo = ScanCode.tail entry ∧
      Sync o f (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v)
        b.logical.current b.logical.cursor ∧
      Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable := by
  let cf := {b.logical.frozen with todo := ScanSplit.marker o.finish b.logical.cursor (frozenTail o)}
  have slashF : cf.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) = 47 := BitVec.eq_of_toNat_eq select.2.1
  have nextF : cf.state.mem (o.af.source+BitVec.ofNat 64 (b.logical.cursor+1)) = 47 := BitVec.eq_of_toNat_eq select.2.2
  obtain ⟨f,countF,stepsF,safeF,immutableF,liveF,inv,effectF,endRead,todoF⟩ :=
    Scan.Comment.body_exit o.af (helper_summaries o.af) cf o.initial b.logical.current o.start o.finish b.logical.cursor
      o.available (frozenTail o) (Split.live_todo b.logical.sync.frozenLive _)
      b.logical.sync.frozenInv b.logical.sync.endRead b.logical.inside slashF nextF rfl
  change Steps lexerS3 countF {b.logical.frozen with todo := .stmt Scan.body::ScanSplit.marker o.finish b.logical.cursor (frozenTail o)} f at stepsF
  change AccessSafe lexerS3 o.af countF {b.logical.frozen with todo := .stmt Scan.body::ScanSplit.marker o.finish b.logical.cursor (frozenTail o)} at safeF
  rw [Split.restore_todo b.logical.frozenTodo] at stepsF safeF
  have pathF : Path lexerS3 o.af b.logical.frozen f := ⟨countF,stepsF,safeF,immutableF,effectF.1,effectF.2.1⟩
  obtain ⟨middle,checkedV,frameV,readV,cursorV,stack⟩ := ScanComment.body_checked b select
  have callersV : middle.callers = b.actual.callers := by cases checkedV.segment <;> assumption
  have readV' : Hoare.AllocReadEffect (inlineScan.params.flatMap paramNames)
      b.actual.frame b.actual.state middle.state := by
    simpa only [scan_params,params_eq,Scan.scan_readonly] using readV
  have effectV : Effect inlineScan b.actual middle (fun _ => False) :=
    S4Shape.V2.ScanValues.Lockstep.effect_of_alloc_read b.live frameV callersV readV'
  have liveV : LiveFrame inlineScan middle := b.live.after frameV callersV effectV.2.2.1 effectV.2.2.2.1
  have cumulativeV : Effect inlineScan entry middle (scanWrites o.af o.initial o.start o.finish) scanMutable :=
    b.effect.trans ((effectV.weaken (fun _ impossible => impossible.elim)).allow_mutable (by simp))
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      f.frame.read f.state name = middle.frame.read middle.state name := by
    intro name member
    exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
      ((b.logical.sync.formals name member).trans
        ((ScanBody.named_read b name (ScanProjection.parameter_declarations name member)).trans
          (effectV.2.2.2.2.2.2.2.1 name (by exact member) (by simp)).symm))
  have memory : S4Shape.PublicEqual (S4Shape.Public o.af) f middle := by
    intro addr member
    have prior := b.logical.sync.memory addr member
    rw [b.projected] at prior
    obtain ⟨memF,initF⟩ := effectF.2.2.2.2.1 addr (by simp)
    exact ⟨memF.trans (prior.1.trans (congrFun readV.memory addr).symm),
      initF.trans (prior.2.trans (congrFun readV.initialized addr).symm)⟩
  have sync := ScanSync.of_frozen o entry f middle b.logical.current b.logical.cursor originFrame entryLive liveV
    liveF inv b.logical.sync.flags endRead
    (b.logical.sync.frozenEffect.trans ((effectF.weaken (fun _ impossible => impossible.elim)).allow_mutable (by simp)))
    (immutable_trans b.logical.sync.frozenImmutable immutableF) cumulativeV formals cursorV memory
  obtain ⟨rest,pending⟩ : ∃ rest, middle.todo = .stmt .breakLoop::rest := by
    cases checkedV.segment with | breakLoop _ pending _ => exact ⟨_,pending⟩
  have nearest : loopExit false rest = .ok (.loopBreak annotation::ScanCode.tail entry) := by
    simpa only [pending,ScanCode.marker,loopExit,Bool.false_eq_true,ite_false,Pure.pure,Except.pure] using stack false
  let atBreak := {middle with todo := .loopBreak annotation::ScanCode.tail entry}
  have breakStep : step inlineProgram middle = .next atBreak := by
    simp only [step,perform,pending,performStmt,nearest,Bind.bind,Except.bind,Pure.pure,Except.pure]
    rfl
  let v := {middle with todo := ScanCode.tail entry}
  have checks : checkClauses middle.frame middle.state annotation.invariants = .ok none :=
    CodeContext.clauses_same (ProjectionObservations.reads _ _ _ _ liveV.distinct)
      (fun _ => .refl _) _ _ (target_checks sync)
  have leaveStep : step inlineProgram atBreak = .next v := step_loopBreak inlineProgram v checks
  have pathV0 : Path inlineProgram o.av b.actual middle := by
    have steps := checkedV.segment.path
    have safe := checkedV.safe
    change Steps inlineProgram _ {b.actual with todo := .stmt ScanCode.body::ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)} middle at steps
    change AccessSafe inlineProgram o.av _ {b.actual with todo := .stmt ScanCode.body::ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)} at safe
    rw [Split.restore_todo b.actualTodo] at steps safe
    exact ⟨checkedV.count,steps,safe,checkedV.immutable,frameV,callersV⟩
  have pathV := pathV0.trans ((Path.todoStep inlineProgram o.av middle breakStep).trans
    (Path.todoStep inlineProgram o.av atBreak leaveStep))
  exact ⟨f,v,⟨pathF,pathV,S4Shape.V2.RootMemory.CallLockstep.effect_bytes
      (effectV.weaken (fun _ impossible => impossible.elim))⟩,
    ⟨[.lit (u32 0)],o.frozen.todo,[u32 0],todoF,rfl⟩,
    ⟨[.lit (u32 0)],entry.todo,[u32 0],rfl,rfl⟩,todoF,rfl,sync.with_todo f.todo v.todo,cumulativeV⟩

#print axioms comment
end SInline.ScanCommentRoute
