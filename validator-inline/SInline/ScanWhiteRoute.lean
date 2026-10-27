import SInline.ScanWhite
import SInline.ScanSync

-- @ref LLP 0002.003#118-s4-the-route — close the actual inline whitespace back edge while retaining V2's single frozen invariant.
namespace SInline.ScanWhiteRoute
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

private theorem initial_nonspace (o : S4Shape.V2.ScanProgress.Origin) (b : BodyPoint o) :
    spaceByte (byteAt o.af b.frozen.state.mem o.start) = false := by
  have seed : ScanSplit.Seed o.af o.frozen o.initial o.start o.finish := by
    rcases o.ready with ⟨_,_,_,_,_,base,nonempty,_,depth,_,_,_,_,nonspace,noncomment,_⟩
    exact ⟨⟨depth,base⟩,nonempty,nonspace,noncomment⟩
  exact (ScanSplit.seed_preserved seed o.ready.1 b.sync.finish_bound b.sync.frozenImmutable).2.2.1

 theorem whitespace (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry)
    (white : spaceByte (byteAt o.af b.logical.frozen.state.mem b.logical.cursor) = true) :
    ∃ h : ScanRelation.Header o entry,
      ScanRelation.PairedPath o b.logical.frozen b.actual h.logical.frozen h.actual ∧
      h.logical.cursor = b.logical.cursor+1 := by
  let cf := {b.logical.frozen with todo := ScanSplit.marker o.finish b.logical.cursor (frozenTail o)}
  obtain ⟨f,readF,frameF,inv,endRead,todoF,decrease⟩ := Scan.whitespace_back_edge o.af cf
    o.initial b.logical.current o.start o.finish b.logical.cursor o.available (frozenTail o)
    b.logical.sync.frozenLive.shape b.logical.sync.frozenLive.distinct b.logical.sync.frozenInv
    b.logical.sync.endRead b.logical.inside white rfl
  change ReadPath lexerS3 o.af Scan.scanReadonly
    {b.logical.frozen with todo := .stmt Scan.body::ScanSplit.marker o.finish b.logical.cursor (frozenTail o)} f at readF
  rw [Split.restore_todo b.logical.frozenTodo] at readF
  obtain ⟨countF,stepsF,safeF,immutableF,frameF',callersF,readEffectF⟩ := readF
  have localF : ReadEffect (LaserFragment.fn_934.params.flatMap paramNames)
      b.logical.frozen.frame b.logical.frozen.state f.state := by
    simpa only [Scan.scan_readonly] using readEffectF
  have effectF : Effect LaserFragment.fn_934 b.logical.frozen f (fun _ => False) :=
    effect_of_read b.logical.sync.frozenLive frameF' callersF localF
  have pathF : Path lexerS3 o.af b.logical.frozen f := ⟨countF,stepsF,safeF,immutableF,frameF',callersF⟩
  obtain ⟨middle,checkedV,frameV,readV,cursorV,stack⟩ := ScanWhite.body_checked b white
  have callersV : middle.callers = b.actual.callers := by cases checkedV.segment <;> assumption
  obtain ⟨rest,pending⟩ : ∃ rest, middle.todo = .stmt .continueLoop::rest := by
    cases checkedV.segment with | continueLoop _ pending _ => exact ⟨_,pending⟩
  let todoV := ScanCode.headTasks (some [o.finish-b.logical.cursor]) (ScanCode.tail entry)
  have nearest : loopExit true rest = .ok todoV := by
    simpa only [todoV,pending,ScanCode.marker,ScanCode.headTasks,loopExit,ite_true,Pure.pure,Except.pure] using stack true
  have stepV : step inlineProgram middle = .next {middle with todo := todoV} := by
    simp only [step,perform,pending,performStmt,nearest,Bind.bind,Except.bind,Pure.pure,Except.pure]
  let v := {middle with todo := todoV}
  have pathV0 : Path inlineProgram o.av b.actual middle := by
    have steps := checkedV.segment.path
    have safe := checkedV.safe
    change Steps inlineProgram _ {b.actual with todo := .stmt ScanCode.body::ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)} middle at steps
    change AccessSafe inlineProgram o.av _ {b.actual with todo := .stmt ScanCode.body::ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)} at safe
    rw [Split.restore_todo b.actualTodo] at steps safe
    exact ⟨checkedV.count,steps,safe,checkedV.immutable,frameV,callersV⟩
  have pathV : Path inlineProgram o.av b.actual v := pathV0.trans (Path.todoStep inlineProgram o.av middle stepV)
  have localV : ReadEffect (inlineScan.params.flatMap paramNames) b.actual.frame b.actual.state v.state := by
    simpa only [scan_params,params_eq,Scan.scan_readonly] using readV
  have effectV : Effect inlineScan b.actual v (fun _ => False) := effect_of_read b.live frameV callersV localV
  have liveV : LiveFrame inlineScan v := b.live.after frameV callersV effectV.2.2.1 effectV.2.2.2.1
  have cumulativeV : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable :=
    b.effect.trans ((effectV.weaken (fun _ impossible => impossible.elim)).allow_mutable (by simp))
  have flags := scan_header_flags_whitespace o.af b.logical.frozen o.initial b.logical.current o.start b.logical.cursor
    b.logical.sync.flags (initial_nonspace o b.logical) white
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      f.frame.read f.state name = v.frame.read v.state name := by
    intro name member
    exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
      ((b.logical.sync.formals name member).trans
        ((ScanBody.named_read b name (ScanProjection.parameter_declarations name member)).trans
          (effectV.2.2.2.2.2.2.2.1 name (by exact member) (by simp)).symm))
  have memory : S4Shape.PublicEqual (S4Shape.Public o.af) f v := by
    intro addr member
    have prior := b.logical.sync.memory addr member
    rw [b.projected] at prior
    exact ⟨(congrFun localF.1.2.1 addr).trans (prior.1.trans (congrFun readV.1.2.1 addr).symm),
      (congrFun localF.1.2.2.1 addr).trans (prior.2.trans (congrFun readV.1.2.2.1 addr).symm)⟩
  have sync := ScanSync.of_frozen o entry f v b.logical.current (b.logical.cursor+1) originFrame entryLive liveV
    (b.logical.sync.frozenLive.after frameF' callersF effectF.2.2.1 effectF.2.2.2.1) inv flags endRead
    (b.logical.sync.frozenEffect.trans ((effectF.weaken (fun _ impossible => impossible.elim)).allow_mutable (by simp)))
    (immutable_trans b.logical.sync.frozenImmutable immutableF) cumulativeV formals cursorV memory
  let logical : S4Shape.V2.ScanProgress.Header o :=
    ⟨f,{PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v with
        todo := headTasks (some [o.finish-b.logical.cursor]) (variantTail o)},b.logical.current,b.logical.cursor+1,
      some [o.finish-b.logical.cursor],sync.with_todo f.todo _,todoF,rfl,
      Or.inr ⟨o.finish-b.logical.cursor,rfl,decrease⟩⟩
  let h : ScanRelation.Header o entry := ⟨logical,v,rfl,rfl,liveV,cumulativeV⟩
  exact ⟨h,⟨pathF,pathV,S4Shape.V2.RootMemory.CallLockstep.effect_bytes
      (effectV.weaken (fun _ impossible => impossible.elim))⟩,rfl⟩

#print axioms whitespace
end SInline.ScanWhiteRoute
