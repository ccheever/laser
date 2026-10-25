import Validator.Showcase.LexerCore.ScanQuotedColor.TemplateCode
import Validator.Showcase.LexerCore.ScanQuotedColor.Finish

/-!
[inferred] The template arm pays scratch from the scan invariant and preserves committed tokens on both helper results.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual template call and Option continuation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 5000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem template_arm_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available byte : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (held : Held c byte cursor finish initial.base) (inside : cursor < finish) :
    ∃ t exit values next, Checked lexerS3 a templateArm c exit values t ∧
      Path a initial start finish {c with todo := .stmt templateArm :: c.todo} t ∧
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
  have prefixRead : ReadEffect quoteKeep c.frame c.state u.state :=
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
  let callBase := {u with todo := .stmt templateCopies :: .stmt templatePost :: c.todo}
  have callInputs : Inputs callBase [(templateSite.startArgument,u64 cursor),(templateSite.limitArgument,u64 finish),
      (templateSite.scratchArgument,u64 current.ntok)] := by
    apply inputs_of_agrees au
    intro nv hn
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl <;> rfl
  obtain ⟨v,tag,payload,call,liveV,invV,callEffect,result0,result1,answer,other⟩ :=
    template_preserves_scan a helpers callBase initial current start finish cursor available
      (Split.live_todo liveU _) invU inside callInputs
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
  have afterRead : ReadEffect quoteKeep v.frame v.state t.state :=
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
  have argCall : Checked lexerS3 a (.seq templateArg templateStatement)
      {r with todo := .stmt templateCopies :: .stmt templatePost :: c.todo} .normal [] v := checked_seq arg call
  have afterBeforePath : Checked lexerS3 a afterBefore {r with todo := .stmt templatePost :: c.todo} .normal [] w :=
    checked_seq argCall copies
  have setupPath : Checked lexerS3 a (.seq templateBefore afterBefore) {c with todo := .stmt templatePost :: c.todo} .normal [] w :=
    checked_seq before afterBeforePath
  have whole : Checked lexerS3 a templateArm c (if tag then .normal else .returned) (if tag then [] else [u32 6]) t := by
    cases tag <;> rw [template_arm_shape] <;> exact checked_seq setupPath post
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
  have path : Path a initial start finish {c with todo := .stmt templateArm :: c.todo} t :=
    ⟨whole.count,whole.segment.path,whole.safe,whole.immutable,broad.allow_mutable (by simp)⟩
  refine ⟨t,_,_,next,whole,path,liveT,invT,heldT,?_,?_⟩
  · cases tag
    · exact Or.inr ⟨6,rfl,rfl,by decide,by decide⟩
    · exact Or.inl ⟨rfl,rfl,nextFacts.2.2 rfl,ap _ _ rfl⟩
  · cases tag
    · intro h; cases h
    · intro _; cases whole.segment <;> assumption

#print axioms template_arm_checked
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
