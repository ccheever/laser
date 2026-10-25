import Validator.Showcase.LexerCore.ScanIdentPunct.Tests
import Validator.Showcase.LexerCore.ScanIdentPunct.Branch

/-!
[inferred] Shared local transitions for the two owned routes. Each call is the
proved frozen helper call; these wrappers add no execution assumptions.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — route-local state and helper admission.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

def carry (byte : BitVec 8) (cursor finish bad : Nat) : Env :=
  [("c@1484",.bits .w8 byte),("begin@1610",u64 cursor),("end@1289",u64 finish),("bad_col@1360",u32 bad)]
def extra : List Name := ["c@1484","begin@1610"]
def ro : List Name := scanKeep++extra

theorem carry_protected : ∀ nv ∈ carry byte cursor finish bad, nv.1 ∈ ro := by
  intro nv hm
  simp only [carry,List.mem_cons,List.not_mem_nil,or_false] at hm
  rcases hm with rfl | rfl | rfl | rfl <;> simp [ro,extra,scanKeep,scanReadonly]

theorem route_scalar (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (stmt : Stmt) (rest : List Task) (env env' : Env)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad)) (inputs : Inputs c env)
    (todo : c.todo = .stmt stmt::rest) (avoid : Avoids extra stmt)
    (executed : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (carry byte cursor finish bad) ∧ Symbolic.Agrees t.frame t.state env' ∧ t.todo = rest := by
  have h := (exec_protect extra scanKeep LaserFragment.fn_934.locals Symbolic.noLengths stmt avoid env).trans executed
  obtain ⟨t,path,tLive,frame,effect,agree,tTodo⟩ := pure_path a ro (protects_extra _) c initial start finish stmt rest
    env env' live (agrees_of_inputs inputs) todo h
  exact ⟨t,path,tLive,invariant_local inv frame effect,inputs_local carried frame effect carry_protected,agree,tTodo⟩

theorem route_select (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (prep : Stmt) (cond : Expr)
    (yes no : Stmt) (flag : Bool) (rest : List Task) (env env' : Env)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad)) (inputs : Inputs c env)
    (todo : c.todo = .stmt (.ite prep cond yes no)::rest) (avoid : Avoids extra prep)
    (executed : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths env prep = .ok (env',none))
    (test : Symbolic.eval env' Symbolic.noLengths cond = .ok (.bool flag)) :
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (carry byte cursor finish bad) ∧ Symbolic.Agrees t.frame t.state env' ∧
      t.todo = .stmt (if flag then yes else no)::rest := by
  have h := (exec_protect extra scanKeep LaserFragment.fn_934.locals Symbolic.noLengths prep avoid env).trans executed
  obtain ⟨t,path,tLive,frame,effect,agree,tTodo⟩ := select_path a ro (protects_extra _) c initial start finish prep cond yes no
    flag rest env env' live (agrees_of_inputs inputs) todo h test
  exact ⟨t,path,tLive,invariant_local inv frame effect,inputs_local carried frame effect carry_protected,agree,tTodo⟩

theorem endpoint_path (a : EntryInput) (helpers : HelperSummaries a) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (which : EndpointHelper) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad))
    (args : Inputs c [((endpointSite which).firstArgument,u64 cursor),((endpointSite which).lastArgument,u64 finish)])
    (todo : c.todo = .stmt (endpointStatement which)::rest) :
    ∃ t result, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Inputs t (carry byte cursor finish bad) ∧
      t.frame.read t.state (endpointSite which).destination = .ok (u64 result) ∧
      EndpointGuarantee which a c.state.mem cursor finish result ∧
      (∀ name, name ≠ (endpointSite which).destination → t.frame.read t.state name = c.frame.read c.state name) ∧ t.todo = rest := by
  have cursorBound : cursor ≤ finish := inv.2.2.2.2.2.1
  have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
  obtain ⟨t,result,checked,tLive,tInv,effect,resultRead,guarantee,reads⟩ := endpoint_preserves_scan a helpers
    { c with todo := rest } initial current start finish cursor available which cursor finish
      (Split.live_todo live _) inv args cursorBound finishBound
  have path := checked_path a c t initial start finish (endpointStatement which) rest todo checked effect
  have tCarry : Inputs t (carry byte cursor finish bad) := by
    apply carried.congr effect.1
    intro name value hm
    apply reads name
    cases which <;> simp [carry,endpointSite] at hm ⊢ <;>
      rcases hm with ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ <;> decide
  have tTodo : t.todo = rest := by cases checked.segment <;> assumption
  exact ⟨t,result,path,tLive,tInv,tCarry,resultRead,guarantee,reads,tTodo⟩
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
