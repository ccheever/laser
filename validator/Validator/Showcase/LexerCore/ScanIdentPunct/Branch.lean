import Validator.Showcase.LexerCore.ScanIdentPunct.Focus

/-!
[inferred] Select a branch only after its actual scalar preparation and test.
The post retains exact tasks and protected local reads for the next call site.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — explicit frozen branch transitions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

theorem ite_path (a : EntryInput) (c : Config) (initial : LexState) (start finish : Nat)
    (prep : Stmt) (cond : Expr) (yes no : Stmt) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (todo : c.todo = .stmt (.ite prep cond yes no)::rest) :
    Path a initial start finish c { c with todo := .stmt prep::.branch cond yes no::rest } := by
  apply Split.Path.todoStep a live
  simp only [step,perform,todo,performStmt]
  rfl

theorem branch_path (a : EntryInput) (c : Config) (initial : LexState) (start finish : Nat)
    (cond : Expr) (yes no : Stmt) (flag : Bool) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (todo : c.todo = .branch cond yes no::rest)
    (test : evalBool c.frame c.state cond = .ok flag) :
    Path a initial start finish c { c with todo := .stmt (if flag then yes else no)::rest } := by
  apply Split.Path.todoStep a live
  simp only [step,perform,todo,test]
  rfl

theorem select_path (a : EntryInput) (readonly : List Name)
    (protects : ∀ n ∈ keep, n ∈ readonly) (c : Config) (initial : LexState) (start finish : Nat)
    (prep : Stmt) (cond : Expr) (yes no : Stmt) (flag : Bool) (rest : List Task) (env env' : Env)
    (live : LiveFrame LaserFragment.fn_934 c) (agree : Symbolic.Agrees c.frame c.state env)
    (todo : c.todo = .stmt (.ite prep cond yes no)::rest)
    (executed : Symbolic.exec LaserFragment.fn_934.locals readonly Symbolic.noLengths env prep = .ok (env',none))
    (test : Symbolic.eval env' Symbolic.noLengths cond = .ok (.bool flag)) :
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      t.frame = c.frame ∧ LocalEffect c.frame readonly c.state t.state ∧
      Symbolic.Agrees t.frame t.state env' ∧ t.todo = .stmt (if flag then yes else no)::rest := by
  have admin := ite_path a c initial start finish prep cond yes no rest live todo
  let d := { c with todo := .stmt prep::.branch cond yes no::rest }
  obtain ⟨m,path,mLive,frame,effect,mAgree,mTodo⟩ := pure_path a readonly protects d initial start finish
    prep (.branch cond yes no::rest) env env' (Split.live_todo live _) agree rfl executed
  have actual : evalBool m.frame m.state cond = .ok flag := by
    unfold evalBool
    rw [Symbolic.eval_sound mAgree (Symbolic.noLengths_sound m.frame m.state) cond (.bool flag) test]
    rfl
  have branch := branch_path a m initial start finish cond yes no flag rest mLive mTodo actual
  exact ⟨_,admin.trans (path.trans branch),Split.live_todo mLive _,frame,effect,mAgree,rfl⟩

theorem protects_scan : ∀ n ∈ keep, n ∈ scanKeep := by
  intro n hn
  exact List.mem_append_left _ (List.mem_filter.mp hn).1

theorem protects_extra (extra : List Name) : ∀ n ∈ keep, n ∈ scanKeep++extra := by
  intro n hn
  exact List.mem_append_left _ (protects_scan n hn)

theorem invariant_local {start : Nat} (inv : ScanInvariant a c initial current start finish cursor available)
    (frame : t.frame = c.frame) (effect : LocalEffect c.frame (scanKeep++extra) c.state t.state) :
    ScanInvariant a t initial current start finish cursor available :=
  invariant_of_local inv frame (effect.restrict (by intro n hn; exact List.mem_append_left _ hn))

theorem inputs_local (inputs : Inputs c xs) (frame : t.frame = c.frame)
    (effect : LocalEffect c.frame readonly c.state t.state)
    (protectNames : ∀ nv ∈ xs, nv.1 ∈ readonly) : Inputs t xs := by
  apply inputs.congr frame
  intro n v hn
  rw [frame]
  exact effect.2.2.2.2.2 n (protectNames (n,v) hn)

theorem checked_path (a : EntryInput) (c t : Config) (initial : LexState) (start finish : Nat)
    (stmt : Stmt) (rest : List Task) (todo : c.todo = .stmt stmt::rest)
    (checked : Checked lexerS3 a stmt { c with todo := rest } .normal [] t)
    (effect : Effect LaserFragment.fn_934 c t (fun _ => False)) : Path a initial start finish c t := by
  refine ⟨checked.count,?_,?_,checked.immutable,
    (effect.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp)⟩
  · have h := checked.segment.path
    change Steps lexerS3 checked.count { c with todo := .stmt stmt::rest } t at h
    rwa [Split.restore_todo todo] at h
  · have h := checked.safe
    change AccessSafe lexerS3 a checked.count { c with todo := .stmt stmt::rest } at h
    rwa [Split.restore_todo todo] at h

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
