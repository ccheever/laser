import S4Shape.V2.RootJoint.ChangedCode

-- @ref LLP 0002.003#118-s4-the-route — finite checked top loads select the same literal push or pop branch.
namespace S4Shape.V2.RootJoint.Indentation.ChangeCode
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def pushPrepCode : Stmt :=
Stmt.seq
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
            (Value.bits (Width.w64) 0x0000000000000001#64))
          0
          9007199254740991)
        { file := "lexer.lsr", line := 253, column := 33, inlineFrames := [] }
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
        { file := "lexer.lsr", line := 253, column := 26, inlineFrames := [] }
        "E_INDEX_OUT_OF_RANGE"))
    (Stmt.seq
      (Stmt.load
        "$loadField188"
        "levels"
        (Expr.binary
          (BinOp.sub)
          (Signedness.unsigned)
          (Expr.local "count@5214")
          (Expr.lit
            (Value.bits (Width.w64) 0x0000000000000001#64)))
        "indent"
        (Check.guard
          { file := "lexer.lsr", line := 253, column := 26, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE"))
      (Stmt.skip)))
theorem pushPrep_code : pushPrep = pushPrepCode := rfl

def popPrepCode : Stmt :=
Stmt.seq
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
            (Value.bits (Width.w64) 0x0000000000000001#64))
          0
          9007199254740991)
        { file := "lexer.lsr", line := 258, column := 33, inlineFrames := [] }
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
        { file := "lexer.lsr", line := 258, column := 26, inlineFrames := [] }
        "E_INDEX_OUT_OF_RANGE"))
    (Stmt.seq
      (Stmt.load
        "$loadField204"
        "levels"
        (Expr.binary
          (BinOp.sub)
          (Signedness.unsigned)
          (Expr.local "count@5214")
          (Expr.lit
            (Value.bits (Width.w64) 0x0000000000000001#64)))
        "indent"
        (Check.guard
          { file := "lexer.lsr", line := 258, column := 26, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE"))
      (Stmt.skip)))
theorem popPrep_code : popPrep = popPrepCode := rfl

def pushBranchCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.seq
      (Stmt.seq
        (Stmt.skip)
        (Stmt.guard
          (Expr.binary
            (BinOp.lt)
            (Signedness.unsigned)
            (Expr.local "count@5214")
            (Expr.len "levels"))
          { file := "lexer.lsr", line := 254, column := 9, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE"))
      (Stmt.seq
        (Stmt.checkAccess
          "levels"
          (Expr.local "count@5214")
          ["indent"]
          true
          (Check.guard
            { file := "lexer.lsr", line := 254, column := 9, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE"))
        (Stmt.skip)))
    (Stmt.seq
      (Stmt.seq
        (Stmt.store
          "levels"
          (Expr.local "count@5214")
          "indent"
          (Expr.local "indent@6095")
          (Check.guard
            { file := "lexer.lsr", line := 254, column := 9, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE"))
        (Stmt.skip))
      (Stmt.seq
        (Stmt.guard
          (Expr.binary
            (BinOp.lt)
            (Signedness.unsigned)
            (Expr.local "count@5214")
            (Expr.len "levels"))
          { file := "lexer.lsr", line := 255, column := 9, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE")
        (Stmt.seq
          (Stmt.checkAccess
            "levels"
            (Expr.local "count@5214")
            ["attributes"]
            true
            (Check.guard
              { file := "lexer.lsr", line := 255, column := 9, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.skip)))))
  (Stmt.seq
    (Stmt.seq
      (Stmt.seq
        (Stmt.store
          "levels"
          (Expr.local "count@5214")
          "attributes"
          (Expr.lit (Value.bool true))
          (Check.guard
            { file := "lexer.lsr", line := 255, column := 9, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE"))
        (Stmt.skip))
      (Stmt.seq
        (Stmt.skip)
        (Stmt.seq
          (Stmt.guard
            (Expr.safe
              (BinOp.add)
              (Signedness.unsigned)
              (Expr.local "count@5214")
              (Expr.lit
                (Value.bits
                  (Width.w64)
                  0x0000000000000001#64))
              0
              9007199254740991)
            { file := "lexer.lsr", line := 256, column := 9, inlineFrames := [] }
            "E_OVERFLOW")
          (Stmt.assign
            "count@5214"
            (Expr.binary
              (BinOp.add)
              (Signedness.unsigned)
              (Expr.local "count@5214")
              (Expr.lit
                (Value.bits
                  (Width.w64)
                  0x0000000000000001#64)))))))
    (Stmt.seq
      (Stmt.seq
        (Stmt.skip)
        (Stmt.skip))
      (Stmt.seq
        (Stmt.skip)
        (Stmt.seq
          (Stmt.skip)
          (Stmt.call
            []
            "emit"
            [CallArg.buffer "toks",
             CallArg.value
               (Expr.lit
                 (Value.bits (Width.w32) 0x00000007#32)),
             CallArg.value (Expr.local "s@5117.base"),
             CallArg.value (Expr.local "s@5117.base"),
             CallArg.value
               (Expr.lit
                 (Value.bits
                   (Width.w64)
                   0x0000000000000001#64)),
             CallArg.inout
               ["s@5117.ntok", "s@5117.nref", "s@5117.depth", "s@5117.line", "s@5117.base", "s@5117.seen",
                "s@5117.first", "s@5117.second"]]
            { file := "lexer.lsr", line := 257, column := 9, inlineFrames := [] })))))
theorem pushBranch_code : pushBranch = pushBranchCode := rfl

@[simp] private theorem declBad : shapeRoot.locals.find? (fun d => decide (d.name = "bad_col@6782")) =
  some ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩ := rfl
@[simp] private theorem declTop1 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField188")) =
  some ⟨"$loadField188",.int .w64 .unsigned .size,"$loadField188"⟩ := rfl
@[simp] private theorem declTop2 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField204")) =
  some ⟨"$loadField204",.int .w64 .unsigned .size,"$loadField204"⟩ := rfl

def pushEnv (s : LexState) (count indent top finish pos : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("$loadField188",u64 top),("bad_col@6782",u32 1)] ++ equalEnv s count indent finish pos
def popEnv (s : LexState) (count indent top finish pos : Nat) : Hoare.CoreRules.Symbolic.Env :=
  ("$loadField204",u64 top)::pushEnv s count indent top finish pos

theorem push_admissionV (s : LexState) (count indent top finish pos : Nat) (rest : List Task)
    (flat : s.depth=0) (positive : 1 ≤ count) (cap : count ≤ 5793)
    (indent64 : indent < 2^64) (top64 : top < 2^64) (ordered : top < indent) :
    focusRun (focusReadRunV admitProtected levelLengths (topFetch count top)) levelLengths pushRoute
      Stages.afterSnapshot rest (equalEnv s count indent finish pos,()) =
      .ok ((pushEnv s count indent top finish pos,()),.stmt pushBranch :: afterIndentTasks rest) := by
  have count64 : count < 2^64 := by omega
  have subBound : count-1 < 5793 := by omega
  have sub64 : count-1 < 2^64 := by omega
  have sub := ofNat64_sub count 1 count64 positive
  have safe := safe_size_sub count 1 positive (by omega)
  simp (maxSteps := 1000000) [focusRun,focusReadRunV,pushRoute,full_shape,admission_shape,bad_shape,flat_shape,
    flat_prep,flat_cond,tab_shape,tab_prep,tab_cond,push_shape,push_cond,pushPrep_code,pushPrepCode,
    afterIndentTasks,execWith,readAtom,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,
    admitProtected,tabProtected,equalEnv,nestedEnv,pushEnv,popEnv,LexState.values,flat,topFetch,levelLengths,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Value.asBool,Value.asNat,
    unsigned_eq,unsigned_sub,unsigned_gt,unsigned_lt,sub,safe,subBound,u64,u32,
    Nat.mod_eq_of_lt indent64,Nat.mod_eq_of_lt count64,Nat.mod_eq_of_lt sub64,Nat.mod_eq_of_lt top64,
    ordered,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem pop_admissionV (s : LexState) (count indent top finish pos : Nat) (rest : List Task)
    (flat : s.depth=0) (positive : 1 ≤ count) (cap : count ≤ 5793)
    (indent64 : indent < 2^64) (top64 : top < 2^64) (ordered : indent < top) :
    focusRun (focusReadRunV admitProtected levelLengths (topFetch count top)) levelLengths popRoute
      Stages.afterSnapshot rest (equalEnv s count indent finish pos,()) =
      .ok ((popEnv s count indent top finish pos,()),.stmt popBranch :: afterIndentTasks rest) := by
  have count64 : count < 2^64 := by omega
  have subBound : count-1 < 5793 := by omega
  have sub64 : count-1 < 2^64 := by omega
  have sub := ofNat64_sub count 1 count64 positive
  have safe := safe_size_sub count 1 positive (by omega)
  have notLarger : ¬ top < indent := by omega
  simp (maxSteps := 1000000) [focusRun,focusReadRunV,popRoute,full_shape,admission_shape,bad_shape,flat_shape,
    flat_prep,flat_cond,tab_shape,tab_prep,tab_cond,push_shape,push_cond,pushPrep_code,pushPrepCode,pop_shape,pop_cond,popPrep_code,popPrepCode,
    afterIndentTasks,execWith,readAtom,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,
    admitProtected,tabProtected,equalEnv,nestedEnv,pushEnv,popEnv,LexState.values,flat,topFetch,levelLengths,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Value.asBool,Value.asNat,
    unsigned_eq,unsigned_sub,unsigned_gt,unsigned_lt,sub,safe,subBound,u64,u32,
    Nat.mod_eq_of_lt indent64,Nat.mod_eq_of_lt count64,Nat.mod_eq_of_lt sub64,Nat.mod_eq_of_lt top64,
    ordered,notLarger,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms push_admissionV
#print axioms pop_admissionV
end S4Shape.V2.RootJoint.Indentation.ChangeCode
