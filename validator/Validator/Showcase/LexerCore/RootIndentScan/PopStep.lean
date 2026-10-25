import Validator.Showcase.LexerCore.RootIndentScan.PopSyntax
import Validator.Showcase.LexerCore.RootIndentScan.ReadPrefix
import Validator.Showcase.LexerCore.RootIndentScan.StackArithmetic

/-!
[inferred] One real dedent-loop body performs its checked attribute load,
decrements count, increments popped, and preserves every initialized byte.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — finite safe dedent iteration without emission assumptions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

 theorem pop_iteration (a : EntryInput) (c : Config) (rest : List Task) (count popped paid : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (stack : IndentStack a c a.scratch count paid)
    (todo : c.todo = .stmt popBody :: rest) (inputs : Inputs c (popEnv count popped))
    (nonroot : 2 ≤ count) (poppedBound : popped ≤ 5793) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      ReadEffect popProtected c.frame c.state t.state ∧
      Inputs t [("count@5214",u64 (count-1)),("popped@7117",u64 (popped+1)),
        ("only_attributes@7150",.bool (levelAttribute a c (count-1)))] ∧
      IndentStack a t a.scratch (count-1) paid := by
  have protectedNames : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ popProtected := by
    simp [LaserFragment.fn_935,paramNames,popProtected,tabProtected]
  obtain ⟨t,path,afterTodo,frame,callers,effect,agree⟩ := read_path a c popBody rest live todo
    (agrees_of_inputs inputs) protectedNames (level_lengths_sound buffers)
    (top_attribute_fetch_sound a c count paid buffers stack)
    (pop_body_exec count popped (levelAttribute a c (count-1)) nonroot stack.2.1 poppedBound)
  have updated : Inputs t [("count@5214",u64 (count-1)),("popped@7117",u64 (popped+1)),
      ("only_attributes@7150",.bool (levelAttribute a c (count-1)))] := by
    apply inputs_of_agrees agree
    simp [popAfterEnv,Symbolic.read,Option.toExcept]
  have truncated := stack_pop stack (show 1 ≤ count-1 from by omega) (show count-1 ≤ count from by omega)
    (Nat.le_refl paid) stack.2.2.1
  have memory : t.state.mem = c.state.mem := effect.1.2.1
  have initialized : t.state.initialized = c.state.initialized := effect.1.2.2.1
  have levels : levelIndent t a.scratch = levelIndent c a.scratch := by
    funext i; simp only [levelIndent,memory]
  refine ⟨t,path,afterTodo,frame,callers,effect,updated,?_⟩
  simpa only [IndentStack,levels,LevelPrefix,Initialized,levelIndent,memory,initialized] using truncated

#print axioms pop_iteration
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
