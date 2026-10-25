import Validator.Showcase.LexerCore.RootPhysical.BlankChecked

/-!
[inferred] Nonblank routing initializes the indentation difference from the
ordered cursors, without touching the scratch stack or token resources.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact guarded indentation arithmetic.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem indent_exec (lengths : Name → EvalM Value) (known : Env) (base pos : Nat)
    (ordered : base ≤ pos) (bound : pos ≤ 16777214)
    (rp : Symbolic.read known "pos@5780" = .ok (u64 pos))
    (rb : Symbolic.read known "s@5117.base" = .ok (u64 base)) :
    Symbolic.exec LaserFragment.fn_935.locals rootParams lengths known indentSetup =
      .ok ([("$initializer112",u64 (pos-base)),("$rhs111",u64 base),("$lhs110",u64 pos)] ++ known,none) := by
  let e1 := ("$lhs110",u64 pos)::known
  let e2 := ("$rhs111",u64 base)::e1
  let e3 := ("$initializer112",u64 (pos-base))::e2
  have lhs : Symbolic.exec LaserFragment.fn_935.locals rootParams lengths known
      (.assign "$lhs110" (.local "pos@5780")) = .ok (e1,none) := pure_assign rp decl69 (by decide) rfl
  have rhs : Symbolic.exec LaserFragment.fn_935.locals rootParams lengths e1
      (.assign "$rhs111" (.local "s@5117.base")) = .ok (e2,none) :=
    pure_assign (by simp [e1,Symbolic.eval,Symbolic.read_cons,rb]) decl70 (by decide) rfl
  have r0 : Symbolic.read e2 "$lhs110" = .ok (u64 pos) := by simp [e2,e1,Symbolic.read_cons]
  have r1 : Symbolic.read e2 "$rhs111" = .ok (u64 base) := by simp [e2,Symbolic.read_cons]
  have safe : Symbolic.eval e2 lengths
      (.safe .sub .unsigned (.local "$lhs110") (.local "$rhs111") 0 9007199254740991) = .ok (.bool true) := by
    simp only [Symbolic.eval,r0,r1,Bind.bind,Except.bind]
    rw [show safeResult .sub .unsigned (u64 pos) (u64 base) 0 9007199254740991 = .ok true
      from safe_size_sub pos base ordered (by omega)]
    rfl
  have difference : Symbolic.eval e2 lengths
      (.binary .sub .unsigned (.local "$lhs110") (.local "$rhs111")) = .ok (u64 (pos-base)) := by
    simp only [Symbolic.eval,r0,r1,Bind.bind,Except.bind,u64,unsigned_sub]
    exact congrArg Except.ok (congrArg (Value.bits .w64) (ofNat64_sub pos base (by omega) ordered))
  have guardRun := pure_guard (locals := LaserFragment.fn_935.locals) (readonly := rootParams)
    (site := (⟨"lexer.lsr",228,18,[]⟩ : Site)) (code := "E_OVERFLOW") safe
  have result : Symbolic.exec LaserFragment.fn_935.locals rootParams lengths e2
      (.assign "$initializer112" (.binary .sub .unsigned (.local "$lhs110") (.local "$rhs111"))) = .ok (e3,none) :=
    pure_assign difference decl71 (by decide) rfl
  exact pure_seq (pure_seq lhs rhs) (pure_seq guardRun result)

theorem indent_setup (a : EntryInput) (s : LexState) (count pos finish next : Nat) (tab : Bool)
    (ordered : s.base ≤ pos) (bound : pos ≤ a.n) :
    Normal a (Ready a s count (lineLocals pos finish next tab)) indentSetup
      (Ready a s count (("$initializer112",u64 (pos-s.base))::lineLocals pos finish next tab)) := by
  intro c ready
  have hn : a.n ≤ 16777214 := ready.1.1.1.1.1
  let xs := lineLocals pos finish next tab
  let known := xs ++ env a s count
  let result : Env := [("$initializer112",u64 (pos-s.base)),("$rhs111",u64 s.base),("$lhs110",u64 pos)] ++ known
  apply scalar_checked a c s s count xs _ indentSetup result ready ready.1.2.2.2.1 rfl rfl
  · exact indent_exec (Scan.sourceLengths a) known s.base pos ordered (by omega)
      (by simp [known,xs,lineLocals,Symbolic.read,Option.toExcept])
      (by simp [known,xs,lineLocals,env,LexState.values,Symbolic.read,Option.toExcept])
  · simp [result,known,xs,lineLocals,env,LexState.values,Symbolic.read,Option.toExcept]

theorem ready_forget (h : Ready a s count xs c) : Ready a s count [] c := by
  refine ⟨h.1,?_⟩
  intro nv member
  rcases List.mem_singleton.mp member with rfl
  exact h.2 _ (by simp)

end Validator.Showcase.FragmentV1.Lexer.RootPhysical
