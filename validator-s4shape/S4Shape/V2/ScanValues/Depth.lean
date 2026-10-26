import S4Shape.V2.ScanValues.ReturnSites
import Validator.Showcase.LexerCore.ScanIdentPunct.Depth

-- @ref LLP 0002.003#118-s4-the-route — replay the two literal punctuation depth updates, including the zero-depth close case.
namespace S4Shape.V2.ScanValues.Depth
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def opening : Stmt := subtree shapeScan.body "RLBRLRLLFFFFFRRRL".toList
def closing : Stmt := subtree shapeScan.body "RLBRLRLLFFFFFRRRR".toList
def openPrep : Stmt := subtree shapeScan.body "RLBRLRLLFFFFFRRRLP".toList
def closePrep : Stmt := subtree shapeScan.body "RLBRLRLLFFFFFRRRRP".toList

def equalByte (n : Nat) : Expr := .binary .eq .unsigned (.local "c@1484") (.lit (u8 n))
def openCondition : Expr := .orElse (.orElse (equalByte 40) (equalByte 91)) (equalByte 123)
def closeCondition : Expr := .andThen (.orElse (.orElse (equalByte 41) (equalByte 93)) (equalByte 125))
  (.binary .gt .unsigned (.local "s@1319.depth") (.lit (u64 0)))

def changeDepth (op : BinOp) (line : Nat) : Stmt := .seq (.seq .skip .skip)
  (.seq (.guard (.safe op .unsigned (.local "s@1319.depth") (.lit (u64 1)) 0 9007199254740991)
    ⟨"lexer.lsr",line,9,[]⟩ "E_OVERFLOW")
    (.assign "s@1319.depth" (.binary op .unsigned (.local "s@1319.depth") (.lit (u64 1)))))

theorem opening_shape : opening = .ite openPrep openCondition (changeDepth .add 172) .skip := rfl
theorem closing_shape : closing = .ite closePrep closeCondition (changeDepth .sub 175) .skip := rfl

theorem open_prep_exec (env : Symbolic.Env) :
    Symbolic.exec shapeScan.locals ScanSplit.IdentPunct.postRO noLengths env openPrep = .ok (env,none) := rfl

theorem close_prep_exec (env : Symbolic.Env) :
    Symbolic.exec shapeScan.locals ScanSplit.IdentPunct.postRO noLengths env closePrep = .ok (env,none) := rfl

@[simp] theorem depth_decl : shapeScan.locals.find? (fun d => decide (d.name = "s@1319.depth")) =
    some ⟨"s@1319.depth",.int .w64 .unsigned .size,"s@1319"⟩ := rfl

def inputEnv (byte : BitVec 8) (depth : Nat) : Symbolic.Env :=
  [("c@1484",.bits .w8 byte),("s@1319.depth",u64 depth)]

theorem open_test (byte : BitVec 8) (depth : Nat) :
    Symbolic.eval (inputEnv byte depth) noLengths openCondition =
      .ok (.bool (ScanSplit.IdentPunct.opens byte)) := by
  by_cases b40 : byte = (40#8) <;> by_cases b91 : byte = (91#8) <;> by_cases b123 : byte = (123#8)
  all_goals simp_all [inputEnv,openCondition,equalByte,ScanSplit.IdentPunct.opens,Symbolic.eval,Symbolic.read_cons,
    u8,unsigned_eq,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem close_test (byte : BitVec 8) (depth : Nat) (bound : depth < 2^64) :
    Symbolic.eval (inputEnv byte depth) noLengths closeCondition =
      .ok (.bool (ScanSplit.IdentPunct.closes byte && decide (0 < depth))) := by
  by_cases b41 : byte = (41#8) <;> by_cases b93 : byte = (93#8) <;>
    by_cases b125 : byte = (125#8) <;> by_cases positive : 0 < depth
  all_goals simp_all [inputEnv,closeCondition,equalByte,ScanSplit.IdentPunct.closes,
    Symbolic.eval,Symbolic.read_cons,u8,u64,unsigned_eq,unsigned_gt,Width.bits,
    BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,Value.asBool,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem change_exec (env : Symbolic.Env) (depth value : Nat) (op : BinOp) (line : Nat)
    (readDepth : Symbolic.read env "s@1319.depth" = .ok (u64 depth))
    (computed : evalBinary op .unsigned (u64 depth) (u64 1) = .ok (u64 value))
    (safe : safeResult op .unsigned (u64 depth) (u64 1) 0 9007199254740991 = .ok true) :
    Symbolic.exec shapeScan.locals ScanSplit.IdentPunct.postRO noLengths env (changeDepth op line) =
      .ok (("s@1319.depth",u64 value)::env,none) := by
  have guard : Symbolic.exec shapeScan.locals ScanSplit.IdentPunct.postRO noLengths env
      (.guard (.safe op .unsigned (.local "s@1319.depth") (.lit (u64 1))
        0 9007199254740991) ⟨"lexer.lsr",line,9,[]⟩ "E_OVERFLOW") = .ok (env,none) := by
    apply pure_guard
    simp [Symbolic.eval,readDepth,safe,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have assign : Symbolic.exec shapeScan.locals ScanSplit.IdentPunct.postRO noLengths env
      (.assign "s@1319.depth" (.binary op .unsigned (.local "s@1319.depth") (.lit (u64 1)))) =
      .ok (("s@1319.depth",u64 value)::env,none) := by
    apply pure_assign (value := u64 value)
    · simpa only [Symbolic.eval,readDepth,Bind.bind,Except.bind,Pure.pure,Except.pure] using computed
    · exact depth_decl
    · simp [ScanSplit.IdentPunct.postRO,ScanSplit.IdentPunct.extra,Scan.scanReadonly]
    · rfl
  exact Symbolic.pure_seq rfl (Symbolic.pure_seq guard assign)

theorem opening_exec (byte : BitVec 8) (depth : Nat) (bound : depth+1 ≤ 16777214) :
    ∃ env, Symbolic.exec shapeScan.locals ScanSplit.IdentPunct.postRO noLengths (inputEnv byte depth) opening =
      .ok (env,none) ∧ Symbolic.read env "s@1319.depth" = .ok (u64 (ScanSplit.IdentPunct.opened byte depth)) := by
  rw [opening_shape]
  by_cases yes : ScanSplit.IdentPunct.opens byte = true
  · have run := change_exec (inputEnv byte depth) depth (depth+1) .add 172 rfl
      (Scan.size_increment_value depth) (safe_size_add depth 1 (by omega))
    refine ⟨("s@1319.depth",u64 (depth+1))::inputEnv byte depth,?_,?_⟩
    · apply ScanSplit.IdentPunct.pure_ite (open_prep_exec _) (open_test byte depth)
      simpa only [yes,ite_true] using run
    · simp [ScanSplit.IdentPunct.opened,yes,Symbolic.read_cons]
  · have no : ScanSplit.IdentPunct.opens byte = false := Bool.eq_false_iff.mpr yes
    refine ⟨inputEnv byte depth,?_,?_⟩
    · apply ScanSplit.IdentPunct.pure_ite (open_prep_exec _) (open_test byte depth)
      simp only [no,Bool.false_eq_true,ite_false,Symbolic.exec,Pure.pure,Except.pure]
    · simp [ScanSplit.IdentPunct.opened,no,inputEnv,Symbolic.read_cons]

theorem closing_exec (byte : BitVec 8) (depth : Nat) (bound : depth ≤ 16777214) :
    ∃ env, Symbolic.exec shapeScan.locals ScanSplit.IdentPunct.postRO noLengths (inputEnv byte depth) closing =
      .ok (env,none) ∧ Symbolic.read env "s@1319.depth" = .ok (u64 (ScanSplit.IdentPunct.closed byte depth)) := by
  rw [closing_shape]
  by_cases yes : (ScanSplit.IdentPunct.closes byte && decide (0 < depth)) = true
  · have positive : 1 ≤ depth := by simp only [Bool.and_eq_true,decide_eq_true_eq] at yes; omega
    have computed : evalBinary .sub .unsigned (u64 depth) (u64 1) = .ok (u64 (depth-1)) := by
      simp [u64,unsigned_sub,Width.bits,ofNat64_sub depth 1 (by omega) positive]
    have run := change_exec (inputEnv byte depth) depth (depth-1) .sub 175 rfl
      computed (safe_size_sub depth 1 positive (by omega))
    refine ⟨("s@1319.depth",u64 (depth-1))::inputEnv byte depth,?_,?_⟩
    · apply ScanSplit.IdentPunct.pure_ite (close_prep_exec _) (close_test byte depth (by omega))
      simpa only [yes,ite_true] using run
    · simp [ScanSplit.IdentPunct.closed,yes,Symbolic.read_cons]
  · have no : (ScanSplit.IdentPunct.closes byte && decide (0 < depth)) = false := Bool.eq_false_iff.mpr yes
    refine ⟨inputEnv byte depth,?_,?_⟩
    · apply ScanSplit.IdentPunct.pure_ite (close_prep_exec _) (close_test byte depth (by omega))
      simp only [no,Bool.false_eq_true,ite_false,Symbolic.exec,Pure.pure,Except.pure]
    · simp [ScanSplit.IdentPunct.closed,no,inputEnv,Symbolic.read_cons]

private theorem paired_block (af av : EntryInput) (c d : Config) (byte : BitVec 8) (depth out : Nat)
    (liveF : LiveFrame LaserFragment.fn_934 c) (liveV : LiveFrame shapeScan d)
    (inputsF : Inputs c (inputEnv byte depth)) (inputsV : Inputs d (inputEnv byte depth))
    (frozen : ∃ env, Symbolic.exec LaserFragment.fn_934.locals ScanSplit.IdentPunct.postRO noLengths
      (inputEnv byte depth) source = .ok (env,none) ∧ Symbolic.read env "s@1319.depth" = .ok (u64 out))
    (variant : ∃ env, Symbolic.exec shapeScan.locals ScanSplit.IdentPunct.postRO noLengths
      (inputEnv byte depth) target = .ok (env,none) ∧ Symbolic.read env "s@1319.depth" = .ok (u64 out)) :
    ∃ t u, Checked lexerS3 af source c .normal [] t ∧ Checked shapeProgram av target d .normal [] u ∧
      t.frame.read t.state "s@1319.depth" = .ok (u64 out) ∧
      u.frame.read u.state "s@1319.depth" = .ok (u64 out) := by
  obtain ⟨envF,executedF,readF⟩ := frozen
  obtain ⟨envV,executedV,readV⟩ := variant
  obtain ⟨t,checkedF,frameF,effectF,agreeF⟩ := Symbolic.exec_sound lexerS3 af source c
    liveF.shape liveF.distinct (agrees_of_inputs inputsF) (noLengths_sound _ _) executedF
  obtain ⟨u,checkedV,frameV,effectV,agreeV⟩ := Symbolic.exec_sound shapeProgram av target d
    liveV.shape liveV.distinct (agrees_of_inputs inputsV) (noLengths_sound _ _) executedV
  exact ⟨t,u,checkedF,checkedV,agreeF _ _ readF,agreeV _ _ readV⟩

/-- Both real opening-bracket blocks produce S3's same mathematical depth. -/
theorem opening_pair (af av : EntryInput) (c d : Config) (byte : BitVec 8) (depth : Nat)
    (liveF : LiveFrame LaserFragment.fn_934 c) (liveV : LiveFrame shapeScan d)
    (inputsF : Inputs c (inputEnv byte depth)) (inputsV : Inputs d (inputEnv byte depth))
    (bound : depth+1 ≤ 16777214) :
    ∃ t u, Checked lexerS3 af ScanSplit.IdentPunct.punctOpen c .normal [] t ∧
      Checked shapeProgram av opening d .normal [] u ∧
      t.frame.read t.state "s@1319.depth" = .ok (u64 (ScanSplit.IdentPunct.opened byte depth)) ∧
      u.frame.read u.state "s@1319.depth" = .ok (u64 (ScanSplit.IdentPunct.opened byte depth)) := by
  obtain ⟨env,executed,reads⟩ := ScanSplit.IdentPunct.open_exec byte depth bound
  exact paired_block af av c d byte depth _ liveF liveV inputsF inputsV
    ⟨env,executed,reads ("s@1319.depth",_) (List.mem_singleton_self _)⟩ (opening_exec byte depth bound)

/-- The zero-depth close case is included and never executes subtraction. -/
theorem closing_pair (af av : EntryInput) (c d : Config) (byte : BitVec 8) (depth : Nat)
    (liveF : LiveFrame LaserFragment.fn_934 c) (liveV : LiveFrame shapeScan d)
    (inputsF : Inputs c (inputEnv byte depth)) (inputsV : Inputs d (inputEnv byte depth))
    (bound : depth ≤ 16777214) :
    ∃ t u, Checked lexerS3 af ScanSplit.IdentPunct.punctClose c .normal [] t ∧
      Checked shapeProgram av closing d .normal [] u ∧
      t.frame.read t.state "s@1319.depth" = .ok (u64 (ScanSplit.IdentPunct.closed byte depth)) ∧
      u.frame.read u.state "s@1319.depth" = .ok (u64 (ScanSplit.IdentPunct.closed byte depth)) := by
  obtain ⟨env,executed,reads⟩ := ScanSplit.IdentPunct.close_exec byte depth bound
  exact paired_block af av c d byte depth _ liveF liveV inputsF inputsV
    ⟨env,executed,reads ("s@1319.depth",_) (List.mem_singleton_self _)⟩ (closing_exec byte depth bound)

#print axioms opening_exec
#print axioms closing_exec
#print axioms opening_pair
#print axioms closing_pair
end S4Shape.V2.ScanValues.Depth
