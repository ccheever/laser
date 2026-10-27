import SInline.ControlPureRewrite
import SInline.ScanSync
import SInline.CallerDeclarations

-- @ref LLP 0002.003#118-s4-the-route — reuse V2's successful finite scalar certificates against the actual inlined scanner and its continuation.
namespace SInline.ScanControl
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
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
    (execF : pureExec LaserFragment.fn_934.locals readonly envF codeF = .ok (outF,.normal))
    (execV : pureExec S4Shape.V2.shapeScan.locals readonly envV codeV = .ok (outV,.normal)) :
    ∃ t u, ScanRelation.PairedPath o f v t u ∧
      Sync o t (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state u) current cursor ∧
      LiveFrame inlineScan u ∧
      Effect inlineScan entry u (scanWrites o.af o.initial o.start o.finish) scanMutable ∧
      Agrees t.frame t.state outF ∧ Agrees u.frame u.state outV ∧
      t.todo = restF ∧ u.todo = restV ∧
      (∀ name ∈ readonly, t.frame.read t.state name = f.frame.read f.state name) ∧
      (∀ name ∈ readonly, u.frame.read u.state name = v.frame.read v.state name) := by
  have transformed := ControlPureRewrite.extend ScanCode.rewrite
    (CodeContext.inline_homomorphic S4Shape.V2.shapeProgram.functions)
    S4Shape.V2.shapeScan.locals inlineScan.locals CallerDeclarations.scan readonly codeV envV outV .normal execV
  obtain ⟨t,pathF,liveF,frameF,localF,afterF,todoT⟩ := control_path
    (p := lexerS3) (a := o.af) sync.frozenLive agreeF todoF execF
  obtain ⟨u,pathV,liveV,frameV,localV,afterV,todoU⟩ := control_path
    (p := inlineProgram) (a := o.av) live agreeV todoV transformed
  have params (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ readonly :=
    protects name (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effectF := effect_of_local sync.frozenLive frameF pathF.callers (localF.restrict params)
  have effectV := effect_of_local live frameV pathV.callers
    (localV.restrict (by intro name member; apply params name; rwa [scan_params,params_eq] at member))
  have inv := Scan.invariant_of_local sync.frozenInv frameF (localF.restrict protects)
  have endRead : Inputs t [("end@1289",u64 o.finish)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (sync.endRead ("end@1289",u64 o.finish) (by simp))
  have cursorRead : Inputs u [("i@1393",u64 cursor)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    rw [frameV,localV.2.2.2.2.2 "i@1393" (protects _ (by simp [Scan.scanKeep]))]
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
      (effectV.weaken (fun _ h => h.elim))⟩,after,liveV,complete,afterF,afterV,todoT,todoU,
    (fun name member => by rw [frameF]; exact localF.2.2.2.2.2 name member),
    (fun name member => by rw [frameV]; exact localV.2.2.2.2.2 name member)⟩

#print axioms pair
end SInline.ScanControl
