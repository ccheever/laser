import S4Shape.V2.ScanJoint.Trace

-- @ref LLP 0002.003#118-s4-the-route — retain the actual initializer's empty traces before the joint loop induction.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- Both complete outer-entry prefixes are proved. The returned checkpoint is
ready for real invariant/rank checking, with no assumed V2 run. -/
theorem initialization_pair (o : ScanProgress.Origin) :
    ∃ h : Header o,
      PairedPath o {o.frozen with todo := .stmt LaserFragment.fn_934.body :: o.frozen.todo}
        {o.variant with todo := .stmt shapeScan.body :: o.variant.todo} h.frozen h.variant := by
  have zero32 : u32 0 = .bits .w32 0 := by decide
  let restF := Stmt.seq Scan.outer ret
  let restV := Stmt.seq outer ret
  let entryF := {o.frozen with todo := .stmt restF :: o.frozen.todo}
  let entryV := {o.variant with todo := .stmt restV :: o.variant.todo}
  obtain ⟨f,checkedF,frameF,localF,inv⟩ := Scan.initialization_checked o.af entryF o.initial
    o.start o.finish o.available o.entries.frozenReady o.ready o.inputs
  obtain ⟨v,checkedV,frameV,localV,cursorV⟩ := ScanProgress.target_initialization code_rows o entryV.todo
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
      (by
        intro name member
        exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
          ((o.entries.formals name member).trans
            (effectV.2.2.2.2.2.2.2.1 name (by rw [params_eq]; exact member) (by simp)).symm)),cursorV,(by
        intro addr member
        obtain ⟨mem,init⟩ := o.entries.memory addr member
        exact ⟨(congrFun localF.2.1 addr).trans (mem.trans (congrFun localV.2.1 addr).symm),
          (congrFun localF.2.2.1 addr).trans (init.trans (congrFun localV.2.2.1 addr).symm)⟩),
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
  have fullF : Path lexerS3 o.af
      {o.frozen with todo := .stmt LaserFragment.fn_934.body :: o.frozen.todo} h.frozen := by
    have first := Path.todoStep lexerS3 o.af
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
  have fullV : Path shapeProgram o.av
      {o.variant with todo := .stmt shapeScan.body :: o.variant.todo} h.variant := by
    have first := Path.todoStep shapeProgram o.av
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

  exact ⟨h,paired_read fullF fullV effectF effectV⟩

#print axioms initialization_pair
end S4Shape.V2.ScanJoint
