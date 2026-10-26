import S4Shape.V2.ScanValues.CommentCode
import S4Shape.V2.ScanValues.White
import S4Shape.V2.ScanValues.LockstepReadEffect

-- @ref LLP 0002.003#118-s4-the-route — replay both actual comment exits, including lookahead, break, invariant check and success return.
namespace S4Shape.V2.ScanValues.Comment
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (Sync BodyPoint Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- The supplied at theorem executes the direct expression argument in V2's
own frame. The callback proves allocation, return assignment and read effects. -/
theorem body_checked (b : BodyPoint o)
    (comment : ScanProgress.Comment (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1))) :
    ∃ t, Checked shapeProgram o.av ScanProgress.body
      {b.variant with todo := ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o)}
      .breakLoop [] t ∧ t.frame = b.variant.frame ∧
      Hoare.AllocReadEffect Scan.scanReadonly b.variant.frame b.variant.state t.state ∧
      Inputs t [("i@1393",u64 b.cursor)] ∧
      (∀ mode, loopExit mode t.todo =
        loopExit mode (ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o))) := by
  let base := {b.variant with todo := ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o)}
  let entry := {base with todo := .stmt White.leftTail :: .stmt White.rightTail :: base.todo}
  obtain ⟨bad,inputs⟩ := White.target_inputs b
  have cursorBound : b.cursor < o.af.n+64 := by have := b.sync.finish_bound; have := b.inside; omega
  have nextBound : b.cursor+1 < o.af.n+64 := by have := b.sync.finish_bound; have := b.inside; omega
  have slashF : b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) = 47 :=
    BitVec.eq_of_toNat_eq comment.2.1
  have nextF : b.frozen.state.mem (o.af.source+BitVec.ofNat 64 (b.cursor+1)) = 47 :=
    BitVec.eq_of_toNat_eq comment.2.2
  have slashV := (b.sync.source_bytes b.cursor cursorBound).1.symm.trans slashF
  have nextV := (b.sync.source_bytes (b.cursor+1) nextBound).1.symm.trans nextF
  have source : IdentProof.VSource o.av entry :=
    ⟨b.sync.contract,b.sync.variant_source,b.sync.source_initialized⟩
  have names : distinct (entry.frame.buffers.map (·.name)) = true := by
    change distinct (b.variant.frame.buffers.map (·.name)) = true
    rw [b.sync.variantFrame]
    exact o.entries.variantBufferDistinct
  have rank : 0 < callRank entry.frame.function := by
    change 0 < callRank b.variant.frame.function
    rw [b.sync.variantLive.function]
    decide
  have ranks : ∀ caller ∈ entry.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have upper := b.sync.variantLive.callers caller member
    have scanRank : callRank shapeScan.name = 3 := rfl
    omega
  have nEq := o.same.2.2.2.2.1
  have executed := front_exec o.av b.variant.state.mem b.current b.cursor o.finish bad
    (by have : o.af.n ≤ 16777214 := b.sync.frozenInv.1.1.1.1; omega)
    b.inside (by have := b.sync.finish_bound; omega) slashV nextV
  obtain ⟨t,checked,frame,effect,agree,stack⟩ := IdentProof.range_read_exec_sound entry
    b.sync.variantLive.shape b.sync.variantLive.distinct source names
    (Hoare.Symbolic.byteFetch "b" o.av.source (o.av.n+64) b.variant.state.mem)
    (IdentProof.v_source_fetch source) (Simple.agrees_of_inputs inputs)
    (fun binding member => (b.sync.variantLive.bounds binding member).1)
    b.sync.variantLive.fresh rank ranks executed
  have inner : Checked shapeProgram o.av (.seq White.front White.leftTail)
      {base with todo := .stmt White.rightTail :: base.todo} .breakLoop [] t :=
    checked_seq_exit checked (by decide)
  have outer : Checked shapeProgram o.av ScanProgress.body base .breakLoop [] t := by
    rw [White.body_shape]
    exact checked_seq_exit inner (by decide)
  have cursorRead : Inputs t [("i@1393",u64 b.cursor)] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    apply agree
    simp [outputEnv,Scan.scanEnv,LexState.values,Hoare.Symbolic.read,Option.toExcept]
  exact ⟨t,outer,frame,effect,cursorRead,by
    intro mode
    simpa only [entry,base,loopExit] using stack mode⟩

/-- All scalar formals are unchanged by a comment. Both functions finish at
their own literal success return after checking their own loop annotation. -/
theorem comment : Replay.Route ScanProgress.Comment := by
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
  obtain ⟨middle,checkedV,frameV,readV,cursorV,stack⟩ := body_checked b select
  have callersV : middle.callers = b.variant.callers := by cases checkedV.segment <;> assumption
  have readV' : Hoare.AllocReadEffect (shapeScan.params.flatMap paramNames)
      b.variant.frame b.variant.state middle.state := by
    simpa only [ScanProgress.params_eq,Scan.scan_readonly] using readV
  have effectV : Effect shapeScan b.variant middle (fun _ => False) :=
    Lockstep.effect_of_alloc_read b.sync.variantLive frameV callersV readV'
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
  exact Or.inl ⟨f,v,pathF,pathV,Replay.finished_success (sync.with_todo f.todo v.todo) todoF rfl⟩

#print axioms body_checked
#print axioms comment
end S4Shape.V2.ScanValues.Comment
