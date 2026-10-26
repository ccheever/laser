import S4Shape.V2.RootJoint.PopAttribute

-- @ref LLP 0002.003#118-s4-the-route — finite literal pop-loop certificates preserve the source count rank and initialized reads.
namespace S4Shape.V2.RootJoint.Indentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def prepCode : Stmt :=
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
        { file := "lexer.lsr", line := 261, column := 31, inlineFrames := [] }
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
        { file := "lexer.lsr", line := 261, column := 24, inlineFrames := [] }
        "E_INDEX_OUT_OF_RANGE"))
    (Stmt.seq
      (Stmt.load
        "$loadField212"
        "levels"
        (Expr.binary
          (BinOp.sub)
          (Signedness.unsigned)
          (Expr.local "count@5214")
          (Expr.lit
            (Value.bits (Width.w64) 0x0000000000000001#64)))
        "indent"
        (Check.guard
          { file := "lexer.lsr", line := 261, column := 24, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE"))
      (Stmt.skip)))
theorem prep_shape : prep = prepCode := rfl

def testCode : Expr :=
Expr.binary
  (BinOp.lt)
  (Signedness.unsigned)
  (Expr.local "indent@6095")
  (Expr.local "$loadField212")
theorem test_shape : test = testCode := rfl

def annCode : LoopAnn :=
{ name := "while@7182",
  invariants := [{ proposition := Expr.andThen
                                    (Expr.orElse
                                      (Expr.boolNot
                                        (Expr.binary
                                          (BinOp.ge)
                                          (Signedness.unsigned)
                                          (Expr.local "count@5214")
                                          (Expr.lit
                                            (Value.bits
                                              (Width.w64)
                                              0x0000000000000001#64))))
                                      (Expr.lit
                                        (Value.bool true)))
                                    (Expr.orElse
                                      (Expr.boolNot
                                        (Expr.andThen
                                          (Expr.binary
                                            (BinOp.ge)
                                            (Signedness.unsigned)
                                            (Expr.local "count@5214")
                                            (Expr.lit
                                              (Value.bits
                                                (Width.w64)
                                                0x0000000000000001#64)))
                                          (Expr.binary
                                            (BinOp.le)
                                            (Signedness.unsigned)
                                            (Expr.local "count@5214")
                                            (Expr.local "saved_count@6571"))))
                                      (Expr.lit
                                        (Value.bool true))),
                   site := { file := "lexer.lsr", line := 261, column := 49, inlineFrames := [] } },
                 { proposition := Expr.andThen
                                    (Expr.andThen
                                      (Expr.binary
                                        (BinOp.ge)
                                        (Signedness.unsigned)
                                        (Expr.local "count@5214")
                                        (Expr.lit
                                          (Value.bits
                                            (Width.w64)
                                            0x0000000000000001#64)))
                                      (Expr.binary
                                        (BinOp.le)
                                        (Signedness.unsigned)
                                        (Expr.local "count@5214")
                                        (Expr.local "saved_count@6571")))
                                    (Expr.binary
                                      (BinOp.le)
                                      (Signedness.unsigned)
                                      (Expr.local "saved_count@6571")
                                      (Expr.lit
                                        (Value.bits
                                          (Width.w64)
                                          0x00000000000016a1#64))),
                   site := { file := "lexer.lsr", line := 261, column := 49, inlineFrames := [] } }],
  rank := Expr.local "count@5214",
  site := { file := "lexer.lsr", line := 261, column := 9, inlineFrames := [] },
  rankChecks := [{ proposition := Expr.lit
                                    (Value.bool true),
                   site := { file := "lexer.lsr", line := 261, column := 117, inlineFrames := [] } }],
  extraRanks := [],
  iterationInvariants := [] }
theorem ann_shape : ann = annCode := rfl

def bodyCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.seq
      (Stmt.seq
        (Stmt.skip)
        (Stmt.skip))
      (Stmt.seq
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
          { file := "lexer.lsr", line := 262, column := 36, inlineFrames := [] }
          "E_OVERFLOW")
        (Stmt.skip)))
    (Stmt.seq
      (Stmt.seq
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
          { file := "lexer.lsr", line := 262, column := 29, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE")
        (Stmt.load
          "$loadField217"
          "levels"
          (Expr.binary
            (BinOp.sub)
            (Signedness.unsigned)
            (Expr.local "count@5214")
            (Expr.lit
              (Value.bits
                (Width.w64)
                0x0000000000000001#64)))
          "attributes"
          (Check.guard
            { file := "lexer.lsr", line := 262, column := 29, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE")))
      (Stmt.seq
        (Stmt.skip)
        (Stmt.assign
          "only_attributes@7150"
          (Expr.local "$loadField217")))))
  (Stmt.seq
    (Stmt.seq
      (Stmt.seq
        (Stmt.skip)
        (Stmt.skip))
      (Stmt.seq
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
          { file := "lexer.lsr", line := 263, column := 11, inlineFrames := [] }
          "E_OVERFLOW")
        (Stmt.assign
          "count@5214"
          (Expr.binary
            (BinOp.sub)
            (Signedness.unsigned)
            (Expr.local "count@5214")
            (Expr.lit
              (Value.bits
                (Width.w64)
                0x0000000000000001#64))))))
    (Stmt.seq
      (Stmt.seq
        (Stmt.skip)
        (Stmt.skip))
      (Stmt.seq
        (Stmt.guard
          (Expr.safe
            (BinOp.add)
            (Signedness.unsigned)
            (Expr.local "popped@7117")
            (Expr.lit
              (Value.bits
                (Width.w64)
                0x0000000000000001#64))
            0
            9007199254740991)
          { file := "lexer.lsr", line := 264, column := 11, inlineFrames := [] }
          "E_OVERFLOW")
        (Stmt.assign
          "popped@7117"
          (Expr.binary
            (BinOp.add)
            (Signedness.unsigned)
            (Expr.local "popped@7117")
            (Expr.lit
              (Value.bits
                (Width.w64)
                0x0000000000000001#64)))))))
theorem body_shape : body = bodyCode := rfl

@[simp] private theorem declTop : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField212")) =
  some ⟨"$loadField212",.int .w64 .unsigned .size,"$loadField212"⟩ := rfl

def preparedV (count popped indent saved top : Nat) (flag : Bool) : Hoare.CoreRules.Symbolic.Env :=
  ("$loadField212",u64 top)::popTestEnv count popped indent saved flag

theorem prep_execV (count popped indent saved top : Nat) (flag : Bool)
    (positive : 1 ≤ count) (bound : count ≤ 5793) :
    execWith (readAtom shapeRoot.locals popProtected levelLengths (topFetch count top))
      shapeRoot.locals popProtected levelLengths (popTestEnv count popped indent saved flag) prep =
      .ok (preparedV count popped indent saved top flag,none) := by
  have count64 : count < 2^64 := by omega
  have sub64 : count-1 < 2^64 := by omega
  have inside : count-1 < 5793 := by omega
  have sub := ofNat64_sub count 1 count64 positive
  have safe := safe_size_sub count 1 positive (by omega)
  rw [prep_shape]
  simp (maxSteps := 1000000) [prepCode,execWith,readAtom,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,
    popProtected,tabProtected,levelLengths,topFetch,popTestEnv,preparedV,Ty.accepts,Width.bits,BEq.beq,
    instBEqWidth.beq,Value.asNat,Value.asBool,Option.toExcept,unsigned_sub,unsigned_lt,sub,safe,u64,
    BitVec.toNat_ofNat,Nat.mod_eq_of_lt sub64,inside,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem conditionV (count popped indent saved top : Nat) (flag : Bool)
    (indent64 : indent < 2^64) (top64 : top < 2^64) :
    Hoare.CoreRules.Symbolic.eval (preparedV count popped indent saved top flag) noLengths test =
      .ok (.bool (decide (indent < top))) := by
  rw [test_shape]
  simp [testCode,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,preparedV,popTestEnv,u64,
    Width.bits,unsigned_lt,BitVec.toNat_ofNat,Nat.mod_eq_of_lt indent64,Nat.mod_eq_of_lt top64,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms prep_execV
end S4Shape.V2.RootJoint.Indentation.Pop
