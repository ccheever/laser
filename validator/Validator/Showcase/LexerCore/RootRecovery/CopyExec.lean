import Validator.Showcase.LexerCore.RootRecovery.CopyFacts
import Validator.Showcase.LexerCore.RootRecovery.Declarations

/-!
[inferred] Small symbolic certificates execute the unchanged recovery range
body. Every load is backed by initialized saved fields and every store by the
record lookup proof; the increment uses the shared size-arithmetic rule.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked restoration iterations.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def commonEnv (a : EntryInput) (s : LexState) (count savedCount savedDepth next refusal badCol : Nat) : Env :=
  s.values "s@5117" ++ [("count@5214",u64 count),("n@4773",u64 a.n),
    ("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n),
    ("saved_count@6571",u64 savedCount),("saved_depth@6599",u64 savedDepth),
    ("next@5638",u64 next),("refusal@6753",u32 refusal),("bad_col@6782",u32 badCol)]

def loopEnv (a : EntryInput) (s : LexState) (count savedDepth next refusal badCol i : Nat) : Env :=
  [("$rangeCursor274",u64 i),("$rangeStart272",u64 0),("$rangeEnd273",u64 count)] ++
    commonEnv a s count count savedDepth next refusal badCol

def lengths (name : Name) : EvalM Value :=
  if name = "levels" ∨ name = "saved" then .ok (u64 5793)
  else if name = "refs" then .ok (u64 20) else .error "not recovery descriptor"

theorem lengths_sound (buffers : RootBuffers a c) (name : Name) :
    Sound (lengths name) (FragmentV1.eval c.frame c.state (.len name)) := by
  intro value run
  unfold lengths at run
  split at run
  next good =>
    rcases good with rfl | rfl <;> cases run <;>
      unfold FragmentV1.eval Frame.buffer <;> rw [buffers.2] <;> rfl
  next other =>
    split at run
    next eq => subst name; cases run; unfold FragmentV1.eval Frame.buffer; rw [buffers.2]; rfl
    next bad => contradiction

def copyTail : Stmt := right copyBody
theorem copy_shape : copyBody = .seq copyIndent copyTail := rfl

theorem indent_shape : copyIndent = (.seq (.seq (.seq (.assign "$index275" (.local "j@8094"))
 (.guard (.binary .lt .unsigned (.local "$index275") (.len "levels")) ⟨"lexer.lsr", 292, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.checkAccess "levels" (.local "$index275") ["indent"] true (.guard ⟨"lexer.lsr", 292, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.assign "$index276" (.local "j@8094"))))
 (.seq (.seq (.guard (.binary .lt .unsigned (.local "$index276") (.len "saved")) ⟨"lexer.lsr", 292, 28, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField277" "saved" (.local "$index276") "indent" (.guard ⟨"lexer.lsr", 292, 28, []⟩ "E_INDEX_OUT_OF_RANGE")))
 (.seq (.assign "$assignmentRhs278" (.local "$loadField277"))
 (.store "levels" (.local "$index275") "indent" (.local "$assignmentRhs278") (.guard ⟨"lexer.lsr", 292, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))))) := rfl

theorem attribute_shape : copyTail =  (.seq (.seq (.seq (.assign "$index279" (.local "j@8094"))
 (.guard (.binary .lt .unsigned (.local "$index279") (.len "levels")) ⟨"lexer.lsr", 293, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.checkAccess "levels" (.local "$index279") ["attributes"] true (.guard ⟨"lexer.lsr", 293, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.assign "$index280" (.local "j@8094"))))
 (.seq (.seq (.guard (.binary .lt .unsigned (.local "$index280") (.len "saved")) ⟨"lexer.lsr", 293, 32, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField281" "saved" (.local "$index280") "attributes" (.guard ⟨"lexer.lsr", 293, 32, []⟩ "E_INDEX_OUT_OF_RANGE")))
 (.seq (.assign "$assignmentRhs282" (.local "$loadField281"))
 (.seq (.store "levels" (.local "$index279") "attributes" (.local "$assignmentRhs282") (.guard ⟨"lexer.lsr", 293, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.guard (.safe .add .unsigned (.local "$rangeCursor274") (.lit (.bits .w64 1)) (0) (9007199254740991)) ⟨"lexer.lsr", 291, 7, []⟩ "E_OVERFLOW")
 (.assign "$rangeCursor274" (.binary .add .unsigned (.local "$rangeCursor274") (.lit (.bits .w64 1))))))))) := rfl

theorem read_cons (env : Env) (n m : Name) (v : Value) :
    Symbolic.read ((n,v)::env) m = if n = m then .ok v else Symbolic.read env m := by
  by_cases eq : n = m
  · subst m; simp [Symbolic.read,Option.toExcept]
  · have ne : (n == m) = false := by simpa using eq
    simp [Symbolic.read,List.find?,eq,ne,Option.toExcept]

def indentValue (a : EntryInput) (st : State) (i : Nat) : Value :=
  indentField.ty.read st.mem (address a .saved i 0)
def indentEnv (a : EntryInput) (st : State) (i : Nat) (env : Env) : Env :=
  [("$assignmentRhs278",indentValue a st i),("$loadField277",indentValue a st i),
   ("$index276",u64 i),("$index275",u64 i)] ++ env

def attributeValue (a : EntryInput) (st : State) (i : Nat) : Value :=
  attributeField.ty.read (copyWriteIndent a st i).mem (address a .saved i 8)
def attributeEnv (a : EntryInput) (st : State) (i : Nat) (env : Env) : Env :=
  [("$rangeCursor274",u64 (i+1)),("$assignmentRhs282",attributeValue a st i),
    ("$loadField281",attributeValue a st i),("$index280",u64 i),("$index279",u64 i)] ++ env

theorem indent_exec (a : EntryInput) (st : State) (i : Nat) (env : Env)
    (index : i < 5793) (jRead : Symbolic.read env "j@8094" = .ok (u64 i))
    (initialized : initializedRange st (address a .saved i 0) 8 = true) :
    execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals protectedNames lengths)
      LaserFragment.fn_935.locals protectedNames lengths (env,st) copyIndent =
      .ok ((indentEnv a st i env,copyWriteIndent a st i),none) := by
  have bound : i < 2^64 := by omega
  simp only [address,areaBuffer,areaLayout,levelLayout,Nat.add_zero] at initialized
  rw [indent_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp only [decl_index275,decl_index276,decl_loadField277,decl_assignmentRhs278,protected_names]
  simp [read_cons,jRead,lookup,recordLookup,areaBuffer,areaLayout,levelLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,Ty.read,Ty.bytes,
    Value.asNat,Value.asBool,u64,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,copyWriteIndent,copyReadIndent,address,indentField,
    indentEnv,indentValue,Check.site,initialized]

theorem attribute_exec (a : EntryInput) (st : State) (i : Nat) (env : Env)
    (index : i < 5793) (jRead : Symbolic.read env "j@8094" = .ok (u64 i))
    (cursorRead : Symbolic.read env "$rangeCursor274" = .ok (u64 i))
    (initialized : initializedRange (copyWriteIndent a st i) (address a .saved i 8) 1 = true) :
    execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals protectedNames lengths)
      LaserFragment.fn_935.locals protectedNames lengths (env,copyWriteIndent a st i) copyTail =
      .ok ((attributeEnv a st i env,copyModel a st i),none) := by
  have bound : i < 2^64 := by omega
  have guard := safe_size_add i 1 (by omega)
  have addition : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
    simpa only [u64,BitVec.ofNat_add] using unsigned_add .w64 (BitVec.ofNat 64 i) (BitVec.ofNat 64 1)
  simp only [u64] at addition
  simp only [u64] at jRead cursorRead
  simp only [address,areaBuffer,areaLayout,levelLayout] at initialized
  rw [attribute_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp only [decl_index279,decl_index280,decl_loadField281,decl_assignmentRhs282,decl_rangeCursor274,protected_names]
  simp [read_cons,jRead,cursorRead,lookup,recordLookup,areaBuffer,areaLayout,levelLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,Ty.read,Ty.bytes,
    Value.asNat,Value.asBool,u64,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,guard,addition,copyModel,copyReadAttribute,
    attributeEnv,attributeValue,attributeField,address,Check.site,initialized]

theorem copy_exec (a : EntryInput) (c : Config) (s : LexState)
    (count savedDepth next refusal badCol i : Nat) (buffers : RootBuffers a c)
    (saved : LevelPrefix c (savedBase a) count) (inside : i < count) (slots : count ≤ 5793) :
    ∃ env', execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals protectedNames lengths)
      LaserFragment.fn_935.locals protectedNames lengths
      (("j@8094",u64 i)::loopEnv a s count savedDepth next refusal badCol i,c.state) copyBody =
        .ok ((env',copyModel a c.state i),none) ∧
      (∀ nv ∈ loopEnv a s count savedDepth next refusal badCol (i+1), Symbolic.read env' nv.1 = .ok nv.2) := by
  let env := ("j@8094",u64 i)::loopEnv a s count savedDepth next refusal badCol i
  have first := indent_exec a c.state i env (by omega) (by simp [env,read_cons])
    (saved_read_initialized saved inside).1
  have second := attribute_exec a c.state i (indentEnv a c.state i env) (by omega)
    (by simp [indentEnv,env,read_cons]) (by simp [indentEnv,env,loopEnv,read_cons])
    (saved_attribute_initialized buffers saved inside slots)
  refine ⟨attributeEnv a c.state i (indentEnv a c.state i env),?_,?_⟩
  · rw [copy_shape,execTracked,first]
    simpa only [Bind.bind,Except.bind] using second
  · intro nv member
    simp only [loopEnv,commonEnv,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl | rfl) | (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) |
      (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) <;>
      simp [attributeEnv,indentEnv,env,loopEnv,commonEnv,LexState.values,Symbolic.read,Option.toExcept]

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
