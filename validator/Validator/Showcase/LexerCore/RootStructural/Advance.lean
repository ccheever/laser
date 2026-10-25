import Validator.Showcase.LexerCore.RootStructural.Newline

/-! [inferred] The final assignment advances the actual root state and preserves resources.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — strict physical-line progress.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def advanceKeep : List Name := keep.filter (· != "s@5117.base")
def advanceEnv (a : EntryInput) (s : LexState) (count next : Nat) : Env :=
  s.values "s@5117" ++ [("count@5214",u64 count),("n@4773",u64 a.n),
    ("tok_cap@4807",u64 a.tokenCapacity),("next@5638",u64 next),("consumed@5293",u64 a.n)]
def advancedEnv (a : EntryInput) (s : LexState) (count next : Nat) : Env :=
  [("s@5117.base",u64 next),("$assignmentRhs319",u64 next)] ++ advanceEnv a s count next

theorem advance_exec (a : EntryInput) (s : LexState) (count next : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals advanceKeep Symbolic.noLengths (advanceEnv a s count next) advance =
      .ok (advancedEnv a s count next,none) := by
  rw [advance_shape]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,advanceKeep,keep,advanceEnv,advancedEnv,LexState.values,
    LaserFragment.fn_935,paramNames,u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
    BEq.beq,instBEqWidth.beq,Width.bits]

theorem stack_mono_paid (stack : IndentStack a c base count paid) (bound : paid ≤ next) (cap : next ≤ a.n) :
    IndentStack a c base count next := by
  rcases stack with ⟨one,slots,_,initialized,zero,inc,sum,triangle⟩
  exact ⟨one,slots,cap,initialized,zero,inc,by omega,by omega⟩

theorem advance_checked (a : EntryInput) (c : Config) (s : LexState) (count next : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count next)
    (bound : next ≤ a.n) (nextRead : Inputs c [("next@5638",u64 next),("consumed@5293",u64 a.n)]) :
    ∃ t, Checked lexerS3 a advance c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Current a t {s with base := next} count ∧
      IndentStack a t a.scratch count next ∧ Inputs t [("consumed@5293",u64 a.n)] := by
  have inputs : Inputs c (advanceEnv a s count next) := current.2.2.2.2.1.join nextRead
  have subset : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ advanceKeep := by
    simp [LaserFragment.fn_935,paramNames,advanceKeep,keep]
  obtain ⟨t,h,live,effect,agree,keeps⟩ := pure_checked a advance c advanceKeep current.2.1 subset inputs (advance_exec a s count next)
  have reads : Inputs t (({s with base := next} : LexState).values "s@5117" ++
      [("count@5214",u64 count),("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)]) := by
    apply symbolic_inputs agree
    simp [advanceEnv,advancedEnv,LexState.values,Symbolic.read,Option.toExcept]
  have mem : t.state.mem = c.state.mem := funext fun x => (effect.2.2.2.2.1 x (by simp)).1
  have init : t.state.initialized = c.state.initialized := funext fun x => (effect.2.2.2.2.1 x (by simp)).2
  have bounded : ({s with base := next} : LexState).Bounded a := by
    rcases current.2.2.2.1 with ⟨tok,refs,depth,line,base,seen,first,second⟩
    exact ⟨tok,refs,depth,line,bound,seen,first,second⟩
  refine ⟨t,h,effect,?_,stack_after_attrs current.1 (effect.weaken (fun _ h => False.elim h)) stack,?_⟩
  · refine ⟨root_buffers_after current.1 effect.1 effect.2.2.2.2.2.1 h.immutable,live,
      effect.2.1.trans current.2.2.1,bounded,?_,?_,?_⟩
    · intro nv hm
      rcases List.mem_append.mp hm with hs | hs
      · exact reads nv (List.mem_append_left _ hs)
      · simp only [List.mem_cons,List.not_mem_nil,or_false] at hs
        rcases hs with rfl | rfl | rfl
        all_goals exact reads _ (by simp)
    · simpa only [TokenPrefix,Initialized,mem,init] using current.2.2.2.2.2.1
    · simpa only [RefusalPrefix,Initialized,mem,init] using current.2.2.2.2.2.2
  · intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact reads _ (by simp)

#print axioms advance_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
