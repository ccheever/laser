import Validator.Showcase.LexerCore.ColumnConversion
import Validator.Showcase.LexerCore.MutableEffect

/-!
[inferred] The complete common diagnostic-column prefix preserves the scan
invariant and updates only bad_col among the parameters. Its range and unwrap
guards follow from source length, without a new contract premise.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialize each failing token's diagnostic column.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan.Column
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

 theorem checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (initialBase : initial.base ≤ start)
    (arguments : Inputs c [("$lhs26",u64 cursor),("$rhs27",u64 current.base)]) :
    ∃ t, Checked lexerS3 a bodyLeftTail c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ["bad_col@1360"] ∧
      Inputs t [("bad_col@1360",u32 (cursor-current.base+1))] := by
  rcases inv with ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,nref,line,base,
    seen,depth,ntok,inputs,oldBad,tokPrefix,credit,room,tail⟩
  have executed := column_exec LaserFragment.fn_934.locals declarations cursor current.base (by omega)
    (show cursor ≤ 16777214 from by have maxInput : a.n ≤ 16777214 := src.1.1.1; omega)
  obtain ⟨t,path,frame,localEffect,agree⟩ := Symbolic.exec_sound lexerS3 a bodyLeftTail c live.shape live.distinct
    (agrees_of_inputs arguments) (Symbolic.noLengths_sound c.frame c.state) executed
  have callers : t.callers = c.callers := by cases path.segment <;> assumption
  have afterLive := live.local frame callers localEffect
  have afterInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) := by
    intro nv member
    have keepName : nv.1 ∈ keep := by
      simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with member | member
      · rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [keep,scanKeep,scanReadonly]
      · rcases member with rfl; simp [keep,scanKeep,scanReadonly]
    rw [frame,localEffect.2.2.2.2.2 nv.1 keepName]
    exact inputs nv member
  have afterBad : Inputs t [("bad_col@1360",u32 (cursor-current.base+1))] := by
    apply inputs_of_agrees agree
    simp [outputEnv,Symbolic.read,Option.toExcept]
  have effect : Effect LaserFragment.fn_934 c t (fun _ => False) ["bad_col@1360"] :=
    effect_of_local_except live frame callers localEffect (by
      intro name param notMutable
      rw [scan_readonly] at param
      apply List.mem_filter.mpr
      refine ⟨List.mem_append_left _ param,?_⟩
      simpa using notMutable)
  refine ⟨t,path,afterLive,?_,effect,afterBad⟩
  exact ⟨source_of_same_bytes src frame localEffect.2.1 localEffect.2.2.1,
    tokens_of_same_bytes tokens frame localEffect.2.1 localEffect.2.2.1,
    pool_of_same_bytes pool frame localEffect.2.1 localEffect.2.2.1,bounded,ordered,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,afterInputs,
    ⟨cursor-current.base+1,afterBad,by omega,by omega⟩,
    tokenPrefix_of_same_bytes tokPrefix localEffect.2.1 localEffect.2.2.1,credit,room,tail⟩

#print axioms checked
end Validator.Showcase.FragmentV1.Lexer.Scan.Column
