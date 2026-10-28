import SInline.ExtendSymbolic
import S4Shape.V2.ScanJoint.ReadPair
import SInline.ScanSync
import SInline.CallerDeclarations

-- @ref LLP 0002.003#118-s4-the-route — reuse successful finite source-read certificates against the enlarged scanner, retaining its actual continuation and joint invariant.
namespace SInline.ScanRead
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic
open S4Shape.V2.ScanProgress
open S4Shape.V2.ScanJoint (pureExec control_path)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem pair (o : S4Shape.V2.ScanProgress.Origin) (entry f v : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (live : LiveFrame inlineScan v)
    (sync : Sync o f (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v) current cursor)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (protects : ∀ name ∈ Scan.scanKeep, name ∈ readonly)
    (agreeF : Agrees f.frame f.state envF) (agreeV : Agrees v.frame v.state envV)
    (todoF : f.todo = .stmt codeF :: restF) (todoV : v.todo = .stmt (ScanCode.rewrite codeV) :: restV)
    (unchanged : ScanCode.rewrite codeV = codeV)
    (execF : execControl (controlReadAtom LaserFragment.fn_934.locals readonly (Scan.sourceLengths o.af)
        (byteFetch "b" o.af.source (o.af.n+64) f.state.mem))
      LaserFragment.fn_934.locals readonly (Scan.sourceLengths o.af) envF codeF = .ok (outF,.normal))
    (execV : execControl (controlReadAtom S4Shape.V2.shapeScan.locals readonly (Scan.sourceLengths o.av)
        (byteFetch "b" o.av.source (o.av.n+64) v.state.mem))
      S4Shape.V2.shapeScan.locals readonly (Scan.sourceLengths o.av) envV codeV = .ok (outV,.normal)) :
    ∃ t u, ScanRelation.PairedPath o f v t u ∧
      Sync o t (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state u) current cursor ∧
      LiveFrame inlineScan u ∧
      Effect inlineScan entry u (scanWrites o.af o.initial o.start o.finish) scanMutable ∧
      Agrees t.frame t.state outF ∧ Agrees u.frame u.state outV ∧
      t.todo = restF ∧ u.todo = restV ∧
      (∀ name ∈ readonly, t.frame.read t.state name = f.frame.read f.state name) ∧
      (∀ name ∈ readonly, u.frame.read u.state name = v.frame.read v.state name) := by
  have transformed := ExtendSymbolic.read S4Shape.V2.shapeScan.locals inlineScan.locals CallerDeclarations.scan
    readonly (Scan.sourceLengths o.av) (byteFetch "b" o.av.source (o.av.n+64) v.state.mem) codeV _ _ _ execV
  have sourceV : Ident.Primitive.VSource o.av v := ⟨sync.contract,sync.variant_source,sync.source_initialized⟩
  obtain ⟨t,checkedF,frameF,readF,afterF,_⟩ := execControlRead_sound lexerS3 o.af codeF
    {f with todo := restF} sync.frozenLive.shape sync.frozenLive.distinct agreeF
    (Simple.source_lengths sync.frozenInv.1) (Simple.source_fetch sync.frozenInv.1) execF
  obtain ⟨u,checkedV,frameV,readV,afterV,_⟩ := execControlRead_sound inlineProgram o.av codeV
    {v with todo := restV} live.shape live.distinct agreeV
    (Ident.Primitive.v_source_lengths sourceV) (S4Shape.Callee.sourceView_fetch Ident.Primitive.interface sourceV) transformed
  have callersF : t.callers = f.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = v.callers := by cases checkedV.segment <;> assumption
  have allocF := Hoare.AllocReadEffect.of_read readF
  have allocV := Hoare.AllocReadEffect.of_read readV
  have pathF : Path lexerS3 o.af f t := by
    have steps := checkedF.segment.path
    have safe := checkedF.safe
    change Steps lexerS3 _ {f with todo := .stmt codeF :: restF} t at steps
    change AccessSafe lexerS3 o.af _ {f with todo := .stmt codeF :: restF} at safe
    rw [Split.restore_todo todoF] at steps safe
    exact ⟨checkedF.count,steps,safe,checkedF.immutable,frameF,callersF⟩
  have pathV : Path inlineProgram o.av v u := by
    have steps := checkedV.segment.path
    have safe := checkedV.safe
    change Steps inlineProgram _ {v with todo := .stmt codeV :: restV} u at steps
    change AccessSafe inlineProgram o.av _ {v with todo := .stmt codeV :: restV} at safe
    rw [unchanged] at todoV
    rw [Split.restore_todo todoV] at steps safe
    exact ⟨checkedV.count,steps,safe,checkedV.immutable,frameV,callersV⟩
  have params (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ readonly :=
    protects name (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effectF := S4Shape.V2.ScanValues.Lockstep.effect_of_alloc_read sync.frozenLive frameF pathF.callers
    (S4Shape.V2.ScanJoint.alloc_read_restrict allocF params)
  have effectV := S4Shape.V2.ScanValues.Lockstep.effect_of_alloc_read live frameV pathV.callers
    (S4Shape.V2.ScanJoint.alloc_read_restrict allocV (by intro name member; apply params name; rwa [scan_params,params_eq] at member))
  have liveV : LiveFrame inlineScan u := live.after frameV callersV effectV.2.2.1 effectV.2.2.2.1
  have liveF := sync.frozenLive.after frameF callersF effectF.2.2.1 effectF.2.2.2.1
  have inv := S4Shape.V2.ScanJoint.invariant_alloc_read sync.frozenInv frameF allocF protects
  have endRead : Inputs t [("end@1289",u64 o.finish)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (sync.endRead ("end@1289",u64 o.finish) (by simp))
  have cursorRead : Inputs u [("i@1393",u64 cursor)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    rw [frameV,allocV.params "i@1393" (protects _ (by simp [Scan.scanKeep]))]
    exact (PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan v entry.state scan_original_locals
      live.shape live.distinct "i@1393" (by decide +kernel)).symm.trans
      (sync.cursorRead ("i@1393",u64 cursor) (by simp))
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      t.frame.read t.state name = u.frame.read u.state name := by
    intro name member
    exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
      ((sync.formals name member).trans
        ((PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan v entry.state scan_original_locals
          live.shape live.distinct name (ScanProjection.parameter_declarations name member)).trans
          (effectV.2.2.2.2.2.2.2.1 name (by exact member) (by simp)).symm))
  have memory : S4Shape.PublicEqual (S4Shape.Public o.af) t u := by
    intro addr member
    obtain ⟨memF,initF⟩ := effectF.2.2.2.2.1 addr (by simp)
    obtain ⟨memV,initV⟩ := effectV.2.2.2.2.1 addr (by simp)
    obtain ⟨mem,init⟩ := sync.memory addr member
    exact ⟨memF.trans (mem.trans memV.symm),initF.trans (init.trans initV.symm)⟩
  have complete := cumulative.trans ((effectV.weaken (fun _ h => h.elim)).allow_mutable (by simp))
  have after := ScanSync.of_frozen o entry t u current cursor originFrame entryLive liveV liveF inv sync.flags endRead
    (sync.frozenEffect.trans ((effectF.weaken (fun _ h => h.elim)).allow_mutable (by simp)))
    (immutable_trans sync.frozenImmutable pathF.immutable) complete formals cursorRead memory
  exact ⟨t,u,⟨pathF,pathV,S4Shape.V2.RootMemory.CallLockstep.effect_bytes
      (effectV.weaken (fun _ h => h.elim))⟩,after,liveV,complete,afterF,afterV,(by cases checkedF.segment <;> assumption),(by cases checkedV.segment <;> assumption),
    (fun name member => by rw [frameF]; exact allocF.params name member),
    (fun name member => by rw [frameV]; exact allocV.params name member)⟩

#print axioms pair
end SInline.ScanRead
