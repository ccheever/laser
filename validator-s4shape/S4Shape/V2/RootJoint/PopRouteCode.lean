import S4Shape.V2.RootJoint.PopStage
import Validator.Showcase.LexerCore.RootIndentScan.PopRouting

-- @ref LLP 0002.003#118-s4-the-route — execute the literal short-circuit attribute-only exception with the same initialized top read.
namespace S4Shape.V2.RootJoint.Indentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def routePrep : Stmt := match afterPopV with | .ite p _ _ _ => p | _ => .skip
def routeTest : Expr := match afterPopV with | .ite _ e _ _ => e | _ => .lit (.bool false)
def reinsertV : Stmt := trueArm afterPopV
def dedentV : Stmt := falseArm afterPopV

theorem afterPop_shapeV : afterPopV = .ite routePrep routeTest reinsertV dedentV := rfl

def routePrepCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.seq
      (Stmt.skip)
      (Stmt.skip))
    (Stmt.seq
      (Stmt.skip)
      (Stmt.assign
        "$shortCircuitResult226"
        (Expr.binary
          (BinOp.eq)
          (Signedness.unsigned)
          (Expr.local "popped@7117")
          (Expr.lit
            (Value.bits
              (Width.w64)
              0x0000000000000001#64))))))
  (Stmt.seq
    (Stmt.seq
      (Stmt.ite
        (Stmt.skip)
        (Expr.binary
          (BinOp.eq)
          (Signedness.unsigned)
          (Expr.local "popped@7117")
          (Expr.lit
            (Value.bits (Width.w64) 0x0000000000000001#64)))
        (Stmt.seq
          (Stmt.seq
            (Stmt.seq
              (Stmt.skip)
              (Stmt.skip))
            (Stmt.seq
              (Stmt.skip)
              (Stmt.guard
                (Expr.safe
                  (BinOp.sub)
                  (Signedness.unsigned)
                  (Expr.local "count@5214")
                  (Expr.lit
                    (Value.bits
                      (Width.w64)
                      0x0000000000000001#64))
                  0
                  9007199254740991)
                { file := "lexer.lsr", line := 266, column := 43, inlineFrames := [] }
                "E_OVERFLOW")))
          (Stmt.seq
            (Stmt.seq
              (Stmt.skip)
              (Stmt.guard
                (Expr.binary
                  (BinOp.lt)
                  (Signedness.unsigned)
                  (Expr.binary
                    (BinOp.sub)
                    (Signedness.unsigned)
                    (Expr.local "count@5214")
                    (Expr.lit
                      (Value.bits
                        (Width.w64)
                        0x0000000000000001#64)))
                  (Expr.len "levels"))
                { file := "lexer.lsr", line := 266, column := 36, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))
            (Stmt.seq
              (Stmt.load
                "$loadField231"
                "levels"
                (Expr.binary
                  (BinOp.sub)
                  (Signedness.unsigned)
                  (Expr.local "count@5214")
                  (Expr.lit
                    (Value.bits
                      (Width.w64)
                      0x0000000000000001#64)))
                "indent"
                (Check.guard
                  { file := "lexer.lsr", line := 266, column := 36, inlineFrames := [] }
                  "E_INDEX_OUT_OF_RANGE"))
              (Stmt.seq
                (Stmt.skip)
                (Stmt.assign
                  "$shortCircuitResult226"
                  (Expr.binary
                    (BinOp.gt)
                    (Signedness.unsigned)
                    (Expr.local "indent@6095")
                    (Expr.local "$loadField231")))))))
        (Stmt.skip))
      (Stmt.skip))
    (Stmt.seq
      (Stmt.assign
        "$shortCircuitResult234"
        (Expr.local "$shortCircuitResult226"))
      (Stmt.ite
        (Stmt.skip)
        (Expr.local "$shortCircuitResult226")
        (Stmt.assign
          "$shortCircuitResult234"
          (Expr.local "only_attributes@7150"))
        (Stmt.skip))))
theorem routePrepCode_shape : routePrep = routePrepCode := rfl

def routeTestCode : Expr :=
Expr.local "$shortCircuitResult234"
theorem routeTestCode_shape : routeTest = routeTestCode := rfl

@[simp] private theorem declshortCircuitResult226 : shapeRoot.locals.find? (fun d => decide (d.name = "$shortCircuitResult226")) =
  some ⟨"$shortCircuitResult226",.bool,"$shortCircuitResult226"⟩ := rfl

@[simp] private theorem declshortCircuitResult234 : shapeRoot.locals.find? (fun d => decide (d.name = "$shortCircuitResult234")) =
  some ⟨"$shortCircuitResult234",.bool,"$shortCircuitResult234"⟩ := rfl

@[simp] private theorem declloadField231 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField231")) =
  some ⟨"$loadField231",.int .w64 .unsigned .size,"$loadField231"⟩ := rfl

theorem routing_execV (count popped indent top : Nat) (flag : Bool) (rest : List Task)
    (positive : 1 ≤ count) (countBound : count ≤ 5793) (poppedBound : popped ≤ 5793)
    (indent64 : indent < 2^64) (top64 : top < 2^64) :
    ∃ env, focusRun (focusReadRunV routeProtected levelLengths (topFetch count top)) levelLengths
      (if exception popped indent top flag then .yes .here else .no .here) afterPopV rest
      (afterPopEnv count popped indent flag,()) =
      .ok ((env,()),.stmt (if exception popped indent top flag then reinsertV else dedentV) :: rest) := by
  have count64 : count < 2^64 := by omega
  have popped64 : popped < 2^64 := by omega
  have subBound : count-1 < 5793 := by omega
  have sub64 : count-1 < 2^64 := by omega
  have sub := ofNat64_sub count 1 count64 positive
  have safe := safe_size_sub count 1 positive (by omega)
  have oneBits : (BitVec.ofNat 64 popped = (1#64)) ↔ popped=1 := by
    constructor
    · intro h
      have eq := congrArg BitVec.toNat h
      simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt popped64] using eq
    · rintro rfl; rfl
  rw [afterPop_shapeV,routePrepCode_shape,routeTestCode_shape]
  by_cases one : popped=1 <;> by_cases larger : top < indent <;> cases flag <;>
    simp (maxSteps := 1000000) [focusRun,focusReadRunV,routePrepCode,routeTestCode,exception,oneBits,one,larger,
      execWith,readAtom,Symbolic.eval,Symbolic.read,routeProtected,admitProtected,tabProtected,
      afterPopEnv,topFetch,levelLengths,
      Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Value.asBool,Value.asNat,
      unsigned_eq,unsigned_sub,unsigned_gt,unsigned_lt,sub,safe,subBound,u64,
      Nat.mod_eq_of_lt count64,Nat.mod_eq_of_lt popped64,Nat.mod_eq_of_lt sub64,Nat.mod_eq_of_lt top64,
      Nat.mod_eq_of_lt indent64,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> exact ⟨_,rfl⟩

#print axioms routing_execV
end S4Shape.V2.RootJoint.Indentation.Pop
