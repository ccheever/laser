import SInline.Ident.CallerEffect
import SInline.ScanSync
import S4Shape.V2.ScanJoint.SitesEndpointInvocations

-- @ref LLP 0002.003#118-s4-the-route — join the real frozen identifier call to its cloned body and preserve the existing scanner joint invariant.
namespace SInline.ScanIdentCall
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false

theorem call (o : S4Shape.V2.ScanProgress.Origin) (entry f v : Config) (current : LexState) (cursor : Nat)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (live : LiveFrame inlineScan v)
    (sync : Sync o f (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v) current cursor)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (arguments : Inputs f [("$callArgument69",u64 cursor),("$callArgument70",u64 o.finish)])
    (inside : cursor < o.finish) (word : wordByte (byteAt o.af f.state.mem cursor) = true)
    (todoF : f.todo = .stmt (S4Shape.V2.ScanJoint.Identifier.identCall false) :: restF)
    (todoV : v.todo = .stmt Sites.ident00.expanded :: restV) :
    ∃ t u result, ScanRelation.PairedPath o f v t u ∧
      Sync o t (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state u) current cursor ∧
      LiveFrame inlineScan u ∧ Effect inlineScan entry u (scanWrites o.af o.initial o.start o.finish) scanMutable ∧
      Inputs t [("$callResult71",u64 result)] ∧ Inputs u [("$callResult71",u64 result)] ∧
      cursor < result ∧ result ≤ o.finish ∧ t.todo = restF ∧ u.todo = restV ∧
      (∀ name, name ≠ "$callResult71" → t.frame.read t.state name = f.frame.read f.state name) ∧
      (∀ name ∈ Ident.callerReadonly, u.frame.read u.state name = v.frame.read v.state name) := by
  let base := {v with todo := restV}
  let oldBase := PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state base
  let oldCall := {oldBase with todo := (.stmt Sites.ident00.statement :: oldBase.todo)}
  have syncOld : Sync o f oldCall current cursor := sync.with_todo f.todo oldCall.todo
  obtain ⟨t,oldAfter,path,result,after,resultF,resultOld,guarantee,tailF,tailOld,keepF,keepOld⟩ :=
    S4Shape.V2.ScanJoint.Sites.endpoint_execution .ident syncOld arguments todoF (by rfl)
  have oldLive : LiveFrame S4Shape.V2.shapeScan oldBase :=
    PrivateProjection.live S4Shape.V2.shapeScan inlineScan base entry.state rfl scan_results scan_original_locals (Split.live_todo live _)
  have view : SourceView S4Shape.V2.shapeProgram o.av oldBase :=
    ⟨sync.contract,sync.variant_source,sync.source_initialized⟩
  have names : distinct (oldBase.frame.buffers.map (·.name)) = true := by
    change distinct ((PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v).frame.buffers.map (·.name)) = true
    rw [sync.variantFrame]
    exact o.entries.variantBufferDistinct
  have first : oldBase.frame.read oldBase.state "i@1393" = .ok (u64 cursor) :=
    sync.cursorRead ("i@1393",u64 cursor) (by simp)
  have last : oldBase.frame.read oldBase.state "end@1289" = .ok (u64 o.finish) :=
    sync.header_inputs ("end@1289",u64 o.finish) (by simp)
  obtain ⟨chosen,u,_value,⟨chosenPath⟩,checked,frameOld,frameU,chosenTodo,chosenCallers,callersU,
      _outOld,_outU,reads,publicState,readEffect⟩ :=
    Ident.Caller.equivalent_with_effect o.av oldBase base cursor o.finish oldLive (Split.live_todo live _)
      view sync.pools names rfl (ProjectionObservations.reads _ _ _ _ live.distinct) ⟨rfl,rfl⟩ first last
      sync.cursor_bound (by have := sync.finish_bound; have := o.same.2.2.2.2.1; omega)
  have same : chosen = oldAfter := S4Shape.V2.ScanJoint.paths_same_continuation chosenPath.steps path.variant.steps
    (chosenTodo.trans tailOld.symm) (chosenCallers.trans path.variant.callers.symm)
  subst chosen
  have keepParams : ∀ name ∈ inlineScan.params.flatMap paramNames, name ∈ Ident.callerReadonly := by decide +kernel
  have readParams : AllocReadEffect (inlineScan.params.flatMap paramNames) v.frame v.state u.state :=
    ⟨readEffect.grows,readEffect.memory,readEffect.initialized,readEffect.outside,
      (fun name member => readEffect.params name (keepParams name member)),readEffect.fresh,readEffect.reads⟩
  have localEffect : Effect inlineScan v u (fun _ => False) :=
    S4Shape.V2.ScanValues.Lockstep.effect_of_alloc_read live frameU callersU readParams
  have liveU : LiveFrame inlineScan u := live.after frameU callersU localEffect.2.2.1 localEffect.2.2.2.1
  have complete := cumulative.trans ((localEffect.weaken (fun _ h => h.elim)).allow_mutable (by simp))
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      t.frame.read t.state name = u.frame.read u.state name := by
    intro name member
    have other : name ≠ "$callResult71" := by
      intro same
      subst name
      have : "$callResult71" ∉ LaserFragment.fn_934.params.flatMap paramNames := by decide +kernel
      exact this member
    have oldRead := PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan v entry.state scan_original_locals
      live.shape live.distinct name (ScanProjection.parameter_declarations name member)
    exact (after.formals name member).trans ((keepOld name other).trans
      (oldRead.trans (by rw [frameU]; exact (readEffect.params name (keepParams name (by exact member))).symm)))
  have memory : S4Shape.PublicEqual (S4Shape.Public o.af) t u := by
    intro addr member
    obtain ⟨m,i⟩ := after.memory addr member
    exact ⟨m.trans (congrFun publicState.memory addr),i.trans (congrFun publicState.initialized addr)⟩
  have cursorRead : Inputs u [("i@1393",u64 cursor)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    rw [frameU,readEffect.params "i@1393" (by decide +kernel)]
    exact (PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan v entry.state scan_original_locals
      live.shape live.distinct "i@1393" (by decide +kernel)).symm.trans first
  have nextSync := ScanSync.of_frozen o entry t u current cursor originFrame entryLive liveU after.frozenLive
    after.frozenInv after.flags after.endRead after.frozenEffect after.frozenImmutable complete formals cursorRead memory
  have targetPath : Path inlineProgram o.av v u := by
    have steps := checked.segment.path
    have safe := checked.safe
    change Steps inlineProgram _ {v with todo := (.stmt Sites.ident00.expanded :: restV)} u at steps
    change AccessSafe inlineProgram o.av _ {v with todo := (.stmt Sites.ident00.expanded :: restV)} at safe
    rw [Split.restore_todo todoV] at steps safe
    exact ⟨checked.count,steps,safe,checked.immutable,frameU,callersU⟩
  have actualResult : Inputs u [("$callResult71",u64 result)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact reads "$callResult71" (u64 result) (resultOld ("$callResult71",u64 result) (by simp [Scan.endpointSite]))
  have todoU : u.todo = restV := by cases checked.segment <;> assumption
  exact ⟨t,u,result,⟨path.frozen,targetPath,S4Shape.V2.RootMemory.CallLockstep.effect_bytes
      (localEffect.weaken (fun _ h => h.elim))⟩,nextSync,liveU,complete,resultF,actualResult,
    guarantee.2.2 inside word,guarantee.2.1,tailF,todoU,keepF,
    (fun name member => by rw [frameU]; exact readEffect.params name member)⟩

#print axioms call
end SInline.ScanIdentCall
