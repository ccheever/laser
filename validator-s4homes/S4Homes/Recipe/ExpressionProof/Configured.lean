import S4Homes.Recipe.Transport
import S4Homes.Recipe.CompilerFacts
import S4Homes.R3.ExpressionProof.Complete
import S4Homes.R3.HomeRead
import S4Homes.R3.ReadOnly
import S4Homes.R4.CompilerFacts
import Validator.Lower.FragmentV1.Simulation.Expressions.Complete

/-!
[observed] The expression proof below adapts S3's corresponding modules.
[inferred] A fixed-options view retains S3 context projections while its
builder uses the actual allocator state and wide home recipes. The view is
proved equal to the configured compiler, never assumed as a certificate.
-- @ref LLP 0002.003#118-s4-the-route — reuse S3 expression composition for the wide-home layer.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc FragmentV1.Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

abbrev Static := Recipe.Static atomicWide
abbrev Context := Certificate.Context
abbrev ContextAt := Simulation.ContextAt
abbrev EvaluationFrame := Simulation.EvaluationFrame

def wideContext (ctx : Context) : S4Homes.Context :=
  ⟨atomicWide, ctx.program, ctx.allocation, ctx.fn, ctx.frame, ctx.types, ctx.locations⟩

abbrev contextHome := Certificate.contextHome
abbrev expressionType := Certificate.expressionType

def bufferPart (ctx : Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg) : Build Unit := do
  if buffer == ctx.program.entry.frameArea then
    throw (.unsupported "executable access to private frame arena")
  if let some pool := ctx.program.constants.find? (·.name == buffer) then
    if length then constant dst (BitVec.ofNat 64 pool.bytes.length)
    else emit (.adr dst pool.name)
  else
    let d ← descriptor ctx.frame buffer
    slot true dst ctx.frame (if length then d.lengthOffset else d.baseOffset)


def expression (ctx : Context) (depth : Nat) (e : Expr) : Build Unit := do
  if depth ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries")
  match e with
  | .local name => readHome nozeroWide ctx.frame (← contextHome ctx name) 0
  | .lit (.bool b) => constant 0 (if b then 1 else 0)
  | .lit (.bits _ b) => constant 0 (b.setWidth 64)
  | .lit (.lane128 _) => throw (.unsupported "lane128 literal")
  | .len buffer => bufferPart ctx buffer true 0
  | .unary op sign arg =>
    expression ctx (depth+1) arg
    let ty ← expressionType ctx arg
    match op with
    | .neg => ins (.addSub .x64 true false 0 31 (.shifted 0 .lsl 0)); normalize 0 ty
    | .not => ins (.logical .x64 .orr true 0 31 (.shifted 0 .lsl 0)); normalize 0 ty
    | .clz | .ctz =>
      signedExtend 0 ty sign
      if op == .ctz then ins (.bit .x64 .rbit 0 0)
      ins (.bit .x64 .clz 0 0)
  | .binary op sign lhs rhs =>
    if op == .div || op == .rem then throw (.unsupported "integer division/remainder")
    expression ctx (depth+1) lhs
    if depth+1 ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries")
    match rhs with
    | .lit (.bool b) => constant 1 (if b then 1 else 0)
    | .lit (.bits _ b) => constant 1 (b.setWidth 64)
    | .local name => readHome nozeroWide ctx.frame (← contextHome ctx name) 1
    | .len name => bufferPart ctx name true 1
    | _ =>
      slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
      expression ctx (depth+1) rhs
      move 1 0
      slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)
    let ty ← expressionType ctx lhs
    match op with
    | .add | .sub =>
      ins (.addSub .x64 (op == .sub) false 0 0 (.shifted 1 .lsl 0)); normalize 0 ty
    | .mul => ins (.multiply .x64 false 0 0 1 31); normalize 0 ty
    | .and | .or | .xor =>
      ins (.logical .x64 (if op == .and then .and else if op == .or then .orr else .eor)
        false 0 0 (.shifted 1 .lsl 0))
      normalize 0 ty
    | .shl | .shr =>
      if op == .shr then signedExtend 0 ty sign
      ins (.shiftVar .x64 (if op == .shl then .lsl else if sign == .signed then .asr else .lsr) 0 0 1)
      normalize 0 ty
    | .eq | .ne | .lt | .le | .gt | .ge =>
      signedExtend 0 ty sign
      signedExtend 1 ty sign
      compare 0 1
      setCondition 0 (comparisonCondition op sign)
    | .div | .rem => throw (.unsupported "integer division/remainder")
  | .andThen lhs rhs | .orElse lhs rhs =>
    let doneLabel ← freshLabel
    expression ctx (depth+1) lhs
    let shortTrue := match e with | .orElse .. => true | _ => false
    emit (.compareBranch .x64 shortTrue 0 doneLabel)
    expression ctx (depth+1) rhs
    mark doneLabel
  | .boolNot arg =>
    expression ctx (depth+1) arg
    constant 1 1
    ins (.logical .x64 .eor false 0 0 (.shifted 1 .lsl 0))
  | .cast width sign arg =>
    expression ctx (depth+1) arg
    signedExtend 0 (← expressionType ctx arg) sign
    normalize 0 (.int width .unsigned)
  | .inRange sign arg lo hi =>
    expression ctx (depth+1) arg
    let ty ← expressionType ctx arg
    let bits := bitsOf ty
    let domainLo : Int := if sign == .signed then -(2^(bits-1) : Nat) else 0
    let domainHi : Int := if sign == .signed then (2^(bits-1) : Nat)-1 else (2^bits : Nat)-1
    if hi < domainLo || domainHi < lo || hi < lo then constant 0 0
    else
      signedExtend 0 ty sign
      let failed ← freshLabel
      let doneLabel ← freshLabel
      if domainLo < lo then
        constant 1 (BitVec.ofInt 64 lo)
        compare 0 1
        emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .lt sign)) failed)
      if hi < domainHi then
        constant 1 (BitVec.ofInt 64 hi)
        compare 0 1
        emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .gt sign)) failed)
      constant 0 1
      emit (.branch false doneLabel)
      mark failed
      constant 0 0
      mark doneLabel
  | .safe .. => throw (.unsupported "executable safe expression")
  | .lane .. => throw (.unsupported "executable lane expression")
termination_by structural e


theorem expressionType_transport (ctx : Context) (expr : Expr) :
    expressionType ctx expr = S4Homes.expressionType (wideContext ctx) expr := by
  cases expr with
  | unary op sign arg =>
    simp only [expressionType, Certificate.expressionType, S4Homes.expressionType,
      expressionType_transport ctx arg] <;> rfl
  | binary op sign lhs rhs =>
    cases op <;> simp only [expressionType, Certificate.expressionType, S4Homes.expressionType,
      expressionType_transport ctx lhs] <;> rfl
  | lit value => cases value <;> rfl
  | _ => rfl
termination_by structural expr

theorem expression_transport (ctx : Context) (depth : Nat) (expr : Expr) :
    expression ctx depth expr = S4Homes.recipeExpression (wideContext ctx) depth expr := by
  cases expr with
  | unary op sign arg | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
    all_goals
      rw [expression.eq_def, S4Homes.recipeExpression.eq_def]
      dsimp only
      rw [expression_transport ctx (depth+1) arg]
      try rw [expressionType_transport ctx arg]
      try rfl
  | binary op sign lhs rhs =>
    rw [expression.eq_def, S4Homes.recipeExpression.eq_def]
    dsimp only
    rw [expression_transport ctx (depth+1) lhs]
    rw [expressionType_transport ctx lhs]
    have hr := expression_transport ctx (depth+1) rhs
    cases rhs
    all_goals try rw [hr]
    case lit value => cases value <;> rfl
    all_goals rfl
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals
      rw [expression.eq_def, S4Homes.recipeExpression.eq_def]
      dsimp only
      rw [expression_transport ctx (depth+1) lhs, expression_transport ctx (depth+1) rhs]
      try rw [expressionType_transport ctx lhs]
      try rfl
  | lit value => cases value <;> rfl
  | _ => rw [expression.eq_def, S4Homes.recipeExpression.eq_def] <;> rfl
termination_by structural expr


def ExpressionSlice (image : Image) (ctx : Context) (depth : Nat)
    (expr : Expr) (start finish : Nat) : Prop :=
  ∃ (fresh : Nat) (output : FragmentV1Alloc.BuildState)
    (code all : FragmentV1Alloc.Labels) (instructions : List Arm64.Instr),
    (expression ctx depth expr).run {fresh} = .ok ((), output) ∧
    FragmentV1Alloc.gatherLabels output.items.reverse start {} = .ok (code, finish) ∧
    FragmentV1Alloc.withPools code image.poolOffsets = .ok all ∧
    FragmentV1Alloc.resolveItems code all output.items.reverse start = .ok instructions ∧
    start % 4 = 0 ∧ start + 4*instructions.length ≤ 4*image.codeWords ∧
    (image.intentions.drop (start/4)).take instructions.length = instructions

#print axioms expression_transport
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
