import S4Shape.V2.Prep.ScanQuotedSimple

-- @ref LLP 0002.003#118-s4-the-route — retain the template source admission through its exact argument copies, scratch-paid helper and option continuation.
namespace S4Shape.Callee.ScanCoverage.Quoted
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c t : Config} {initial current : LexState}
  {start finish cursor next available : Nat} {accept : Config → Prop}
variable (ordinary : ∀ point, ¬ Relevant point → accept point)
include ordinary

 theorem read_path (live : LiveFrame LaserFragment.fn_934 c)
    (checked : CoreRules.Checked lexerS3 a stmt c exit values t) (frame : t.frame = c.frame)
    (effect : CoreRules.ReadEffect quoteKeep c.frame c.state t.state) :
    Path accept a initial start finish {c with todo := .stmt stmt :: c.todo} t := by
  have full : Effect LaserFragment.fn_934 c t (fun _ => False) :=
    effect_of_read live frame (quote_scope checked) (read_restrict effect (by
      intro name member
      rw [scan_readonly] at member
      exact List.mem_append_left _ member))
  exact Path.of_noAllocation ordinary (ScanSplit.Quoted.checked_path checked full (by simp)) effect.1.1

 theorem template_arm_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available byte : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (held : Held c byte cursor finish initial.base) (inside : cursor < finish)
    (admit : TemplateAdmission accept a initial start finish available) :
    ∃ t exit values next, CoreRules.Checked lexerS3 a templateArm c exit values t ∧
      Path accept a initial start finish {c with todo := .stmt templateArm :: c.todo} t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish next available ∧
      Held t byte cursor finish initial.base ∧
      ((exit = .normal ∧ values = [] ∧ cursor < next ∧ t.frame.read t.state "kind@1773" = .ok (u32 4)) ∨
        ∃ code, exit = .returned ∧ values = [u32 code] ∧ 3 ≤ code ∧ code ≤ 7) ∧
      (exit = .normal → t.todo = c.todo) := by
  let afterBefore : Stmt := .seq (.seq templateArg templateStatement) templateCopies
  let d0 := {c with todo := .stmt afterBefore :: .stmt templatePost :: c.todo}
  have input : Inputs d0 (templateInput current.ntok cursor finish) := by
    intro nv hn
    simp only [templateInput,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl
    · exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("s@1319.ntok",u64 current.ntok) (by simp [LexState.values])
    · exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("i@1393",u64 cursor) (by simp)
    · exact held ("end@1289",u64 finish) (by simp [Held])
  obtain ⟨r,before,fr,er,ar⟩ := read_exec (c := d0) inv.1 (Split.live_todo live _) input template_before_run
  have lr := read_live (Split.live_todo live d0.todo) fr (quote_scope before) er
  have sr := source_of_read inv.1 fr er
  let argBase := {r with todo := .stmt templateStatement :: .stmt templateCopies :: .stmt templatePost :: c.todo}
  have argInputs : Inputs argBase (templateBeforeEnv current.ntok cursor finish) := by
    apply inputs_of_agrees ar
    intro nv hn
    simp only [templateBeforeEnv,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl
  obtain ⟨u,arg,fu,eu,au⟩ := read_exec (c := argBase) sr (Split.live_todo lr _) argInputs template_arg_run
  have frameUC : u.frame = c.frame := fu.trans fr
  have prefixRead : CoreRules.ReadEffect quoteKeep c.frame c.state u.state :=
    er.trans (by simpa only [argBase,fr,d0] using eu)
  have callersR : r.callers = c.callers := quote_scope (c := d0) (t := r) before
  have callersU : u.callers = r.callers := quote_scope (c := argBase) (t := u) arg
  have callersUC : u.callers = c.callers := callersU.trans callersR
  have liveU := read_live live frameUC callersUC prefixRead
  have cursorU : u.frame.read u.state "i@1393" = .ok (u64 cursor) := au _ _ rfl
  have invU := invariant_of_read_cursor inv frameUC prefixRead (by
    intro name hn; exact List.mem_append_left _ hn) (Nat.le_refl _) inv.2.2.2.2.2.1 cursorU
  have heldU : Held u byte cursor finish initial.base := inputs_of_read held frameUC prefixRead (by
    intro nv hn
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl <;> simp [quoteKeep,scanReadonly])
  let callBase := {u with todo := []}
  have callInputs : Inputs callBase [(templateSite.startArgument,u64 cursor),(templateSite.limitArgument,u64 finish),
      (templateSite.scratchArgument,u64 current.ntok)] := by
    apply inputs_of_agrees au
    intro nv hn
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl <;> rfl
  obtain ⟨rawV,tag,payload,rawCall,rawLiveV,invV,callEffect,result0,result1,answer,other⟩ :=
    template_preserves_scan a helpers callBase initial current start finish cursor available
      (Split.live_todo liveU _) invU inside callInputs
  let v := {rawV with todo := .stmt templateCopies :: .stmt templatePost :: c.todo}
  have liveV : LiveFrame LaserFragment.fn_934 v := Split.live_todo rawLiveV _
  have rawVTodo : rawV.todo = [] := by cases rawCall.segment <;> assumption
  have call : CoreRules.Checked lexerS3 a templateStatement
      {u with todo := .stmt templateCopies :: .stmt templatePost :: c.todo} .normal [] v := by
    have h := checked_suffix (c := {u with todo := .stmt templateCopies :: .stmt templatePost :: c.todo})
      (Split.live_todo liveU _) rawCall callEffect.1
    simpa only [rawVTodo,List.nil_append] using h
  have heldV : Held v byte cursor finish initial.base := by
    apply heldU.congr callEffect.1
    intro name value hn
    apply other name
    all_goals
      simp only [List.mem_cons,List.mem_nil_iff,or_false,Prod.mk.injEq] at hn
      rcases hn with ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ <;> decide
  let copiesBase := {v with todo := .stmt templatePost :: c.todo}
  have resultInputs : Inputs copiesBase (templateResultEnv tag payload cursor finish) := by
    intro nv hn
    simp only [templateResultEnv,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl
    · exact result0
    · exact result1
    · exact invV.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("i@1393",u64 cursor) (by simp)
    · exact heldV ("end@1289",u64 finish) (by simp [Held])
  obtain ⟨w,copies,fw,ew,aw⟩ := read_exec (c := copiesBase) invV.1 (Split.live_todo liveV _) resultInputs template_copies_run
  have liveW := read_live (Split.live_todo liveV copiesBase.todo) fw (quote_scope copies) ew
  have sourceW := source_of_read invV.1 fw ew
  let postBase := {w with todo := c.todo}
  have postInputs : Inputs postBase (templateCopiesEnv tag payload cursor finish) := by
    apply inputs_of_agrees aw
    intro nv hn
    simp only [templateCopiesEnv,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl
  obtain ⟨t,post,ft,et,ap⟩ := read_exec (c := postBase) sourceW (Split.live_todo liveW _) postInputs (template_post_run tag)
  have frameTV : t.frame = v.frame := ft.trans fw
  have afterRead : CoreRules.ReadEffect quoteKeep v.frame v.state t.state :=
    ew.trans (by simpa only [postBase,fw,copiesBase] using et)
  have callersW : w.callers = v.callers := quote_scope (c := copiesBase) (t := w) copies
  have callersT : t.callers = w.callers := quote_scope (c := postBase) (t := t) post
  have afterCallers : t.callers = v.callers := callersT.trans callersW
  have liveT := read_live liveV frameTV afterCallers afterRead
  let next := if tag then payload else cursor
  have nextFacts : cursor ≤ next ∧ next ≤ finish ∧ (tag = true → cursor < next) := by
    dsimp [next]
    cases tag with
    | false => exact ⟨Nat.le_refl _,inv.2.2.2.2.2.1,by intro h; cases h⟩
    | true =>
      rcases answer with ⟨h,_⟩ | ⟨_,lo,hi⟩
      · cases h
      · exact ⟨Nat.le_of_lt lo,hi,fun _ => lo⟩
  have cursorT : t.frame.read t.state "i@1393" = .ok (u64 next) := ap _ _ (by cases tag <;> rfl)
  have invT := invariant_of_read_cursor invV frameTV afterRead (by
    intro name hn; exact List.mem_append_left _ hn) nextFacts.1 nextFacts.2.1 cursorT
  have heldT : Held t byte cursor finish initial.base := inputs_of_read heldV frameTV afterRead (by
    intro nv hn
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl <;> simp [quoteKeep,scanReadonly])
  have argCall : CoreRules.Checked lexerS3 a (.seq templateArg templateStatement)
      {r with todo := .stmt templateCopies :: .stmt templatePost :: c.todo} .normal [] v := CoreRules.checked_seq arg call
  have afterBeforePath : CoreRules.Checked lexerS3 a afterBefore {r with todo := .stmt templatePost :: c.todo} .normal [] w :=
    CoreRules.checked_seq argCall copies
  have setupPath : CoreRules.Checked lexerS3 a (.seq templateBefore afterBefore) {c with todo := .stmt templatePost :: c.todo} .normal [] w :=
    CoreRules.checked_seq before afterBeforePath
  have whole : CoreRules.Checked lexerS3 a templateArm c (if tag then .normal else .returned) (if tag then [] else [u32 6]) t := by
    cases tag <;> rw [template_arm_shape] <;> exact CoreRules.checked_seq setupPath post
  have prefixEffect : Effect LaserFragment.fn_934 c u (fun _ => False) := effect_of_read live frameUC callersUC
    (read_restrict prefixRead (by intro name hn; rw [scan_readonly] at hn; exact List.mem_append_left _ hn))
  have afterEffect : Effect LaserFragment.fn_934 v t (fun _ => False) := effect_of_read liveV frameTV afterCallers
    (read_restrict afterRead (by intro name hn; rw [scan_readonly] at hn; exact List.mem_append_left _ hn))
  have allEffect : Effect LaserFragment.fn_934 c t (TokenRange a current.ntok (finish-cursor)) :=
    (prefixEffect.weaken (by intro _ h; cases h)).trans
      (callEffect.trans (afterEffect.weaken (by intro _ h; cases h)))
  have mono : initial.ntok ≤ current.ntok := by
    have eq := inv.2.2.2.2.2.2.2.2.2.2.2.2.1
    split at eq <;> omega
  have spent : current.ntok-initial.ntok ≤ cursor-start := by
    have eq := inv.2.2.2.2.2.2.2.2.2.2.2.2.1
    have seen := inv.2.2.2.2.2.2.2.2.2.2.1
    split at eq <;> omega
  have broad := allEffect.weaken (scan_tail_subrange a initial.ntok start cursor finish current.ntok
    inv.2.2.2.2.1 inv.2.2.2.2.2.1 spent mono)
  have uTodo : u.todo = .stmt templateStatement :: .stmt templateCopies :: .stmt templatePost :: c.todo := by
    cases arg.segment <;> assumption
  have admitted : accept u := admit u current cursor templateSite.startArgument templateSite.limitArgument
    templateSite.scratchArgument templateSite.firstDestination templateSite.lastDestination templateSite.site
    (.stmt templateCopies :: .stmt templatePost :: c.todo) invU inside uTodo
    (callInputs (templateSite.startArgument,u64 cursor) (by simp))
    (callInputs (templateSite.limitArgument,u64 finish) (by simp))
    (callInputs (templateSite.scratchArgument,u64 current.ntok) (by simp))
  have allowedCall : Effect LaserFragment.fn_934
      {u with todo := .stmt templateCopies :: .stmt templatePost :: c.todo} rawV
      (scanWrites a initial start finish) scanMutable :=
    (callEffect.weaken (scan_tail_subrange a initial.ntok start cursor finish current.ntok
      inv.2.2.2.2.1 inv.2.2.2.2.2.1 spent mono)).allow_mutable (by simp)
  have callPath : Path accept a initial start finish u v := by
    let actualBase := {u with todo := .stmt templateCopies :: .stmt templatePost :: c.todo}
    have path := checked_call_path (c := actualBase) (Split.live_todo liveU _) ordinary rawCall allowedCall (by
      change accept {u with todo := .stmt templateStatement :: .stmt templateCopies :: .stmt templatePost :: c.todo}
      rw [Split.restore_todo uTodo]
      exact admitted)
    change Path accept a initial start finish
      {u with todo := .stmt templateStatement :: .stmt templateCopies :: .stmt templatePost :: c.todo}
      {rawV with todo := rawV.todo ++ .stmt templateCopies :: .stmt templatePost :: c.todo} at path
    rw [Split.restore_todo uTodo,rawVTodo,List.nil_append] at path
    exact path
  have cShape : templateArm = .seq (.seq templateBefore afterBefore) templatePost := template_arm_shape
  have p0 := Path.todoStep (initial := initial) (start := start) (finish := finish) ordinary a (Split.live_todo live (.stmt templateArm :: c.todo))
    (by rw [cShape]; exact step_seq lexerS3 c (.seq templateBefore afterBefore) templatePost)
  have p1 := Path.todoStep (initial := initial) (start := start) (finish := finish) ordinary a (Split.live_todo live (.stmt (.seq templateBefore afterBefore) :: .stmt templatePost :: c.todo))
    (step_seq lexerS3 {c with todo := .stmt templatePost :: c.todo} templateBefore afterBefore)
  have pBefore := read_path (initial := initial) (start := start) (finish := finish) (ordinary := ordinary) (c := d0) (Split.live_todo live _) before fr er
  have rTodo : r.todo = .stmt afterBefore :: .stmt templatePost :: c.todo := by cases before.segment <;> assumption
  have p2 := Path.todoStep (initial := initial) (start := start) (finish := finish) ordinary a lr (by
    have h := step_seq lexerS3 {r with todo := .stmt templatePost :: c.todo} (.seq templateArg templateStatement) templateCopies
    change step lexerS3 {r with todo := .stmt afterBefore :: .stmt templatePost :: c.todo} = _ at h
    rw [Split.restore_todo rTodo] at h
    exact h)
  have p3 := Path.todoStep (initial := initial) (start := start) (finish := finish) ordinary a (Split.live_todo lr (.stmt (.seq templateArg templateStatement) :: .stmt templateCopies :: .stmt templatePost :: c.todo))
    (step_seq lexerS3 {r with todo := .stmt templateCopies :: .stmt templatePost :: c.todo} templateArg templateStatement)
  have pArg := read_path (initial := initial) (start := start) (finish := finish) (ordinary := ordinary) (c := argBase) (Split.live_todo lr _) arg fu eu
  have vTodo : v.todo = .stmt templateCopies :: .stmt templatePost :: c.todo := rfl
  have pCopies := read_path (initial := initial) (start := start) (finish := finish) (ordinary := ordinary) (c := copiesBase) (Split.live_todo liveV _) copies fw ew
  change Path accept a initial start finish {v with todo := .stmt templateCopies :: .stmt templatePost :: c.todo} w at pCopies
  rw [Split.restore_todo vTodo] at pCopies
  have wTodo : w.todo = .stmt templatePost :: c.todo := by cases copies.segment <;> assumption
  have pPost := read_path (initial := initial) (start := start) (finish := finish) (ordinary := ordinary) (c := postBase) (Split.live_todo liveW _) post ft et
  change Path accept a initial start finish {w with todo := .stmt templatePost :: c.todo} t at pPost
  rw [Split.restore_todo wTodo] at pPost
  have path : Path accept a initial start finish {c with todo := .stmt templateArm :: c.todo} t :=
    p0.trans (p1.trans (pBefore.trans (p2.trans (p3.trans (pArg.trans (callPath.trans (pCopies.trans pPost)))))))
  refine ⟨t,_,_,next,whole,path,liveT,invT,heldT,?_,?_⟩
  · cases tag
    · exact Or.inr ⟨6,rfl,rfl,by decide,by decide⟩
    · exact Or.inl ⟨rfl,rfl,nextFacts.2.2 rfl,ap _ _ rfl⟩
  · cases tag
    · intro h; cases h
    · intro _; cases whole.segment <;> assumption


#print axioms template_arm_checked
end S4Shape.Callee.ScanCoverage.Quoted
