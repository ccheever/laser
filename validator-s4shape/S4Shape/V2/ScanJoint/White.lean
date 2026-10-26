import S4Shape.V2.ScanJoint.Trace

-- @ref LLP 0002.003#118-s4-the-route — retain ordered traces in the closed scalar whitespace replay.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (Origin Sync Header BodyPoint Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem initial_nonspace (o : ScanProgress.Origin) (b : BodyPoint o) :
    spaceByte (byteAt o.af b.frozen.state.mem o.start) = false := by
  have seed : ScanSplit.Seed o.af o.frozen o.initial o.start o.finish := by
    rcases o.ready with ⟨_,_,_,_,_,base,nonempty,_,depth,_,_,_,_,nonspace,noncomment,_⟩
    exact ⟨⟨depth,base⟩,nonempty,nonspace,noncomment⟩
  exact (ScanSplit.seed_preserved seed o.ready.1 b.sync.finish_bound b.sync.frozenImmutable).2.2.1

/-- A complete closed route, including both real continue transitions and the
same decreasing frozen cursor. No emitted-token or callee premise is needed. -/
theorem whitespace : Route ScanProgress.White := by
  intro o b white
  let cf := {b.frozen with todo := ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)}
  obtain ⟨f,readF,frameF,inv,endRead,todoF,decrease⟩ := Scan.whitespace_back_edge o.af cf
    o.initial b.current o.start o.finish b.cursor o.available (ScanProgress.frozenTail o)
    b.sync.frozenLive.shape b.sync.frozenLive.distinct b.sync.frozenInv b.sync.endRead b.inside white rfl
  change ReadPath lexerS3 o.af Scan.scanReadonly
    {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)} f at readF
  rw [Split.restore_todo b.frozenTodo] at readF
  obtain ⟨countF,stepsF,safeF,immutableF,frameF',callersF,readEffectF⟩ := readF
  have localF : ReadEffect (LaserFragment.fn_934.params.flatMap paramNames)
      b.frozen.frame b.frozen.state f.state := by simpa only [Scan.scan_readonly] using readEffectF
  have effectF : Effect LaserFragment.fn_934 b.frozen f (fun _ => False) :=
    effect_of_read b.sync.frozenLive frameF' callersF localF
  have pathF : Path lexerS3 o.af b.frozen f := ⟨countF,stepsF,safeF,immutableF,frameF',callersF⟩
  obtain ⟨middle,checkedV,frameV,readEffectV,cursorV,stack⟩ := ScanValues.White.body_checked b white
  have callersV : middle.callers = b.variant.callers := by cases checkedV.segment <;> assumption
  have pending : ∃ rest, middle.todo = .stmt .continueLoop :: rest := by
    cases checkedV.segment with | continueLoop _ pending _ => exact ⟨_,pending⟩
  obtain ⟨rest,pending⟩ := pending
  let todoV := ScanProgress.headTasks (some [o.finish-b.cursor]) (ScanProgress.variantTail o)
  have nearest : loopExit true rest = .ok todoV := by
    simpa only [todoV,pending,ScanProgress.marker,ScanProgress.headTasks,loopExit,
      ite_true,Pure.pure,Except.pure] using stack true
  have stepV : step shapeProgram middle = .next {middle with todo := todoV} := by
    simp only [step,perform,pending,performStmt,nearest,Bind.bind,Except.bind,Pure.pure,Except.pure]
  let v := {middle with todo := todoV}
  have pathV0 : Path shapeProgram o.av b.variant middle := by
    have steps := checkedV.segment.path
    have safe := checkedV.safe
    change Steps shapeProgram _ {b.variant with todo := .stmt ScanProgress.body :: ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o)} middle at steps
    change AccessSafe shapeProgram o.av _ {b.variant with todo := .stmt ScanProgress.body :: ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o)} at safe
    rw [Split.restore_todo b.variantTodo] at steps safe
    exact ⟨checkedV.count,steps,safe,checkedV.immutable,frameV,callersV⟩
  have pathV : Path shapeProgram o.av b.variant v :=
    pathV0.trans (Path.todoStep shapeProgram o.av middle stepV)
  have localV : ReadEffect (shapeScan.params.flatMap paramNames)
      b.variant.frame b.variant.state v.state := by simpa only [ScanProgress.params_eq,Scan.scan_readonly] using readEffectV
  have effectV : Effect shapeScan b.variant v (fun _ => False) :=
    effect_of_read b.sync.variantLive frameV callersV localV
  have flags := scan_header_flags_whitespace o.af b.frozen o.initial b.current o.start b.cursor
    b.sync.flags (initial_nonspace o b) white
  have sync : Sync o f v b.current (b.cursor+1) := by
    refine ⟨b.sync.frozenLive.after frameF' callersF effectF.2.2.1 effectF.2.2.2.1,
      b.sync.variantLive.after frameV callersV effectV.2.2.1 effectV.2.2.2.1,
      inv,flags,endRead,frameF'.trans b.sync.frozenFrame,frameV.trans b.sync.variantFrame,
      callersF.trans b.sync.frozenCallers,callersV.trans b.sync.variantCallers,?_,cursorV,?_,
      b.sync.frozenEffect.trans ((effectF.weaken (fun _ h => False.elim h)).allow_mutable (by simp)),
      b.sync.variantEffect.trans ((effectV.weaken (fun _ h => False.elim h)).allow_mutable (by simp)),
      immutable_trans b.sync.frozenImmutable immutableF,
      immutable_trans b.sync.variantImmutable checkedV.immutable,
      by
        change InputContract shapeProgram o.av middle.state.mem
        rw [readEffectV.1.2.1]
        exact b.sync.contract,
      by
        change PoolsReady o.av middle
        unfold PoolsReady
        rw [frameV,readEffectV.1.2.1,readEffectV.1.2.2.1]
        exact b.sync.pools⟩
    · intro name member
      exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
        ((b.sync.formals name member).trans
          (effectV.2.2.2.2.2.2.2.1 name (by rw [ScanProgress.params_eq]; exact member) (by simp)).symm)
    · intro addr member
      obtain ⟨mem,init⟩ := b.sync.memory addr member
      exact ⟨(congrFun localF.1.2.1 addr).trans (mem.trans (congrFun readEffectV.1.2.1 addr).symm),
        (congrFun localF.1.2.2.1 addr).trans (init.trans (congrFun readEffectV.1.2.2.1 addr).symm)⟩
  let next : Header o := ⟨f,v,b.current,b.cursor+1,some [o.finish-b.cursor],sync,todoF,rfl,
    Or.inr ⟨o.finish-b.cursor,rfl,decrease⟩⟩
  exact Or.inr ⟨next,paired_read pathF pathV effectF effectV,by change b.cursor < b.cursor+1; omega⟩

#print axioms whitespace
end S4Shape.V2.ScanJoint
