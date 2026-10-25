import Validator.Showcase.LexerCore.ScanIdentPunct.PunctAtoms

/-!
[inferred] Bracket updates are bounded by one opening per completed token.
Closing at zero is a no-op; subtraction is justified only on the selected arm.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — nonwrapping punctuation depth updates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem literalOne : u64 1 = .bits .w64 1 := rfl

def opens (byte : BitVec 8) : Bool := decide (byte = (40#8) ∨ byte = (91#8) ∨ byte = (123#8))
def closes (byte : BitVec 8) : Bool := decide (byte = (41#8) ∨ byte = (93#8) ∨ byte = (125#8))
def opened (byte : BitVec 8) (depth : Nat) := if opens byte then depth+1 else depth
def closed (byte : BitVec 8) (depth : Nat) := if closes byte && decide (0 < depth) then depth-1 else depth

theorem open_prep_exec (byte : BitVec 8) (depth : Nat) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals postRO Symbolic.noLengths
      [("c@1484",.bits .w8 byte),("s@1319.depth",u64 depth)] punctOpenPrep = .ok (env,none) ∧
      Symbolic.eval env Symbolic.noLengths (.local "$shortCircuitResult393") = .ok (.bool (opens byte)) ∧
      Has env [("s@1319.depth",u64 depth)] := by
  by_cases b40 : byte = (40#8) <;> by_cases b91 : byte = (91#8) <;> by_cases b123 : byte = (123#8)
  all_goals simp_all [punctOpenPrep_shape,opens,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,
    postRO,extra,scanReadonly,u8,u64,Ty.accepts,Value.asBool,unsigned_eq,Width.bits,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem close_prep_exec (byte : BitVec 8) (depth : Nat) (bound : depth < 2^64) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals postRO Symbolic.noLengths
      [("c@1484",.bits .w8 byte),("s@1319.depth",u64 depth)] punctClosePrep = .ok (env,none) ∧
      Symbolic.eval env Symbolic.noLengths (.local "$shortCircuitResult409") =
        .ok (.bool (closes byte && decide (0 < depth))) ∧ Has env [("s@1319.depth",u64 depth)] := by
  by_cases b41 : byte = (41#8) <;> by_cases b93 : byte = (93#8) <;> by_cases b125 : byte = (125#8) <;> by_cases pos : 0 < depth
  all_goals simp_all [punctClosePrep_shape,closes,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,
    postRO,extra,scanReadonly,u8,u64,Ty.accepts,Value.asBool,unsigned_eq,unsigned_gt,Width.bits,
    BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

def depthEnv (compound rhs : Name) (depth value : Nat) (env : Env) : Env :=
  ("s@1319.depth",u64 value)::(rhs,u64 1)::(compound,u64 depth)::env

theorem depth_change_exec (compound rhs : Name) (depth value : Nat) (env : Env) (op : BinOp) (site : Site)
    (readDepth : Symbolic.read env "s@1319.depth" = .ok (u64 depth))
    (compoundDecl : LaserFragment.fn_934.locals.find? (·.name == compound) =
      some ⟨compound,.int .w64 .unsigned .size,compound⟩)
    (rhsDecl : LaserFragment.fn_934.locals.find? (·.name == rhs) = some ⟨rhs,.int .w64 .unsigned .size,rhs⟩)
    (compoundNot : compound ∉ postRO) (rhsNot : rhs ∉ postRO) (different : rhs ≠ compound)
    (valueEq : evalBinary op .unsigned (u64 depth) (u64 1) = .ok (u64 value))
    (safe : safeResult op .unsigned (u64 depth) (u64 1) 0 9007199254740991 = .ok true) :
    Symbolic.exec LaserFragment.fn_934.locals postRO Symbolic.noLengths env
      (.seq (.seq (.assign compound (.local "s@1319.depth")) (.assign rhs (.lit (u64 1))))
        (.seq (.guard (.safe op .unsigned (.local compound) (.local rhs) 0 9007199254740991) site "E_OVERFLOW")
          (.assign "s@1319.depth" (.binary op .unsigned (.local compound) (.local rhs))))) =
      .ok (depthEnv compound rhs depth value env,none) := by
  let e1 : Env := (compound,u64 depth)::env
  let e2 : Env := (rhs,u64 1)::e1
  have first : Symbolic.exec LaserFragment.fn_934.locals postRO Symbolic.noLengths env (.assign compound (.local "s@1319.depth")) = .ok (e1,none) :=
    Symbolic.pure_assign readDepth compoundDecl compoundNot rfl
  have second : Symbolic.exec LaserFragment.fn_934.locals postRO Symbolic.noLengths e1 (.assign rhs (.lit (u64 1))) = .ok (e2,none) :=
    Symbolic.pure_assign rfl rhsDecl rhsNot rfl
  have compoundRead : Symbolic.read e2 compound = .ok (u64 depth) := by simp [e2,e1,Symbolic.read_cons,different]
  have rhsRead : Symbolic.read e2 rhs = .ok (u64 1) := by simp [e2,Symbolic.read_cons]
  have guard : Symbolic.exec LaserFragment.fn_934.locals postRO Symbolic.noLengths e2
      (.guard (.safe op .unsigned (.local compound) (.local rhs) 0 9007199254740991) site "E_OVERFLOW") = .ok (e2,none) := by
    apply Symbolic.pure_guard
    simp only [Symbolic.eval,compoundRead,rhsRead,Bind.bind,Except.bind,safe]
    rfl
  have assign : Symbolic.exec LaserFragment.fn_934.locals postRO Symbolic.noLengths e2
      (.assign "s@1319.depth" (.binary op .unsigned (.local compound) (.local rhs))) =
      .ok (depthEnv compound rhs depth value env,none) := by
    apply Symbolic.pure_assign (value := u64 value)
    · simp only [Symbolic.eval,compoundRead,rhsRead,Bind.bind,Except.bind,valueEq]
    · exact decl_0
    · simp [postRO,extra,scanReadonly]
    · rfl
  exact Symbolic.pure_seq (Symbolic.pure_seq first second) (Symbolic.pure_seq guard assign)

theorem pure_ite {prep yes no : Stmt} {cond : Expr} (prepExec : Symbolic.exec locals readonly lengths env prep = .ok (env1,none))
    (test : Symbolic.eval env1 lengths cond = .ok (.bool flag))
    (branch : Symbolic.exec locals readonly lengths env1 (if flag then yes else no) = .ok (env2,none)) :
    Symbolic.exec locals readonly lengths env (.ite prep cond yes no) = .ok (env2,none) := by
  cases flag <;> simpa only [Symbolic.exec,prepExec,test,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,
    Bool.false_eq_true,Bool.true_eq,ite_true,ite_false] using branch

theorem open_exec (byte : BitVec 8) (depth : Nat) (bound : depth+1 ≤ 16777214) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals postRO Symbolic.noLengths
      [("c@1484",.bits .w8 byte),("s@1319.depth",u64 depth)] punctOpen = .ok (env,none) ∧
      Has env [("s@1319.depth",u64 (opened byte depth))] := by
  obtain ⟨env,prepExec,test,has⟩ := open_prep_exec byte depth
  rw [punctOpen_shape]
  by_cases yes : opens byte = true
  · have valueEq : evalBinary .add .unsigned (u64 depth) (u64 1) = .ok (u64 (depth+1)) := by
      simp [u64,unsigned_add,Width.bits,←BitVec.ofNat_add]
    have changed := depth_change_exec "$compoundPlace396" "$assignmentRhs397" depth (depth+1) env .add ⟨"lexer.lsr",172,9,[]⟩
      (has ("s@1319.depth",u64 depth) (by simp)) decl_123 decl_124
      (by simp [postRO,extra,scanReadonly]) (by simp [postRO,extra,scanReadonly]) (by decide)
      valueEq (safe_size_add depth 1 (by omega))
    refine ⟨depthEnv "$compoundPlace396" "$assignmentRhs397" depth (depth+1) env,?_,?_⟩
    · apply pure_ite prepExec test
      simpa only [yes,ite_true,punctOpenYes_shape,literalOne] using changed
    · simp [Has,depthEnv,opened,yes,Symbolic.read_cons]
  · have no : opens byte = false := Bool.eq_false_iff.mpr yes
    refine ⟨env,?_,?_⟩
    · apply pure_ite prepExec test
      simp only [no,Bool.false_eq_true,ite_false,punctOpenNo_shape,punctOk_shape,Symbolic.exec,Pure.pure,Except.pure]
    · simpa only [opened,no,Bool.false_eq_true,ite_false] using has

theorem close_exec (byte : BitVec 8) (depth : Nat) (bound : depth ≤ 16777214) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals postRO Symbolic.noLengths
      [("c@1484",.bits .w8 byte),("s@1319.depth",u64 depth)] punctClose = .ok (env,none) ∧
      Has env [("s@1319.depth",u64 (closed byte depth))] := by
  obtain ⟨env,prepExec,test,has⟩ := close_prep_exec byte depth (by omega)
  rw [punctClose_shape]
  by_cases yes : (closes byte && decide (0 < depth)) = true
  · have pos : 1 ≤ depth := by simp only [Bool.and_eq_true,decide_eq_true_eq] at yes; omega
    have valueEq : evalBinary .sub .unsigned (u64 depth) (u64 1) = .ok (u64 (depth-1)) := by
      simp [u64,unsigned_sub,Width.bits,ofNat64_sub depth 1 (by omega) pos]
    have changed := depth_change_exec "$compoundPlace412" "$assignmentRhs413" depth (depth-1) env .sub ⟨"lexer.lsr",175,9,[]⟩
      (has ("s@1319.depth",u64 depth) (by simp)) decl_139 decl_140
      (by simp [postRO,extra,scanReadonly]) (by simp [postRO,extra,scanReadonly]) (by decide)
      valueEq (safe_size_sub depth 1 pos (by omega))
    refine ⟨depthEnv "$compoundPlace412" "$assignmentRhs413" depth (depth-1) env,?_,?_⟩
    · apply pure_ite prepExec test
      simpa only [yes,ite_true,punctCloseYes_shape,literalOne] using changed
    · simp [Has,depthEnv,closed,yes,Symbolic.read_cons]
  · have no : (closes byte && decide (0 < depth)) = false := Bool.eq_false_iff.mpr yes
    refine ⟨env,?_,?_⟩
    · apply pure_ite prepExec test
      simp only [no,Bool.false_eq_true,ite_false,punctCloseNo_shape,punctOk_shape,Symbolic.exec,Pure.pure,Except.pure]
    · simpa only [closed,no,Bool.false_eq_true,ite_false] using has

theorem depth_bounds (byte : BitVec 8) (depth : Nat) :
    opened byte depth ≤ depth+1 ∧ closed byte (opened byte depth) ≤ depth+1 := by
  simp only [opened,closed]
  split <;> split <;> omega

#print axioms open_exec
#print axioms close_exec
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
