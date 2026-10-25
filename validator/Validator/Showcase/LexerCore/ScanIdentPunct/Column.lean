import Validator.Showcase.LexerCore.ScanIdentPunct.Branch

/-!
[inferred] Reuse the proved diagnostic-column certificate while protecting the
loaded byte and captured begin required by the subsequent route.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain route locals through column conversion.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem column_path (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available) (initialBase : initial.base ≤ start)
    (arguments : Inputs c [("$lhs26",u64 cursor),("$rhs27",u64 current.base)])
    (carry : Inputs c [("c@1484",.bits .w8 byte),("begin@1610",u64 cursor),("end@1289",u64 finish)])
    (todo : c.todo = .stmt bodyLeftTail::rest) :
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t [("c@1484",.bits .w8 byte),("begin@1610",u64 cursor),("end@1289",u64 finish),
        ("bad_col@1360",u32 (cursor-initial.base+1))] ∧ t.todo = rest := by
  rcases inv with ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,nref,line,base,
    seen,depth,ntok,inputs,oldBad,tokPrefix,credit,room,tail⟩
  let ro := Column.keep++["c@1484","begin@1610"]
  have protects : ∀ n ∈ keep, n ∈ ro := by
    intro n hn
    simp [keep,scanReadonly] at hn
    rcases hn with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp [ro,Column.keep,scanKeep,scanReadonly]
  have avoid : Avoids ["c@1484","begin@1610"] bodyLeftTail := by
    simp [Avoids,Column.body_shape,Column.arithmetic_shape,Column.conversion_shape,Column.write_shape]
  have maxInput : a.n ≤ 16777214 := src.1.1.1
  have executed := (exec_protect ["c@1484","begin@1610"] Column.keep LaserFragment.fn_934.locals
    Symbolic.noLengths bodyLeftTail avoid (Column.inputEnv cursor current.base)).trans
      (Column.column_exec _ Column.declarations cursor current.base (by omega) (by omega))
  obtain ⟨t,path,tLive,frame,effect,agree,tTodo⟩ := pure_path a ro protects c initial start finish bodyLeftTail rest
    (Column.inputEnv cursor current.base) (Column.outputEnv cursor current.base) live (agrees_of_inputs arguments) todo executed
  have stateInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) :=
    inputs_local inputs frame effect (by
      intro nv hm
      simp [LexState.values] at hm
      rcases hm with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
        simp [ro,Column.keep,scanKeep,scanReadonly])
  have bad : Inputs t [("bad_col@1360",u32 (cursor-current.base+1))] := by
    apply inputs_of_agrees agree
    simp [Column.outputEnv,Symbolic.read_cons]
  have afterCarry := inputs_local carry frame effect (by
    intro nv hm
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl <;> simp [ro,Column.keep,scanKeep,scanReadonly])
  refine ⟨t,path,tLive,?_,?_,tTodo⟩
  · exact ⟨source_of_same_bytes src frame effect.2.1 effect.2.2.1,
      tokens_of_same_bytes tokens frame effect.2.1 effect.2.2.1,
      pool_of_same_bytes pool frame effect.2.1 effect.2.2.1,bounded,ordered,cursorBound,finishBound,nref,line,base,
      seen,depth,ntok,stateInputs,⟨cursor-current.base+1,bad,by omega,by omega⟩,
      tokenPrefix_of_same_bytes tokPrefix effect.2.1 effect.2.2.1,credit,room,tail⟩
  · intro nv hm
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl | rfl
    · exact afterCarry ("c@1484",.bits .w8 byte) (by simp)
    · exact afterCarry ("begin@1610",u64 cursor) (by simp)
    · exact afterCarry ("end@1289",u64 finish) (by simp)
    · simpa only [base] using bad ("bad_col@1360",u32 (cursor-current.base+1)) (by simp)

#print axioms column_path
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
