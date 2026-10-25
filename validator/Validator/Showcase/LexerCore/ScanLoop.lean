import Validator.Showcase.LexerCore.ScanWhitespace
import Validator.Showcase.LexerCore.Rules.Loops

/-!
[inferred] Exact outer-loop admission: check written invariants, execute the
condition preparation, and check ranks only on a true condition.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — real loop-administration timing.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem prepare_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_934.locals)
    (distinct : CellDistinct c.frame)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)]) :
    ∃ t, Checked lexerS3 a prep c .normal [] t ∧ t.frame = c.frame ∧
      LocalEffect c.frame scanReadonly c.state t.state ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t [("end@1289",u64 finish)] ∧
      evalBool t.frame t.state condition = .ok (decide (cursor < finish)) := by
  rcases inv with ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,inputs,⟨badCol,badRead,badLower,badUpper⟩,
    tokPrefix,credit,room,tail⟩
  let env := scanEnv current cursor finish badCol
  let env' := ("$rhs2",u64 finish)::("$lhs1",u64 cursor)::env
  have envInputs : Inputs c env := by
    intro nv hm
    simp only [env,scanEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with hs | rfl | rfl | rfl
    · exact inputs nv (List.mem_append_left _ hs)
    · exact inputs _ (by simp)
    · exact endRead _ (by simp)
    · exact badRead _ (by simp)
  have executed : Symbolic.exec LaserFragment.fn_934.locals scanReadonly
      (sourceLengths a) env prep = .ok (env',none) := by
    rw [prep_shape]
    simp [Symbolic.exec,Symbolic.eval,Symbolic.read,env,env',scanEnv,LexState.values,
      LaserFragment.fn_934,scanReadonly,u64,Ty.accepts,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.exec_sound lexerS3 a prep c shape distinct
    (agrees_of_inputs envInputs) (source_lengths src) executed
  have reads : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) := by
    apply inputs_of_agrees agree
    simp [env',env,scanEnv,LexState.values,Symbolic.read,Option.toExcept]
  have bad : Inputs t [("bad_col@1360",u32 badCol)] := by
    apply inputs_of_agrees agree
    simp [env',env,scanEnv,LexState.values,Symbolic.read,Option.toExcept]
  have ending : Inputs t [("end@1289",u64 finish)] := by
    apply inputs_of_agrees agree
    simp [env',env,scanEnv,LexState.values,Symbolic.read,Option.toExcept]
  have afterInv : ScanInvariant a t initial current start finish cursor available :=
    ⟨source_of_same_bytes src frame effect.2.1 effect.2.2.1,
      tokens_of_same_bytes tokens frame effect.2.1 effect.2.2.1,
      pool_of_same_bytes pool frame effect.2.1 effect.2.2.1,
      bounded,ordered,cursorBound,finishBound,nref,line,base,seen,depth,ntok,
      reads,⟨badCol,bad,badLower,badUpper⟩,
      tokenPrefix_of_same_bytes tokPrefix effect.2.1 effect.2.2.1,credit,room,tail⟩
  refine ⟨t,checked,frame,effect,afterInv,ending,?_⟩
  have hn : a.n ≤ 16777214 := src.1.1.1
  have evaluated : Symbolic.eval env' (sourceLengths a) condition =
      .ok (.bool (decide (cursor < finish))) := by
    simp (disch := omega) [condition_shape,Symbolic.eval,Symbolic.read,List.find?,env',env,scanEnv,
      LexState.values,u64,unsigned_lt,Width.bits,Nat.mod_eq_of_lt,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  unfold evalBool
  rw [eval_sound agree (source_lengths afterInv.1) _ _ evaluated]
  rfl

 theorem loop_admission (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (previous : Option (List Nat))
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_934.locals)
    (distinct : CellDistinct c.frame)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)])
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ finish-cursor < old) :
    ∃ t, ReadPath lexerS3 a scanReadonly
      { c with todo := .loopHead prep condition annotation body previous :: c.todo } t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t [("end@1289",u64 finish)] ∧
      t.todo = (if cursor < finish then
        .stmt body :: .loopNext prep condition annotation body [finish-cursor] :: c.todo
        else c.todo) := by
  have src := inv.1
  have ordered : cursor ≤ finish := inv.2.2.2.2.2.1
  have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
  have cursorRead : Inputs c [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
    intro nv hm
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
    · exact endRead _ (by simp)
  let ready := { c with todo := .loopTest prep condition annotation body previous :: c.todo }
  have headerStep := step_loopHead lexerS3 c (prep := prep) (cond := condition)
    (body := body) (previous := previous) (invariant_checks src cursor finish ordered finishBound cursorRead)
  have first := ReadPath.todoStep lexerS3 a scanReadonly
    { c with todo := .loopHead prep condition annotation body previous :: c.todo } headerStep
  obtain ⟨middle,checked,frame,effect,middleInv,middleEnd,test⟩ :=
    prepare_checked a ready initial current start finish cursor available shape distinct inv endRead
  have second := checked.readPath frame (ReadEffect.localUpdate effect)
  have rest : middle.todo = .loopTest prep condition annotation body previous :: c.todo := by
    cases checked.segment with | normal path rest scope => exact rest
  have joined := first.trans second
  have currentReads : Inputs middle [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
    intro nv hm
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact middleInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
    · exact middleEnd _ (by simp)
  by_cases inside : cursor < finish
  · have trueTest : evalBool middle.frame middle.state condition = .ok true := by simpa [inside] using test
    have hn : a.n ≤ 16777214 := src.1.1.1
    have enter := step_loopTest_true (prep := prep) (body := body) (previous := previous) lexerS3 { middle with todo := c.todo } (finish-cursor)
      trueTest (by rfl) (rank_checks middleInv.1 cursor finish ordered finishBound currentReads)
      (by rfl) (rank_sign middle) (rank_value middleInv.1 cursor finish ordered finishBound currentReads)
      (by omega) decrease
    have enter' : step lexerS3 middle = .next
        { middle with todo := .stmt body :: .loopNext prep condition annotation body [finish-cursor] :: c.todo } := by
      simpa only [←rest] using enter
    exact ⟨_,joined.trans (ReadPath.todoStep lexerS3 a scanReadonly middle enter'),
      middleInv,middleEnd,by simp [inside]⟩
  · have falseTest : evalBool middle.frame middle.state condition = .ok false := by simpa [inside] using test
    have leave := step_loopTest_false (prep := prep) (body := body) (ann := annotation) (previous := previous) lexerS3 { middle with todo := c.todo } falseTest
    have leave' : step lexerS3 middle = .next { middle with todo := c.todo } := by
      simpa only [←rest] using leave
    exact ⟨_,joined.trans (ReadPath.todoStep lexerS3 a scanReadonly middle leave'),
      middleInv,middleEnd,by simp [inside]⟩

#print axioms prepare_checked
#print axioms loop_admission
end Validator.Showcase.FragmentV1.Lexer.Scan
