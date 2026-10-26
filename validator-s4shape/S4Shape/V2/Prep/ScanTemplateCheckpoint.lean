import S4Shape.V2.Prep.InvariantSites
import Validator.Showcase.LexerCore.ScanQuotedColor.TemplateArm

-- @ref LLP 0002.003#118-s4-the-route — reuse S3's actual template argument setup to construct the original scratch admission and its parent write inclusion.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {entry c : Config} {initial current : LexState}
  {start finish cursor available byte : Nat}

 theorem scan_template_checkpoint
    (pre : ScanPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (entryReady : ScanReady a entry initial start finish available)
    (entryInputs : Inputs entry (initial.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]))
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (held : Held c byte cursor finish initial.base) (inside : cursor < finish)
    (pending : c.todo = .stmt templateArm :: tail) :
    ∃ p n, Steps lexerS3 n c p ∧ p.frame = c.frame ∧ p.state.nextCell = c.state.nextCell ∧
      TemplateSiteFacts LaserFragment.fn_934 scanMutable a entry p (scanWritesFor a entry) := by
  let afterBefore : Stmt := .seq (.seq templateArg templateStatement) templateCopies
  let d0 := {c with todo := .stmt afterBefore :: .stmt templatePost :: tail}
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
  let argBase := {r with todo := .stmt templateStatement :: .stmt templateCopies :: .stmt templatePost :: tail}
  have argInputs : Inputs argBase (templateBeforeEnv current.ntok cursor finish) := by
    apply inputs_of_agrees ar
    intro nv hn
    simp only [templateBeforeEnv,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl
  obtain ⟨u,arg,fu,eu,au⟩ := read_exec (c := argBase) sr (Split.live_todo lr _) argInputs template_arg_run
  have frame : u.frame = c.frame := fu.trans fr
  have prefixRead : CoreRules.ReadEffect quoteKeep c.frame c.state u.state := er.trans (by simpa only [argBase,fr,d0] using eu)
  have cursorRead : u.frame.read u.state "i@1393" = .ok (u64 cursor) := au _ _ rfl
  have invU := invariant_of_read_cursor inv frame prefixRead (by
    intro name hn; exact List.mem_append_left _ hn) (Nat.le_refl _) inv.2.2.2.2.2.1 cursorRead
  have arguments : Inputs u [(templateSite.startArgument,u64 cursor),(templateSite.limitArgument,u64 finish),
      (templateSite.scratchArgument,u64 current.ntok)] := by
    apply inputs_of_agrees au
    intro nv hn
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl <;> rfl
  have cShape : c.todo = .stmt (.seq (.seq templateBefore afterBefore) templatePost) :: tail := by
    simpa only [template_arm_shape] using pending
  have first := source_seq_step cShape
  have second := source_seq_step (c := {c with todo := .stmt (.seq templateBefore afterBefore) :: .stmt templatePost :: tail}) rfl
  have rTodo : r.todo = .stmt afterBefore :: .stmt templatePost :: tail := by cases before.segment; assumption
  have third := source_seq_step rTodo
  have fourth := source_seq_step (c := {r with todo := .stmt (.seq templateArg templateStatement) :: .stmt templateCopies :: .stmt templatePost :: tail}) rfl
  have path := (Steps.single first).trans ((Steps.single second).trans
    (before.segment.path.trans ((Steps.single third).trans ((Steps.single fourth).trans arg.segment.path))))
  have uTodo : u.todo = .stmt templateStatement :: .stmt templateCopies :: .stmt templatePost :: tail := by cases arg.segment; assumption
  have policy := scan_source_policy pre (reached.trans path) (frame.trans same)
  refine ⟨u,_,path,frame,prefixRead.1.1,?_⟩
  exact scan_template_site_facts policy entryReady entryInputs invU inside uTodo
    (arguments (templateSite.startArgument,u64 cursor) (by simp))
    (arguments (templateSite.limitArgument,u64 finish) (by simp))
    (arguments (templateSite.scratchArgument,u64 current.ntok) (by simp))

#print axioms scan_template_checkpoint
end S4Shape.Callee
