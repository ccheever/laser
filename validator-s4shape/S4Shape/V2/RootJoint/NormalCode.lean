import S4Shape.V2.RootJoint.ClearLoop
import S4Shape.V2.RootJoint.RefusedFinishPair
import Validator.Showcase.LexerCore.RootIndentScan.DedentSetup

-- @ref LLP 0002.003#118-s4-the-route — execute the literal clear-range initialization and remaining-top refusal-two selector.
namespace S4Shape.V2.RootJoint.Indentation.Normal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def clearRangeV : Stmt := right Pop.dedentV
def refusalV : Stmt := right (right (right clearRangeV))

def clearFirst : Stmt :=
Stmt.seq
  (Stmt.skip)
  (Stmt.seq
    (Stmt.assign "$rangeEnd249" (Expr.local "count@5214"))
    (Stmt.assign
      "j@7724"
      (Expr.lit
        (Value.bits (Width.w64) 0x0000000000000000#64))))

def clearSecond : Stmt :=
Stmt.assign
  "$rangeCursor250"
  (Expr.lit
    (Value.bits (Width.w64) 0x0000000000000000#64))

def clearThird : Stmt := Clear.loop

def refusalCode : Stmt :=
Stmt.ite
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
          { file := "lexer.lsr", line := 277, column := 31, inlineFrames := [] }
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
          { file := "lexer.lsr", line := 277, column := 24, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE"))
      (Stmt.seq
        (Stmt.load
          "$loadField257"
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
            { file := "lexer.lsr", line := 277, column := 24, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE"))
        (Stmt.skip))))
  (Expr.boolNot
    (Expr.binary
      (BinOp.eq)
      (Signedness.unsigned)
      (Expr.local "indent@6095")
      (Expr.local "$loadField257")))
  (Stmt.seq
    (Stmt.skip)
    (Stmt.assign
      "refusal@6753"
      (Expr.lit
        (Value.bits (Width.w32) 0x00000002#32))))
  (Stmt.skip)

theorem clear_shapeV : clearRangeV = .seq clearFirst (.seq clearSecond (.seq Clear.loop refusalV)) := rfl
theorem third_shapeV : clearThird=Clear.loop := rfl
theorem refusal_shapeV : refusalV=refusalCode := rfl

def clearEnvV (count : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("$rangeCursor250",u64 0),("j@7724",u64 0),("$rangeEnd249",u64 count),("count@5214",u64 count)]

def refusalEnvV (count indent top : Nat) : Hoare.CoreRules.Symbolic.Env :=
  ("$loadField257",u64 top)::refusalEnv count indent

def refusalAfterV (count indent top : Nat) : Hoare.CoreRules.Symbolic.Env :=
  if indent=top then refusalEnvV count indent top else ("refusal@6753",u32 2)::refusalEnvV count indent top

@[simp] private theorem declrangeCursor250 : shapeRoot.locals.find? (fun d => decide (d.name = "$rangeCursor250")) =
  some ⟨"$rangeCursor250",.int .w64 .unsigned .size,"$rangeCursor250"⟩ := rfl

@[simp] private theorem declrangeEnd249 : shapeRoot.locals.find? (fun d => decide (d.name = "$rangeEnd249")) =
  some ⟨"$rangeEnd249",.int .w64 .unsigned .size,"$rangeEnd249"⟩ := rfl

@[simp] private theorem declj7724 : shapeRoot.locals.find? (fun d => decide (d.name = "j@7724")) =
  some ⟨"j@7724",.int .w64 .unsigned .size,"j@7724"⟩ := rfl

@[simp] private theorem declloadField257 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField257")) =
  some ⟨"$loadField257",.int .w64 .unsigned .size,"$loadField257"⟩ := rfl

@[simp] private theorem declrefusal6753 : shapeRoot.locals.find? (fun d => decide (d.name = "refusal@6753")) =
  some ⟨"refusal@6753",.int .w32 .unsigned .machine,"refusal@6753"⟩ := rfl

theorem clear_setupV (count : Nat) (rest : List Task) :
    focusRun (focusReadRunV rangeSetupProtected levelLengths (fun _ _ _ => .error "no reads")) levelLengths
      clearSetupRoute clearRangeV rest ([("count@5214",u64 count)],()) =
      .ok ((clearEnvV count,()),.stmt Clear.loop :: .stmt refusalV :: rest) := by
  rw [clear_shapeV]
  simp [focusRun,focusReadRunV,clearSetupRoute,clearFirst,clearSecond,execWith,Symbolic.eval,Symbolic.read,
    rangeSetupProtected,routeProtected,admitProtected,tabProtected,clearEnvV,u64,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem refusal_execV (count indent top : Nat) (positive : 1≤count) (bound : count≤5793)
    (indent64 : indent<2^64) (top64 : top<2^64) :
    execWith (readAtom shapeRoot.locals refusalProtected levelLengths (topFetch count top))
      shapeRoot.locals refusalProtected levelLengths (refusalEnv count indent) refusalV = .ok (refusalAfterV count indent top,none) := by
  have count64 : count<2^64 := by omega
  have sub64 : count-1<2^64 := by omega
  have subBound : count-1<5793 := by omega
  have sub := ofNat64_sub count 1 count64 positive
  have safe := safe_size_sub count 1 positive (by omega)
  have bitsEqual : (BitVec.ofNat 64 indent=BitVec.ofNat 64 top) ↔ indent=top := by
    constructor
    · intro h
      have eq := congrArg BitVec.toNat h
      simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt indent64,Nat.mod_eq_of_lt top64] using eq
    · rintro rfl; rfl
  rw [refusal_shapeV]
  by_cases equal : indent=top <;>
    simp [refusalCode,execWith,readAtom,Symbolic.eval,Symbolic.read,refusalProtected,routeProtected,admitProtected,tabProtected,
      refusalEnv,refusalEnvV,refusalAfterV,topFetch,levelLengths,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,
      Option.toExcept,Value.asBool,Value.asNat,unsigned_eq,unsigned_sub,unsigned_lt,sub,safe,subBound,u64,u32,
      Nat.mod_eq_of_lt indent64,Nat.mod_eq_of_lt top64,Nat.mod_eq_of_lt sub64,bitsEqual,equal,
      Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms clear_setupV
#print axioms refusal_execV
end S4Shape.V2.RootJoint.Indentation.Normal
