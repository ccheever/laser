import S4Shape.V2.Scan.LiteralPrefix
import S4Shape.V2.Scan.FrozenRoutes
import Validator.Showcase.LexerCore.ScanContinue

/-!
[inferred] Lockstep whitespace route: S3 supplies the source's checked edge;
the literal V2 front is evaluated separately and both real paths meet at the
next outer header with the same resource relation.
-- @ref LLP 0002.003#118-s4-the-route — per-instance literal replay, independent of scanLocals.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def leftTail : Stmt := match body with
  | .seq (.seq _ tail) _ => tail | _ => .skip

def rightTail : Stmt := match body with
  | .seq _ tail => tail | _ => .skip

theorem body_front_shape : body = .seq (.seq front leftTail) rightTail := rfl

theorem literal_front_white_exec (a : EntryInput) (m : Mem) (cursor : Nat)
    (hn : a.n ≤ 16777214) (inside : cursor < a.n)
    (space : spaceByte (byteAt a m cursor) = true) :
    literalExec a m [("i@1393",u64 cursor)] front =
      .ok (("i@1393",u64 (cursor+1))::literalReadEnv cursor (m (a.source+BitVec.ofNat 64 cursor)),
        .continueLoop) := by
  have read := literal_read_exec a m cursor hn (by omega)
  have white := literal_white_exec a m cursor (m (a.source+BitVec.ofNat 64 cursor)) (by omega) space
  rw [front_shape]
  simp only [literalExec,execControl] at read white ⊢
  rw [read]
  simp only [Bind.bind,Except.bind]
  rw [white]
  rfl

/-- Actual target execution through the load/continue, including source access
safety and preservation of every formal, byte and initialized bit. -/
theorem target_whitespace (o : Origin) (b : BodyPoint o)
    (space : spaceByte (byteAt o.af b.frozen.state.mem b.cursor) = true) :
    ∃ v, Path shapeProgram o.av b.variant v ∧ v.frame = b.variant.frame ∧
      ReadEffect (LaserFragment.fn_934.params.flatMap paramNames) b.variant.frame b.variant.state v.state ∧
      Inputs v [("i@1393",u64 (b.cursor+1))] ∧
      v.todo = headTasks (some [o.finish-b.cursor]) (variantTail o) := by
  have inside : b.cursor < o.av.n := by have := b.inside; have := b.sync.finish_bound; have := o.same.2.2.2.2.1; omega
  have hn : o.av.n ≤ 16777214 := by have hnF : o.af.n ≤ 16777214 := b.sync.frozenInv.1.1.1.1; have := o.same.2.2.2.2.1; omega
  have spaceV : spaceByte (byteAt o.av b.variant.state.mem b.cursor) = true := by
    rw [←b.sync.byte_eq b.cursor (by have := b.inside; have := b.sync.finish_bound; omega)]
    exact space
  let c := {b.variant with todo := marker o.finish b.cursor (variantTail o)}
  let entry := {c with todo := .stmt leftTail :: .stmt rightTail :: c.todo}
  obtain ⟨v,checked,frame,effect,agree,stack⟩ := execControlRead_sound shapeProgram o.av front entry
    b.sync.variantLive.shape b.sync.variantLive.distinct (agrees_of_inputs b.sync.cursorRead)
    b.sync.source_lengths b.sync.source_fetch
    (literal_front_white_exec o.av b.variant.state.mem b.cursor hn inside spaceV)
  have full : Checked shapeProgram o.av body c .continueLoop [] v := by
    rw [body_front_shape]
    exact checked_seq_exit (checked_seq_exit checked (by decide)) (by decide)
  have read := full.readPath frame effect
  obtain ⟨rest,pending⟩ : ∃ rest, v.todo = .stmt .continueLoop :: rest := by
    cases full.segment with | continueLoop _ pending _ => exact ⟨_,pending⟩
  have nearest : loopExit true rest = .ok (headTasks (some [o.finish-b.cursor]) (variantTail o)) := by
    have same := stack true
    simpa only [pending,entry,c,marker,headTasks,loopExit,↓reduceIte,Pure.pure,Except.pure] using same
  have step : step shapeProgram v = .next
      {v with todo := headTasks (some [o.finish-b.cursor]) (variantTail o)} := by
    have next := step_continueLoop shapeProgram {v with todo := []} nearest
    simpa only [←pending] using next
  have joined := read.trans (ReadPath.todoStep shapeProgram o.av _ v step)
  have input : Inputs v [("i@1393",u64 (b.cursor+1))] := by
    apply inputs_of_agrees agree
    intro nv mem
    rcases List.mem_singleton.mp mem with rfl
    simp [Symbolic.read_cons]
  obtain ⟨n,steps,safe,immutable,frame',callers,eff⟩ := joined
  change Steps shapeProgram n
    {b.variant with todo := .stmt body :: marker o.finish b.cursor (variantTail o)} _ at steps
  change AccessSafe shapeProgram o.av n
    {b.variant with todo := .stmt body :: marker o.finish b.cursor (variantTail o)} at safe
  rw [Split.restore_todo b.variantTodo] at steps safe
  exact ⟨_,⟨n,steps,safe,immutable,frame',callers⟩,frame,eff,input,rfl⟩

theorem whitespace_route : Route White := by
  intro o b white
  let c := {b.frozen with todo := ScanSplit.marker o.finish b.cursor (frozenTail o)}
  obtain ⟨f,readF,frameF,inv,endF,todoF,decrease⟩ := Scan.whitespace_back_edge o.af c o.initial b.current
    o.start o.finish b.cursor o.available (frozenTail o) b.sync.frozenLive.shape b.sync.frozenLive.distinct
    b.sync.frozenInv b.sync.endRead b.inside white rfl
  obtain ⟨v,pathV,frameV,readV,cursorV,todoV⟩ := target_whitespace o b white
  change ReadPath lexerS3 o.af Scan.scanReadonly
    {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (frozenTail o)} f at readF
  rw [Split.restore_todo b.frozenTodo] at readF
  obtain ⟨n,stepsF,safeF,immutableF,_,callersF,effF⟩ := readF
  have roF : ReadEffect (LaserFragment.fn_934.params.flatMap paramNames)
      b.frozen.frame b.frozen.state f.state := by simpa only [Scan.scan_readonly] using effF
  have roV : ReadEffect (shapeScan.params.flatMap paramNames)
      b.variant.frame b.variant.state v.state := by simpa only [params_eq] using readV
  have effectF : Effect LaserFragment.fn_934 b.frozen f (fun _ => False) :=
    effect_of_read b.sync.frozenLive frameF callersF roF
  have effectV : Effect shapeScan b.variant v (fun _ => False) :=
    effect_of_read b.sync.variantLive frameV pathV.callers roV
  have nonspace : spaceByte (byteAt o.af b.frozen.state.mem o.start) = false := by
    have seed : ScanSplit.Seed o.af o.frozen o.initial o.start o.finish := by
      rcases o.ready with ⟨_,_,_,_,_,base,nonempty,_,depth,_,_,_,_,nonspace,noncomment,_⟩
      exact ⟨⟨depth,base⟩,nonempty,nonspace,noncomment⟩
    exact (ScanSplit.seed_preserved seed o.ready.1 b.sync.finish_bound b.sync.frozenImmutable).2.2.1
  have flags := scan_header_flags_whitespace o.af b.frozen o.initial b.current o.start b.cursor
    b.sync.flags nonspace white
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      f.frame.read f.state name = v.frame.read v.state name := by
    intro name member
    rw [frameF,frameV]
    exact (roF.1.2.2.2.2.2 name member).trans
      ((b.sync.formals name member).trans (readV.1.2.2.2.2.2 name member).symm)
  have memory : PublicEqual (Public o.af) f v := by
    intro addr member
    obtain ⟨mem,init⟩ := b.sync.memory addr member
    exact ⟨(congrFun roF.1.2.1 addr).trans (mem.trans (congrFun readV.1.2.1 addr).symm),
      (congrFun roF.1.2.2.1 addr).trans (init.trans (congrFun readV.1.2.2.1 addr).symm)⟩
  have memV : v.state.mem = b.variant.state.mem := readV.1.2.1
  have initV : v.state.initialized = b.variant.state.initialized := readV.1.2.2.1
  have sync : Sync o f v b.current (b.cursor+1) :=
    ⟨Split.live_after b.sync.frozenLive effectF,Split.live_after b.sync.variantLive effectV,
      inv,flags,endF,frameF.trans b.sync.frozenFrame,frameV.trans b.sync.variantFrame,
      callersF.trans b.sync.frozenCallers,pathV.callers.trans b.sync.variantCallers,
      formals,cursorV,memory,
      b.sync.frozenEffect.trans ((effectF.weaken (fun _ h => False.elim h)).allow_mutable (by simp)),
      b.sync.variantEffect.trans ((effectV.weaken (fun _ h => False.elim h)).allow_mutable (by simp)),
      immutable_trans b.sync.frozenImmutable immutableF,
      immutable_trans b.sync.variantImmutable pathV.immutable,
      by rw [memV]; exact b.sync.contract,
      by simpa only [PoolsReady,frameV,memV,initV] using b.sync.pools⟩
  let h : Header o := ⟨f,v,b.current,b.cursor+1,some [o.finish-b.cursor],sync,todoF,todoV,
    Or.inr ⟨o.finish-b.cursor,rfl,decrease⟩⟩
  exact Or.inr ⟨h,⟨n,stepsF,safeF,immutableF,frameF,callersF⟩,pathV,by dsimp [h]; omega⟩

#print axioms whitespace_route
#print axioms target_whitespace
end S4Shape.V2.ScanProgress
