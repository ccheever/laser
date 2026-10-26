import S4Shape.V2.Scan.Header
import S4Shape.Cells

/-!
[inferred] Establish the paired first checkpoint using the frozen checked
initialization and V2's actual direct cursor assignment. EntryPair supplies
all equal formals, caller aliases, public bytes and initialized bits.
-- @ref LLP 0002.003#118-s4-the-route — simulate the frozen entry without adding a caller premise.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def entryEnv (o : Origin) : List (Name × Value) :=
  o.initial.values "s@1319" ++ [("start@1300",u64 o.start),
    ("end@1289",u64 o.finish),("bad_col@1360",u32 1)]

private theorem entry_env_param (o : Origin) (nv : Name × Value) (mem : nv ∈ entryEnv o) :
    nv.1 ∈ LaserFragment.fn_934.params.flatMap paramNames := by
  simp only [entryEnv,LexState.values,List.mem_append,List.mem_cons,List.mem_nil_iff,or_false] at mem
  rcases mem with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl) <;> simp [Scan.scan_params]

theorem target_entry_inputs (o : Origin) : Inputs o.variant (entryEnv o) := by
  intro nv mem
  exact (o.entries.formals nv.1 (entry_env_param o nv mem)).symm.trans (o.inputs nv mem)

theorem target_initialization (code : CodeRows) (o : Origin) (todo : List Task) :
    ∃ t, Checked shapeProgram o.av initialization {o.variant with todo := todo} .normal [] t ∧
      t.frame = o.variant.frame ∧
      LocalEffect o.variant.frame (LaserFragment.fn_934.params.flatMap paramNames) o.variant.state t.state ∧
      Inputs t [("i@1393",u64 o.start)] := by
  let env' := ("i@1393",u64 o.start) :: entryEnv o
  have decl : shapeScan.locals.find? (fun d => decide (d.name = "i@1393")) =
      some ⟨"i@1393", .int .w64 .unsigned .size, "i@1393"⟩ := cursor_decl
  have run : Symbolic.exec shapeScan.locals (LaserFragment.fn_934.params.flatMap paramNames)
      Symbolic.noLengths (entryEnv o) initialization = .ok (env',none) := by
    rw [code.initialization_shape]
    simp [Symbolic.exec,Symbolic.eval,Symbolic.read,decl,Scan.scan_params,
      env',entryEnv,LexState.values,u64,Ty.accepts,Width.bits,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.exec_sound shapeProgram o.av initialization
    {o.variant with todo := todo} o.entries.variantReady.2.2.1 o.entries.variantReady.2.2.2.1
    (agrees_of_inputs (target_entry_inputs o)) (Symbolic.noLengths_sound _ _) run
  refine ⟨t,checked,frame,effect,?_⟩
  apply inputs_of_agrees agree
  intro nv mem
  rcases List.mem_singleton.mp mem with rfl
  simp [env',Symbolic.read,Option.toExcept]

private theorem pair_formals (o : Origin)
    (effectF : Effect LaserFragment.fn_934 o.frozen f (fun _ => False))
    (effectV : Effect shapeScan o.variant v (fun _ => False)) :
    ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      f.frame.read f.state name = v.frame.read v.state name := by
  intro name mem
  exact (effectF.2.2.2.2.2.2.2.1 name mem (by simp)).trans
    ((o.entries.formals name mem).trans
      (effectV.2.2.2.2.2.2.2.1 name (by rw [params_eq]; exact mem) (by simp)).symm)

private theorem pair_memory (o : Origin)
    (effectF : LocalEffect o.frozen.frame roF o.frozen.state f.state)
    (effectV : LocalEffect o.variant.frame roV o.variant.state v.state) :
    PublicEqual (Public o.af) f v := by
  intro addr member
  obtain ⟨mem,init⟩ := o.entries.memory addr member
  exact ⟨(congrFun effectF.2.1 addr).trans (mem.trans (congrFun effectV.2.1 addr).symm),
    (congrFun effectF.2.2.1 addr).trans (init.trans (congrFun effectV.2.2.1 addr).symm)⟩

/-- Both complete outer-entry prefixes are proved. The returned checkpoint is
ready for real invariant/rank checking, with no assumed V2 run. -/
theorem initialization_pair (code : CodeRows) (o : Origin) :
    ∃ h : Header o,
      Path lexerS3 o.af {o.frozen with todo := .stmt LaserFragment.fn_934.body :: o.frozen.todo} h.frozen ∧
      Path shapeProgram o.av {o.variant with todo := .stmt shapeScan.body :: o.variant.todo} h.variant := by
  have zero32 : u32 0 = .bits .w32 0 := by decide
  let restF := Stmt.seq Scan.outer ret
  let restV := Stmt.seq outer ret
  let entryF := {o.frozen with todo := .stmt restF :: o.frozen.todo}
  let entryV := {o.variant with todo := .stmt restV :: o.variant.todo}
  obtain ⟨f,checkedF,frameF,localF,inv⟩ := Scan.initialization_checked o.af entryF o.initial
    o.start o.finish o.available o.entries.frozenReady o.ready o.inputs
  obtain ⟨v,checkedV,frameV,localV,cursorV⟩ := target_initialization code o entryV.todo
  have callersF : f.callers = o.frozen.callers := by cases checkedF.segment <;> assumption
  have callersV : v.callers = o.variant.callers := by cases checkedV.segment <;> assumption
  have effectF : Effect LaserFragment.fn_934 o.frozen f (fun _ => False) :=
    effect_of_local o.entries.frozenReady.live frameF callersF localF
  have localV' : LocalEffect o.variant.frame (shapeScan.params.flatMap paramNames) o.variant.state v.state := by
    rw [params_eq]; exact localV
  have effectV : Effect shapeScan o.variant v (fun _ => False) :=
    effect_of_local o.entries.variantReady.live frameV callersV localV'
  have endF : Inputs f [("end@1289",u64 o.finish)] := by
    intro nv mem
    rcases List.mem_singleton.mp mem with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (o.inputs ("end@1289",u64 o.finish) (by simp [LexState.values]))
  have sync : Sync o f v o.initial o.start :=
    ⟨o.entries.frozenReady.live.local frameF callersF localF,
      o.entries.variantReady.live.local frameV callersV localV',inv,
      scan_header_flags_initial o.ready,endF,frameF,frameV,callersF,callersV,
      pair_formals o effectF effectV,cursorV,pair_memory o localF localV,
      (effectF.weaken (fun _ h => False.elim h)).allow_mutable (by simp),
      (effectV.weaken (fun _ h => False.elim h)).allow_mutable (by simp),
      checkedF.immutable,checkedV.immutable,
      by simpa only [localV.2.1] using o.contract,
      by simpa only [PoolsReady,frameV,localV.2.1,localV.2.2.1] using o.pools⟩
  have todoF : f.todo = entryF.todo := by cases checkedF.segment <;> assumption
  have todoV : v.todo = entryV.todo := by cases checkedV.segment <;> assumption
  let hf := {f with todo := ScanSplit.headTasks none (frozenTail o)}
  let hv := {v with todo := headTasks none (variantTail o)}
  let h : Header o := ⟨hf,hv,o.initial,o.start,none,
    sync.with_todo _ _,rfl,rfl,Or.inl rfl⟩
  refine ⟨h,?_,?_⟩
  · have first := Path.todoStep lexerS3 o.af
      {o.frozen with todo := .stmt (.seq Scan.initialization restF) :: o.frozen.todo}
      (step_seq lexerS3 o.frozen Scan.initialization restF)
    have middle := Path.of_checked checkedF frameF
    have next := step_seq lexerS3 {f with todo := o.frozen.todo} Scan.outer ret
    have next' : step lexerS3 f = .next {f with todo := .stmt Scan.outer :: frozenTail o} := by
      change step lexerS3 {f with todo := entryF.todo} = _ at next
      rw [Split.restore_todo todoF] at next
      exact next
    have third := Path.todoStep lexerS3 o.af f next'
    have last := Path.todoStep lexerS3 o.af {f with todo := .stmt Scan.outer :: frozenTail o}
      (step_while lexerS3 {f with todo := frozenTail o} Scan.prep Scan.body Scan.condition Scan.annotation)
    have joined := first.trans (middle.trans (third.trans last))
    simpa only [Scan.body_shape,restF,ret,Scan.outer,h,hf,ScanSplit.headTasks,zero32] using joined
  · have first := Path.todoStep shapeProgram o.av
      {o.variant with todo := .stmt (.seq initialization restV) :: o.variant.todo}
      (step_seq shapeProgram o.variant initialization restV)
    have middle := Path.of_checked checkedV frameV
    have next := step_seq shapeProgram {v with todo := o.variant.todo} outer ret
    have next' : step shapeProgram v = .next {v with todo := .stmt outer :: variantTail o} := by
      change step shapeProgram {v with todo := entryV.todo} = _ at next
      rw [Split.restore_todo todoV] at next
      exact next
    have third := Path.todoStep shapeProgram o.av v next'
    have last : Path shapeProgram o.av {v with todo := .stmt outer :: variantTail o} hv := by
      rw [outer_shape]
      exact Path.todoStep shapeProgram o.av _
        (step_while shapeProgram {v with todo := variantTail o} prep body condition annotation)
    have joined := first.trans (middle.trans (third.trans last))
    simpa only [body_shape,restV,h] using joined

#print axioms target_initialization
#print axioms initialization_pair
end S4Shape.V2.ScanProgress
