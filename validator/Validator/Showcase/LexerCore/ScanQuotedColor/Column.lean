import Validator.Showcase.LexerCore.ScanQuotedColor.Protect
import Validator.Showcase.LexerCore.ColumnConversion
import Validator.Showcase.LexerCore.MutableEffect

/-!
[inferred] The complete common diagnostic-column prefix preserves the scan
invariant and updates only bad_col among the parameters. Its range and unwrap
guards follow from source length, without a new contract premise.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialize each failing token's diagnostic column.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def columnKeep : List Name := Column.keep ++ ["c@1484","begin@1610"]

 theorem column_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (initialBase : initial.base ≤ start)
    (arguments : Inputs c [("$lhs26",u64 cursor),("$rhs27",u64 current.base)])
    (held : Inputs c [("c@1484",u8 byte),("begin@1610",u64 cursor)]) :
    ∃ t, Checked lexerS3 a bodyLeftTail c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ["bad_col@1360"] ∧
      Inputs t [("bad_col@1360",u32 (cursor-current.base+1))] ∧
      Inputs t [("c@1484",u8 byte),("begin@1610",u64 cursor)] := by
  rcases inv with ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,nref,line,base,
    seen,depth,ntok,inputs,oldBad,tokPrefix,credit,room,tail⟩
  have baseRun := Column.column_exec LaserFragment.fn_934.locals Column.declarations cursor current.base (by omega)
    (show cursor ≤ 16777214 from by have maxInput : a.n ≤ 16777214 := src.1.1.1; omega)
  have executed : Symbolic.exec LaserFragment.fn_934.locals columnKeep Symbolic.noLengths
      (Column.inputEnv cursor current.base) bodyLeftTail = .ok (Column.outputEnv cursor current.base,none) :=
    (exec_protect (extra := ["c@1484","begin@1610"]) (by decide)).trans baseRun
  obtain ⟨t,path,frame,localEffect,agree⟩ := Symbolic.exec_sound lexerS3 a bodyLeftTail c live.shape live.distinct
    (agrees_of_inputs arguments) (Symbolic.noLengths_sound c.frame c.state) executed
  have callers : t.callers = c.callers := by cases path.segment <;> assumption
  have afterLive := live.local frame callers localEffect
  have afterInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) := by
    intro nv member
    have keepName : nv.1 ∈ columnKeep := by
      simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with member | member
      · rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [columnKeep,Column.keep,scanKeep,scanReadonly]
      · rcases member with rfl; simp [columnKeep,Column.keep,scanKeep,scanReadonly]
    rw [frame,localEffect.2.2.2.2.2 nv.1 keepName]
    exact inputs nv member
  have afterBad : Inputs t [("bad_col@1360",u32 (cursor-current.base+1))] := by
    apply inputs_of_agrees agree
    simp [Column.outputEnv,Symbolic.read,Option.toExcept]
  have effect : Effect LaserFragment.fn_934 c t (fun _ => False) ["bad_col@1360"] :=
    effect_of_local_except live frame callers localEffect (by
      intro name param notMutable
      rw [scan_readonly] at param
      apply List.mem_append_left
      apply List.mem_filter.mpr
      refine ⟨List.mem_append_left _ param,?_⟩
      simpa using notMutable)
  have heldAfter : Inputs t [("c@1484",u8 byte),("begin@1610",u64 cursor)] := by
    intro nv hn
    rw [frame,localEffect.2.2.2.2.2 nv.1 (by
      simp only [List.mem_cons,List.mem_nil_iff,or_false] at hn
      rcases hn with rfl | rfl <;> simp [columnKeep])]
    exact held nv hn
  refine ⟨t,path,afterLive,?_,effect,afterBad,heldAfter⟩
  exact ⟨source_of_same_bytes src frame localEffect.2.1 localEffect.2.2.1,
    tokens_of_same_bytes tokens frame localEffect.2.1 localEffect.2.2.1,
    pool_of_same_bytes pool frame localEffect.2.1 localEffect.2.2.1,bounded,ordered,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,afterInputs,
    ⟨cursor-current.base+1,afterBad,by omega,by omega⟩,
    tokenPrefix_of_same_bytes tokPrefix localEffect.2.1 localEffect.2.2.1,credit,room,tail⟩

#print axioms column_checked
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
