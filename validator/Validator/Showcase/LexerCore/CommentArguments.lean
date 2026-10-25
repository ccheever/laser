import Validator.Showcase.LexerCore.CommentCode
import Validator.Showcase.LexerCore.ScanLocal
import Validator.Showcase.LexerCore.Rules.LocalRestrict
import Validator.Showcase.LexerCore.Rules.Arithmetic
import Validator.Showcase.LexerCore.Rules.PureCertificates

/-!
[inferred] The comment lookahead computes cursor+1 using the actual checked
size addition before entering at's unrestricted-index contract.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — discharge the source-level lookahead arithmetic guard.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan.Comment
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem lhs_decl : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs19")) =
    some ⟨"$lhs19",.int .w64 .unsigned .size,"$lhs19"⟩ := rfl
private theorem rhs_decl : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs20")) =
    some ⟨"$rhs20",.int .w64 .unsigned .size,"$rhs20"⟩ := rfl
private theorem argument_decl : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callArgument21")) =
    some ⟨"$callArgument21",.int .w64 .unsigned .size,"$callArgument21"⟩ := rfl

private theorem arguments_exec (locals : List Local) (cursor : Nat)
    (left : locals.find? (fun d => decide (d.name = "$lhs19")) = some ⟨"$lhs19",.int .w64 .unsigned .size,"$lhs19"⟩)
    (right : locals.find? (fun d => decide (d.name = "$rhs20")) = some ⟨"$rhs20",.int .w64 .unsigned .size,"$rhs20"⟩)
    (argument : locals.find? (fun d => decide (d.name = "$callArgument21")) = some ⟨"$callArgument21",.int .w64 .unsigned .size,"$callArgument21"⟩)
    (bound : cursor+1 ≤ 9007199254740991) :
    Symbolic.exec locals scanKeep Symbolic.noLengths [("i@1393",u64 cursor)] arguments =
      .ok ([("$callArgument21",u64 (cursor+1)),("$rhs20",u64 1),("$lhs19",u64 cursor),("i@1393",u64 cursor)],none) := by
  let env0 : Symbolic.Env := [("i@1393",u64 cursor)]
  let env1 : Symbolic.Env := ("$lhs19",u64 cursor)::env0
  let env2 : Symbolic.Env := ("$rhs20",u64 1)::env1
  have first : Symbolic.exec locals scanKeep Symbolic.noLengths env0
      (.assign "$lhs19" (.local "i@1393")) = .ok (env1,none) := by
    apply Symbolic.pure_assign (value := u64 cursor)
    · simp [Symbolic.eval,Symbolic.read,env0,Option.toExcept]
    · exact left
    · simp [scanKeep,scanReadonly]
    · rfl
  have second : Symbolic.exec locals scanKeep Symbolic.noLengths env1
      (.assign "$rhs20" (.lit (u64 1))) = .ok (env2,none) := by
    apply Symbolic.pure_assign (value := u64 1)
    · rfl
    · exact right
    · simp [scanKeep,scanReadonly]
    · rfl
  have guard : Symbolic.exec locals scanKeep Symbolic.noLengths env2
      (.guard (.safe .add .unsigned (.local "$lhs19") (.local "$rhs20") 0 9007199254740991)
        ⟨"lexer.lsr",68,25,[]⟩ "E_OVERFLOW") = .ok (env2,none) := by
    apply Symbolic.pure_guard
    have safe := safe_size_add cursor 1 bound
    simpa [Symbolic.eval,Symbolic.read,env2,env1,env0,Option.toExcept,
      u64,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure] using congrArg (fun x => x.map Value.bool) safe
  have last : Symbolic.exec locals scanKeep Symbolic.noLengths env2
      (.assign "$callArgument21" (.binary .add .unsigned (.local "$lhs19") (.local "$rhs20"))) =
      .ok (("$callArgument21",u64 (cursor+1))::env2,none) := by
    apply Symbolic.pure_assign (value := u64 (cursor+1))
    · simp [Symbolic.eval,Symbolic.read,env2,env1,env0,u64,unsigned_add,Width.bits,←BitVec.ofNat_add,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
    · exact argument
    · simp [scanKeep,scanReadonly]
    · rfl
  rw [arguments_shape]
  exact Symbolic.pure_seq (Symbolic.pure_seq first second) (Symbolic.pure_seq guard last)

 theorem arguments_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available) (inside : cursor < finish) :
    ∃ t, Checked lexerS3 a arguments c .normal [] t ∧ t.frame = c.frame ∧
      LocalEffect c.frame scanKeep c.state t.state ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t [("$callArgument21",u64 (cursor+1))] := by
  let env : Symbolic.Env := [("i@1393",u64 cursor)]
  let env' : Symbolic.Env := [("$callArgument21",u64 (cursor+1)),("$rhs20",u64 1),("$lhs19",u64 cursor)] ++ env
  have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
  have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
  have safe := safe_size_add cursor 1 (by omega)
  have executed : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths env arguments = .ok (env',none) := by
    exact arguments_exec _ cursor lhs_decl rhs_decl argument_decl (by omega)
  have envInputs : Inputs c env := by
    intro nv member
    simp only [env,List.mem_singleton] at member
    subst nv
    exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("i@1393",u64 cursor) (by simp)
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.exec_sound lexerS3 a arguments c live.shape live.distinct
    (agrees_of_inputs envInputs) (Symbolic.noLengths_sound c.frame c.state) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have afterLive := live.local frame callers effect
  have afterInv := invariant_of_local inv frame effect
  refine ⟨t,checked,frame,effect,afterLive,afterInv,?_⟩
  apply inputs_of_agrees agree
  simp [env',Symbolic.read,Option.toExcept]

#print axioms arguments_checked
end Validator.Showcase.FragmentV1.Lexer.Scan.Comment
