import S4Shape.V2.RootJoint.PopSpecial
import Validator.Showcase.LexerCore.RootIndentScan.RangeLoop

-- @ref LLP 0002.003#118-s4-the-route — both literal range loops retain the source rank but omit the deleted range-start local.
namespace S4Shape.V2.RootJoint.Indentation.JointRange
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory RootSplit RootSplit.IndentScan
set_option linter.unusedSimpArgs false
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure Code (r : RangeCode) where
  ann : LoopAnn
  body : Stmt
  site : Site
  invariants : ann.invariants = [⟨.binary .ge .unsigned (.local r.cursor) (.lit (u64 0)),site⟩]
  rank : ann.rank = .binary .sub .unsigned (.lit (u64 9007199254740991)) (.local r.cursor)
  iteration : ann.iterationInvariants=[]
  checks : ann.rankChecks=[]
  extra : ann.extraRanks=[]
  usesIndex : Bool := true
  indexDecl : usesIndex=true → shapeRoot.locals.find? (·.name == r.index) = some ⟨r.index,.int .w64 .unsigned .size,r.index⟩
  cursorDecl : shapeRoot.locals.find? (·.name == r.cursor) = some ⟨r.cursor,.int .w64 .unsigned .size,r.cursor⟩

def Code.prep (v : Code r) : Stmt := if v.usesIndex then r.prep else .skip
def Code.indexInputs (v : Code r) (i : Nat) : Hoare.CoreRules.Symbolic.Env := if v.usesIndex then [(r.index,u64 i)] else []
def Code.prepEnv (v : Code r) (i : Nat) : Hoare.CoreRules.Symbolic.Env := v.indexInputs i ++ [(r.cursor,u64 i)]

def inputsV (r : RangeCode) (i limit : Nat) : Hoare.CoreRules.Symbolic.Env := [(r.cursor,u64 i),(r.finish,u64 limit)]

theorem invariantsV (v : Code r) (inputs : Inputs c (inputsV r i limit)) :
    checkClauses c.frame c.state v.ann.invariants = .ok none := by
  have cursor := inputs (r.cursor,u64 i) (by simp [inputsV])
  simp [v.invariants,checkClauses,evalBool,eval,cursor,unsigned_ge,u64,Width.bits,Value.asBool,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem conditionV (inputs : Inputs c (inputsV r i limit)) (ibound : i ≤ 5793) (bound : limit ≤ 5793) :
    evalBool c.frame c.state r.cond = .ok (decide (i<limit)) := by
  have cursor := inputs (r.cursor,u64 i) (by simp [inputsV])
  have finish := inputs (r.finish,u64 limit) (by simp [inputsV])
  simp [RangeCode.cond,evalBool,eval,cursor,finish,unsigned_lt,u64,Width.bits,Value.asBool,
    Nat.mod_eq_of_lt (show i<2^64 from by omega),Nat.mod_eq_of_lt (show limit<2^64 from by omega),
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem rankSignV (v : Code r) (live : LiveFrame shapeRoot c) : rankSign c.frame v.ann.rank = .ok .unsigned := by
  obtain ⟨binding,lookup,decl⟩ := binding_of_decl live.shape v.cursorDecl
  simp [v.rank,rankSign,lookup,decl,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem rankValueV (v : Code r) (inputs : Inputs c (inputsV r i limit)) (bound : i ≤ 5793) :
    eval c.frame c.state v.ann.rank = .ok (u64 (9007199254740991-i)) := by
  have cursor := inputs (r.cursor,u64 i) (by simp [inputsV])
  have sub := ofNat64_sub 9007199254740991 i (by decide +kernel) (by omega)
  simp [v.rank,eval,cursor,u64,unsigned_sub,sub,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem indexExecF (r : RangeCode) (writable : r.index ∉ readonly) (i : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals readonly Symbolic.noLengths [(r.cursor,u64 i)] r.prep =
      .ok ([(r.index,u64 i),(r.cursor,u64 i)],none) := by
  exact Symbolic.pure_assign (by simp [Symbolic.eval,Symbolic.read,Option.toExcept]) r.indexDecl writable rfl

theorem indexExecV (v : Code r) (writable : r.index ∉ readonly) (i : Nat) :
    Symbolic.exec shapeRoot.locals readonly Symbolic.noLengths [(r.cursor,u64 i)] v.prep =
      .ok (v.prepEnv i,none) := by
  cases used : v.usesIndex
  · simp only [Code.prep,Code.prepEnv,Code.indexInputs,used,Bool.false_eq_true,↓reduceIte,List.nil_append,Symbolic.exec,Pure.pure,Except.pure]
  · simp only [Code.prep,Code.prepEnv,Code.indexInputs,used,↓reduceIte,List.cons_append,List.nil_append]
    exact Symbolic.pure_assign (by simp [Symbolic.eval,Symbolic.read,Option.toExcept]) (v.indexDecl used) writable rfl

#print axioms rankValueV
end S4Shape.V2.RootJoint.Indentation.JointRange
