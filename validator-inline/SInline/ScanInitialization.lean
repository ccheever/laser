import SInline.ScanRelation
import SInline.CallerDeclarations

-- @ref LLP 0002.003#118-s4-the-route — enter the reused scanner joint relation through actual frozen and inline cursor initialization.
namespace SInline.ScanInitialization
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem entry_env_param (o : S4Shape.V2.ScanProgress.Origin) (nv : Name × Value) (member : nv ∈ entryEnv o) :
    nv.1 ∈ LaserFragment.fn_934.params.flatMap paramNames := by
  simp only [entryEnv,LexState.values,List.mem_append,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl) <;> simp [Scan.scan_params]

 theorem entry_inputs (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (ready : FrameReady inlineScan entry) : Inputs entry (entryEnv o) := by
  intro nv member
  have initial := target_entry_inputs o nv member
  rw [originFrame] at initial
  change (Projection.config S4Shape.V2.shapeScan.locals.length entry).frame.read entry.state nv.1 = .ok nv.2 at initial
  rw [Projection.named_read S4Shape.V2.shapeScan inlineScan entry scan_original_locals ready.2.2.1 nv.1
    (ScanProjection.parameter_declarations nv.1 (entry_env_param o nv member))] at initial
  exact initial

 theorem target_initialization (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (ready : FrameReady inlineScan entry) (todo : List Task) :
    ∃ t, Checked inlineProgram o.av initialization {entry with todo} .normal [] t ∧
      t.frame = entry.frame ∧
      LocalEffect entry.frame (LaserFragment.fn_934.params.flatMap paramNames) entry.state t.state ∧
      Inputs t [("i@1393",u64 o.start)] := by
  let env' := ("i@1393",u64 o.start)::entryEnv o
  have decl : inlineScan.locals.find? (fun d => decide (d.name = "i@1393")) =
      some ⟨"i@1393", .int .w64 .unsigned .size, "i@1393"⟩ := rfl
  have run : Symbolic.exec inlineScan.locals (LaserFragment.fn_934.params.flatMap paramNames)
      Symbolic.noLengths (entryEnv o) initialization = .ok (env',none) := by
    rw [ScanCode.initialization_shape]
    simp [Symbolic.exec,Symbolic.eval,Symbolic.read,decl,Scan.scan_params,
      env',entryEnv,LexState.values,u64,Ty.accepts,Width.bits,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.exec_sound inlineProgram o.av initialization
    {entry with todo} ready.2.2.1 ready.2.2.2.1 (agrees_of_inputs (entry_inputs o entry originFrame ready))
    (Symbolic.noLengths_sound _ _) run
  refine ⟨t,checked,frame,effect,?_⟩
  apply inputs_of_agrees agree
  intro nv member
  rcases List.mem_singleton.mp member with rfl
  simp [env',Symbolic.read,Option.toExcept]

 theorem initialization (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (ready : FrameReady inlineScan entry) :
    ∃ h : ScanRelation.Header o entry,
      ScanRelation.PairedPath o
        {o.frozen with todo := .stmt LaserFragment.fn_934.body::o.frozen.todo}
        {entry with todo := .stmt inlineScan.body::entry.todo} h.logical.frozen h.actual := by
  have zero32 : u32 0 = .bits .w32 0 := by decide
  let restF := Stmt.seq Scan.outer ret
  let restV := Stmt.seq ScanCode.outer ret
  let entryF := {o.frozen with todo := .stmt restF::o.frozen.todo}
  let entryV := {entry with todo := .stmt restV::entry.todo}
  obtain ⟨f,checkedF,frameF,localF,inv⟩ := Scan.initialization_checked o.af entryF o.initial
    o.start o.finish o.available o.entries.frozenReady o.ready o.inputs
  obtain ⟨v,checkedV,frameV,localV,cursorV⟩ := target_initialization o entry originFrame ready entryV.todo
  have callersF : f.callers = o.frozen.callers := by cases checkedF.segment <;> assumption
  have callersV : v.callers = entry.callers := by cases checkedV.segment <;> assumption
  have effectF : Effect LaserFragment.fn_934 o.frozen f (fun _ => False) :=
    effect_of_local o.entries.frozenReady.live frameF callersF localF
  have localV' : LocalEffect entry.frame (inlineScan.params.flatMap paramNames) entry.state v.state := by
    rw [scan_params,params_eq]
    exact localV
  have effectV : Effect inlineScan entry v (fun _ => False) := effect_of_local ready.live frameV callersV localV'
  have liveV : LiveFrame inlineScan v := ready.live.local frameV callersV localV'
  let masked := PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v
  have effectOld : Effect S4Shape.V2.shapeScan o.variant masked (fun _ => False) := by
    have projected := EffectProjection.effect S4Shape.V2.shapeScan inlineScan entry v (fun _ => False) []
      scan_params scan_original_locals ScanProjection.parameter_declarations ready.live effectV
    rw [←originFrame] at projected
    exact projected
  have endF : Inputs f [("end@1289",u64 o.finish)] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (o.inputs ("end@1289",u64 o.finish) (by simp [LexState.values]))
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      f.frame.read f.state name = masked.frame.read masked.state name := by
    intro name member
    exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
      ((o.entries.formals name member).trans
        (effectOld.2.2.2.2.2.2.2.1 name (by rw [params_eq]; exact member) (by simp)).symm)
  have cursorMasked : Inputs masked [("i@1393",u64 o.start)] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    rw [PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan v entry.state scan_original_locals
      liveV.shape liveV.distinct "i@1393" (by decide +kernel)]
    exact cursorV ("i@1393",u64 o.start) (by simp)
  have memory : S4Shape.PublicEqual (S4Shape.Public o.af) f masked := by
    intro addr member
    obtain ⟨mem,init⟩ := o.entries.memory addr member
    have memEntry : entry.state.mem = o.variant.state.mem := by rw [originFrame]; rfl
    have initEntry : entry.state.initialized = o.variant.state.initialized := by rw [originFrame]; rfl
    exact ⟨(congrFun localF.2.1 addr).trans (mem.trans ((congrFun memEntry addr).symm.trans (congrFun localV.2.1 addr).symm)),
      (congrFun localF.2.2.1 addr).trans (init.trans ((congrFun initEntry addr).symm.trans (congrFun localV.2.2.1 addr).symm))⟩
  have noWrites : S4Shape.Callee.WritableFootprint S4Shape.V2.shapeProgram o.av (fun _ => False) := fun _ impossible => impossible.elim
  have sync : S4Shape.V2.ScanProgress.Sync o f masked o.initial o.start :=
    ⟨o.entries.frozenReady.live.local frameF callersF localF,
      PrivateProjection.live S4Shape.V2.shapeScan inlineScan v entry.state rfl scan_results scan_original_locals liveV,
      inv,scan_header_flags_initial o.ready,endF,frameF,effectOld.1,callersF,effectOld.2.1,formals,cursorMasked,memory,
      (effectF.weaken (fun _ impossible => impossible.elim)).allow_mutable (by simp),
      (effectOld.weaken (fun _ impossible => impossible.elim)).allow_mutable (by simp),checkedF.immutable,
      S4Shape.Callee.immutable_of_effect o.contract noWrites effectOld,
      S4Shape.Callee.contract_of_effect o.contract (by decide) noWrites effectOld,
      S4Shape.Callee.poolsReady_of_effect o.pools o.contract noWrites effectOld⟩
  have todoF : f.todo = entryF.todo := by cases checkedF.segment <;> assumption
  have todoV : v.todo = entryV.todo := by cases checkedV.segment <;> assumption
  let hf := {f with todo := ScanSplit.headTasks none (frozenTail o)}
  let hv := {v with todo := ScanCode.headTasks none (ScanCode.tail entry)}
  let logical : S4Shape.V2.ScanProgress.Header o :=
    ⟨hf,{masked with todo := headTasks none (variantTail o)},o.initial,o.start,none,
      sync.with_todo _ _,rfl,rfl,Or.inl rfl⟩
  let h : ScanRelation.Header o entry :=
    ⟨logical,hv,rfl,rfl,Split.live_todo liveV _,
      by exact (effectV.weaken (fun _ impossible => impossible.elim)).allow_mutable (by simp)⟩
  have sourcePath : S4Shape.V2.ScanProgress.Path lexerS3 o.af
      {o.frozen with todo := .stmt LaserFragment.fn_934.body::o.frozen.todo} hf := by
    have first := Path.todoStep lexerS3 o.af
      {o.frozen with todo := .stmt (.seq Scan.initialization restF)::o.frozen.todo}
      (step_seq lexerS3 o.frozen Scan.initialization restF)
    have middle := Path.of_checked checkedF frameF
    have next := step_seq lexerS3 {f with todo := o.frozen.todo} Scan.outer ret
    have next' : step lexerS3 f = .next {f with todo := .stmt Scan.outer::frozenTail o} := by
      change step lexerS3 {f with todo := entryF.todo} = _ at next
      rw [Split.restore_todo todoF] at next
      exact next
    have third := Path.todoStep lexerS3 o.af f next'
    have last := Path.todoStep lexerS3 o.af {f with todo := .stmt Scan.outer::frozenTail o}
      (step_while lexerS3 {f with todo := frozenTail o} Scan.prep Scan.body Scan.condition Scan.annotation)
    simpa only [Scan.body_shape,restF,ret,Scan.outer,hf,ScanSplit.headTasks,zero32] using first.trans (middle.trans (third.trans last))
  have targetPath : S4Shape.V2.ScanProgress.Path inlineProgram o.av
      {entry with todo := .stmt inlineScan.body::entry.todo} hv := by
    have first := Path.todoStep inlineProgram o.av
      {entry with todo := .stmt (.seq S4Shape.V2.ScanProgress.initialization restV)::entry.todo}
      (step_seq inlineProgram entry S4Shape.V2.ScanProgress.initialization restV)
    have middle := Path.of_checked checkedV frameV
    have next := step_seq inlineProgram {v with todo := entry.todo} ScanCode.outer ret
    have next' : step inlineProgram v = .next {v with todo := .stmt ScanCode.outer::ScanCode.tail entry} := by
      change step inlineProgram {v with todo := entryV.todo} = _ at next
      rw [Split.restore_todo todoV] at next
      exact next
    have third := Path.todoStep inlineProgram o.av v next'
    have last : Path inlineProgram o.av {v with todo := .stmt ScanCode.outer::ScanCode.tail entry} hv := by
      rw [ScanCode.outer_shape]
      exact Path.todoStep inlineProgram o.av _
        (step_while inlineProgram {v with todo := ScanCode.tail entry} ScanCode.prep ScanCode.body condition annotation)
    simpa only [ScanCode.body_shape,restV] using first.trans (middle.trans (third.trans last))
  exact ⟨h,sourcePath,targetPath,S4Shape.V2.RootMemory.CallLockstep.quiet localV.2.1 localV.2.2.1 localV.2.2.2.1⟩

#print axioms initialization
end SInline.ScanInitialization
