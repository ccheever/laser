import Validator.Showcase.LexerCore.ScanIdentPunct.Route

/-!
[inferred] Preserve already-copied call arguments while later arguments execute.
Every extra protected read is checked against the scalar assignment tree.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — left-to-right argument setup without lost locals.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

def argsExtra (xs : Env) : List Name := extra++xs.map Prod.fst
def argsRO (xs : Env) : List Name := scanKeep++argsExtra xs

theorem args_protected : ∀ nv ∈ carry byte cursor finish bad ++ xs, nv.1 ∈ argsRO xs := by
  intro nv hm
  rcases List.mem_append.mp hm with hc | hx
  · have h := carry_protected nv hc
    exact (List.mem_append.mp h).elim (List.mem_append_left _) (fun he => List.mem_append_right _ (List.mem_append_left _ he))
  · exact List.mem_append_right _ (List.mem_append_right _ (List.mem_map_of_mem hx))

theorem scalar_carried (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (xs : Env) (stmt : Stmt) (rest : List Task) (env env' : Env)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad ++ xs)) (inputs : Inputs c env)
    (todo : c.todo = .stmt stmt::rest) (avoid : Avoids (argsExtra xs) stmt)
    (executed : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (carry byte cursor finish bad ++ xs) ∧ Symbolic.Agrees t.frame t.state env' ∧ t.todo = rest := by
  have h := (exec_protect (argsExtra xs) scanKeep LaserFragment.fn_934.locals Symbolic.noLengths stmt avoid env).trans executed
  obtain ⟨t,path,tLive,frame,effect,agree,tTodo⟩ := pure_path a (argsRO xs) (protects_extra _) c initial start finish stmt rest
    env env' live (agrees_of_inputs inputs) todo h
  exact ⟨t,path,tLive,invariant_local inv frame effect,inputs_local carried frame effect args_protected,agree,tTodo⟩

theorem select_carried (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (xs : Env) (prep : Stmt) (cond : Expr)
    (yes no : Stmt) (flag : Bool) (rest : List Task) (env env' : Env)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad ++ xs)) (inputs : Inputs c env)
    (todo : c.todo = .stmt (.ite prep cond yes no)::rest) (avoid : Avoids (argsExtra xs) prep)
    (executed : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths env prep = .ok (env',none))
    (test : Symbolic.eval env' Symbolic.noLengths cond = .ok (.bool flag)) :
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (carry byte cursor finish bad ++ xs) ∧ Symbolic.Agrees t.frame t.state env' ∧
      t.todo = .stmt (if flag then yes else no)::rest := by
  have h := (exec_protect (argsExtra xs) scanKeep LaserFragment.fn_934.locals Symbolic.noLengths prep avoid env).trans executed
  obtain ⟨t,path,tLive,frame,effect,agree,tTodo⟩ := select_path a (argsRO xs) (protects_extra _) c initial start finish prep cond yes no
    flag rest env env' live (agrees_of_inputs inputs) todo h test
  exact ⟨t,path,tLive,invariant_local inv frame effect,inputs_local carried frame effect args_protected,agree,tTodo⟩
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
