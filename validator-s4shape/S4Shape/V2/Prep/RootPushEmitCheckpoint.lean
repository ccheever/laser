import S4Shape.V2.Prep.RootEmitCurrent
import S4Shape.V2.Prep.SourceSyntax
import Validator.Showcase.LexerCore.RootIndentScan.PushStep

-- @ref LLP 0002.003#118-s4-the-route — retain the real pushed-Level stores and count update before constructing the original indentation emit admission.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 65536
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {entry c : Config} {l : Line} {s : LexState}
  {count savedDepth top : Nat}

 theorem root_push_emit_checkpoint
    (pre : RootPre a entry)
    (reached : Steps lexerS3 steps {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (ctx : LineContext a c l s count savedDepth)
    (stack : IndentStack a c a.scratch count s.base)
    (ledger : Ledger a s count)
    (larger : levelIndent c a.scratch (count-1) < l.pos-s.base)
    (agree : CoreRules.Symbolic.Agrees c.frame c.state (pushAdmittedEnv s count (l.pos-s.base) top l.finish l.pos))
    (todo : c.todo = .stmt pushBranch :: afterIndentTasks suffix) :
    ∃ p n, Steps lexerS3 n c p ∧ p.frame = c.frame ∧ p.state.nextCell = c.state.nextCell ∧
      EmitSiteFacts .root a entry p (rootWrites a) := by
  have maxInput : a.n ≤ 16777214 := ctx.current.1.1.1.1
  have posBound : l.pos ≤ a.n := by
    have := ctx.facts.2.2.2.1
    have := ctx.facts.2.2.2.2.1
    have := ctx.facts.2.2.2.2.2.1
    omega
  have basePos : s.base ≤ l.pos := by rw [ctx.base]; exact ctx.facts.2.2.1
  have inside := push_slot_bound a c a.scratch count s.base l.pos stack maxInput basePos posBound larger
  obtain ⟨stored,storePrefix,storeTodo,storeRel,storeAgree⟩ := focus_stores_prefix a c emitRoute pushBranch
    (afterIndentTasks suffix) ctx.current.2.1 ctx.current.1 todo agree
    (push_stores_exec a c.state s count (l.pos-s.base) top l.finish l.pos (afterIndentTasks suffix) inside)
  have effect := store_effect a c stored _ ctx.current.2.1 storePrefix.callers storeRel
    (by simp [LaserFragment.fn_935,paramNames,pushProtected,admitProtected,tabProtected])
    (push_model_bytes a c.state count (l.pos-s.base) (levels_region_properties ctx.current.1).1 inside)
  have path := storePrefix.path (effect.weaken (level_range_root a count inside))
  have storeInputs : Inputs stored (s.values "s@5117" ++ [("count@5214",u64 (count+1))]) := by
    apply inputs_of_agrees storeAgree
    simp [pushStoredEnv,pushAdmittedEnv,equalEnv,nestedEnv,LexState.values,CoreRules.Symbolic.read,Option.toExcept]
  have afterCtx := ctx.level_move path effect (level_range_contains inside) storeInputs
    (carry_store_relation storeRel (by simp [carryNames,pushProtected,admitProtected,tabProtected]))
  have arguments : Inputs stored [("$callArgument196",u32 7),("$callArgument197",u64 s.base),
      ("$callArgument198",u64 s.base),("$callArgument199",u64 1)] := by
    apply inputs_of_agrees storeAgree
    simp [pushStoredEnv,CoreRules.Symbolic.read,Option.toExcept]
  have credit : Credit a s.ntok 1 := by
    have paid := ledger.1.2.1
    exact ⟨by have := ctx.current.2.2.2.1.2.2.2.2.1; omega,ledger.1.2.2.2.2⟩
  have pending : stored.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local "$callArgument196"),
      .value (.local "$callArgument197"),.value (.local "$callArgument198"),.value (.local "$callArgument199"),
      .inout (LexState.names "s@5117")] ⟨"lexer.lsr",257,9,[]⟩) :: afterIndentTasks suffix := by
    simpa only [push_call_shape] using storeTodo
  have policy := root_source_policy pre (reached.trans path.steps) (effect.1.trans same)
  refine ⟨stored,_,path.steps,effect.1,storeRel.2.1.1,?_⟩
  exact root_emit_facts_from_current policy afterCtx.current credit (by decide) (Nat.le_refl _)
    ctx.current.2.2.2.1.2.2.2.2.1 (by omega) (by simp) (fun _ => Nat.le_refl _) arguments pending

#print axioms root_push_emit_checkpoint
end S4Shape.Callee
