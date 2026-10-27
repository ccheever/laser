import SInline.ScanSync
import SInline.PureRewrite
import SInline.CallerDeclarations
import S4Shape.V2.ScanJoint.State
import S4Shape.V2.ScanValues.Column
import Validator.Showcase.LexerCore.ScanIdentPunct.Column

-- @ref LLP 0002.003#118-s4-the-route — reuse the joint diagnostic-column certificates and source invariant with the actual extended inline frame.
namespace SInline.ScanColumn
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress (Sync Path)
open S4Shape.V2
open S4Shape.V2.ScanJoint (paths_same_continuation)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def columnKeep := Scan.Column.keep ++ ["c@1484","begin@1610"]

theorem column_pair (o : S4Shape.V2.ScanProgress.Origin) (entry f v : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (live : LiveFrame inlineScan v)
    (sync : Sync o f (PrivateProjection.config shapeScan.locals.length entry.state v) current cursor)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (argumentsF : Inputs f (Scan.Column.inputEnv cursor current.base))
    (argumentsV : Inputs v (ScanValues.Column.inputEnv cursor current.base))
    (todoF : f.todo = .stmt Scan.bodyLeftTail :: restF)
    (todoV : v.todo = .stmt (ScanCode.rewrite ScanValues.Column.code) :: restV) :
    ∃ t u, ScanRelation.PairedPath o f v t u ∧
      Sync o t (PrivateProjection.config shapeScan.locals.length entry.state u) current cursor ∧
      LiveFrame inlineScan u ∧ Effect inlineScan entry u (scanWrites o.af o.initial o.start o.finish) scanMutable ∧
      Inputs t [("bad_col@1360",u32 (cursor-current.base+1))] ∧
      Inputs u [("bad_col@1360",u32 (cursor-current.base+1))] ∧
      (∀ name ∈ ["c@1484","begin@1610"], t.frame.read t.state name = f.frame.read f.state name) ∧
      (∀ name ∈ ["c@1484","begin@1610"], u.frame.read u.state name = v.frame.read v.state name) ∧
      t.todo = restF ∧ u.todo = restV := by
  have base : current.base ≤ cursor := by
    have baseEq := sync.frozenInv.2.2.2.2.2.2.2.2.2.1
    have ordered := sync.frozenInv.2.2.2.2.1
    have initialBase : o.initial.base ≤ o.start := by
      obtain ⟨_,_,_,_,_,base,_⟩ := o.ready
      exact base
    omega
  have bound : cursor ≤ 16777214 := by
    have := sync.cursor_bound
    have := sync.finish_bound
    have : o.af.n ≤ 16777214 := sync.frozenInv.1.1.1.1
    omega
  have avoidF : ScanSplit.IdentPunct.Avoids ["c@1484","begin@1610"] Scan.bodyLeftTail := by
    simp [ScanSplit.IdentPunct.Avoids,Scan.Column.body_shape,Scan.Column.arithmetic_shape,
      Scan.Column.conversion_shape,Scan.Column.write_shape]
  have avoidV : ScanSplit.IdentPunct.Avoids ["c@1484","begin@1610"] ScanValues.Column.code := by
    simp [ScanSplit.IdentPunct.Avoids,ScanValues.Column.code_shape,ScanValues.Column.arithmetic_shape,
      ScanValues.Column.conversion_shape,ScanValues.Column.write_shape]
  have execF := (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.Column.keep
    LaserFragment.fn_934.locals noLengths Scan.bodyLeftTail avoidF
    (Scan.Column.inputEnv cursor current.base)).trans
      (Scan.Column.column_exec _ Scan.Column.declarations cursor current.base base bound)
  have execV := (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] ScanValues.Column.keep
    shapeScan.locals noLengths ScanValues.Column.code avoidV
    (ScanValues.Column.inputEnv cursor current.base)).trans
      (ScanValues.Column.column_exec cursor current.base base bound)
  obtain ⟨t,pathF,_,frameF,localF,agreeF,todoT⟩ := ScanValues.Lockstep.scalar_path
    (p := lexerS3) (a := o.af) sync.frozenLive (Simple.agrees_of_inputs argumentsF) todoF execF
  have transformed := PureRewrite.extend ScanCode.rewrite (CodeContext.inline_homomorphic shapeProgram.functions)
    shapeScan.locals inlineScan.locals CallerDeclarations.scan columnKeep Hoare.CoreRules.Symbolic.noLengths
    ScanValues.Column.code _ _ _ execV
  obtain ⟨u,pathV,liveV,frameV,localV,agreeV,todoU⟩ := ScanValues.Lockstep.scalar_path
    (p := inlineProgram) (a := o.av) live (Simple.agrees_of_inputs argumentsV) todoV transformed
  have protects (name : Name) (formal : name ∈ LaserFragment.fn_934.params.flatMap paramNames)
      (notBad : name ∉ ["bad_col@1360"]) : name ∈ columnKeep := by
    apply List.mem_append_left
    apply List.mem_filter.mpr
    refine ⟨List.mem_append_left _ (Scan.scan_readonly ▸ formal),?_⟩
    simpa using notBad
  have effectF : Effect LaserFragment.fn_934 f t (fun _ => False) ["bad_col@1360"] :=
    effect_of_local_except sync.frozenLive frameF pathF.callers localF protects
  have effectV : Effect inlineScan v u (fun _ => False) ["bad_col@1360"] :=
    effect_of_local_except live frameV pathV.callers localV
      (by intro name formal readonly; apply protects name; rwa [scan_params,ScanProgress.params_eq] at formal; exact readonly)
  have paired : ScanRelation.PairedPath o f v t u :=
    ⟨pathF,pathV,S4Shape.V2.RootMemory.CallLockstep.effect_bytes (effectV.weaken (fun _ h => h.elim))⟩
  obtain ⟨known,checked,_,inv,knownEffect,_⟩ := Scan.Column.checked o.af {f with todo := restF}
    o.initial current o.start o.finish cursor o.available (Split.live_todo sync.frozenLive _)
    sync.frozenInv (by
      obtain ⟨_,_,_,_,_,base,rest⟩ := o.ready
      exact base) argumentsF
  have knownTodo : known.todo = restF := by cases checked.segment <;> assumption
  have knownSteps := checked.segment.path
  change Steps lexerS3 checked.count {f with todo := .stmt Scan.bodyLeftTail :: restF} known at knownSteps
  rw [Split.restore_todo todoF] at knownSteps
  have equal := paths_same_continuation pathF.steps knownSteps (todoT.trans knownTodo.symm)
    (pathF.callers.trans knownEffect.2.1.symm)
  have afterInv : ScanInvariant o.af t o.initial current o.start o.finish cursor o.available := equal ▸ inv
  have badF : Inputs t [("bad_col@1360",u32 (cursor-current.base+1))] := by
    apply inputs_of_agrees agreeF
    intro nv member; rcases List.mem_singleton.mp member with rfl
    rfl
  have badV : Inputs u [("bad_col@1360",u32 (cursor-current.base+1))] := by
    apply inputs_of_agrees agreeV
    intro nv member; rcases List.mem_singleton.mp member with rfl
    rfl
  have endRead : Inputs t [("end@1289",u64 o.finish)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (sync.endRead ("end@1289",u64 o.finish) (by simp))
  have cursorRead : Inputs u [("i@1393",u64 cursor)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    rw [frameV,localV.2.2.2.2.2 "i@1393" (by simp [columnKeep,Scan.Column.keep,Scan.scanKeep,Scan.scanReadonly])]
    exact (PrivateProjection.named_read shapeScan inlineScan v entry.state scan_original_locals
      live.shape live.distinct "i@1393" (by decide +kernel)).symm.trans
      (sync.cursorRead ("i@1393",u64 cursor) (by simp))
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      t.frame.read t.state name = u.frame.read u.state name := by
    intro name member
    by_cases bad : name = "bad_col@1360"
    · subst name
      exact (badF ("bad_col@1360",u32 (cursor-current.base+1)) (by simp)).trans
        (badV ("bad_col@1360",u32 (cursor-current.base+1)) (by simp)).symm
    · exact (effectF.2.2.2.2.2.2.2.1 name member (by simpa using bad)).trans
        ((sync.formals name member).trans
          ((PrivateProjection.named_read shapeScan inlineScan v entry.state scan_original_locals
            live.shape live.distinct name (ScanProjection.parameter_declarations name member)).trans
            (effectV.2.2.2.2.2.2.2.1 name (by exact member) (by simpa using bad)).symm))
  have memory : S4Shape.PublicEqual (S4Shape.Public o.af) t u := by
    intro addr member
    obtain ⟨mf,if_⟩ := effectF.2.2.2.2.1 addr (by simp)
    obtain ⟨mv,iv⟩ := effectV.2.2.2.2.1 addr (by simp)
    obtain ⟨m,i⟩ := sync.memory addr member
    exact ⟨mf.trans (m.trans mv.symm),if_.trans (i.trans iv.symm)⟩
  have complete := cumulative.trans
    ((effectV.weaken (fun _ h => h.elim)).allow_mutable (by simp [scanMutable]))
  have after := ScanSync.of_frozen o entry t u current cursor originFrame entryLive liveV
    (Split.live_after sync.frozenLive effectF) afterInv sync.flags endRead
    (sync.frozenEffect.trans ((effectF.weaken (fun _ h => h.elim)).allow_mutable (by simp [scanMutable])))
    (immutable_trans sync.frozenImmutable pathF.immutable) complete formals cursorRead memory
  exact ⟨t,u,paired,after,liveV,complete,badF,badV,
    (fun name member => by rw [frameF]; exact localF.2.2.2.2.2 name (List.mem_append_right _ member)),
    (fun name member => by rw [frameV]; exact localV.2.2.2.2.2 name (List.mem_append_right _ member)),todoT,todoU⟩

#print axioms column_pair
end SInline.ScanColumn
