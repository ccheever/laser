import Validator.Showcase.LexerCore.RootSplit.Contracts

/-!
[observed] Exact scalar subtrees and declaration lookups of the frozen root.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — keep normalization local to the physical-line slice.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical
open RootSplit
def lineInit : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.assign
      "$compoundPlace48"
      (Expr.local "s@5117.line"))
    (Stmt.seq
      (Stmt.assign
        "$assignmentRhs49"
        (Expr.lit
          (Value.bits (Width.w32) 0x00000001#32)))
      (Stmt.guard
        (Expr.safe
          (BinOp.add)
          (Signedness.unsigned)
          (Expr.local "$compoundPlace48")
          (Expr.local "$assignmentRhs49")
          0
          4294967295)
        { file := "lexer.lsr", line := 205, column := 5, inlineFrames := [] }
        "E_OVERFLOW")))
  (Stmt.seq
    (Stmt.assign
      "s@5117.line"
      (Expr.binary
        (BinOp.add)
        (Signedness.unsigned)
        (Expr.local "$compoundPlace48")
        (Expr.local "$assignmentRhs49")))
    (Stmt.seq
      (Stmt.assign
        "$initializer50"
        (Expr.local "s@5117.base"))
      (Stmt.assign
        "physical_end@5453"
        (Expr.local "$initializer50"))))

def physicalPrep : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.assign "$lhs51" (Expr.local "physical_end@5453"))
    (Stmt.assign "$rhs52" (Expr.local "n@4773")))
  (Stmt.seq
    (Stmt.assign
      "$shortCircuitLeft53"
      (Expr.binary
        (BinOp.lt)
        (Signedness.unsigned)
        (Expr.local "$lhs51")
        (Expr.local "$rhs52")))
    (Stmt.seq
      (Stmt.assign
        "$shortCircuitResult54"
        (Expr.local "$shortCircuitLeft53"))
      (Stmt.ite
        (Stmt.skip)
        (Expr.local "$shortCircuitLeft53")
        (Stmt.seq
          (Stmt.seq
            (Stmt.assign
              "$index55"
              (Expr.local "physical_end@5453"))
            (Stmt.seq
              (Stmt.guard
                (Expr.binary
                  (BinOp.lt)
                  (Signedness.unsigned)
                  (Expr.local "$index55")
                  (Expr.len "b"))
                { file := "lexer.lsr", line := 207, column := 31, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE")
              (Stmt.load
                "$loadField56"
                "b"
                (Expr.local "$index55")
                "value"
                (Check.guard
                  { file := "lexer.lsr", line := 207, column := 31, inlineFrames := [] }
                  "E_INDEX_OUT_OF_RANGE"))))
          (Stmt.seq
            (Stmt.assign
              "$equalityLeft57"
              (Expr.local "$loadField56"))
            (Stmt.seq
              (Stmt.assign
                "$equalityRight58"
                (Expr.lit
                  (Value.bits (Width.w8) 0x0a#8)))
              (Stmt.assign
                "$shortCircuitResult54"
                (Expr.boolNot
                  (Expr.andThen
                    (Expr.lit (Value.bool true))
                    (Expr.binary
                      (BinOp.eq)
                      (Signedness.unsigned)
                      (Expr.local "$equalityLeft57")
                      (Expr.local "$equalityRight58"))))))))
        (Stmt.skip))))

def physicalCond : Expr :=
Expr.local "$shortCircuitResult54"

def physicalAnn : LoopAnn :=
{ name := "while@5479",
  invariants := [{ proposition := Expr.andThen
                                    (Expr.andThen
                                      (Expr.lit
                                        (Value.bool true))
                                      (Expr.lit
                                        (Value.bool true)))
                                    (Expr.orElse
                                      (Expr.boolNot
                                        (Expr.binary
                                          (BinOp.le)
                                          (Signedness.unsigned)
                                          (Expr.local "physical_end@5453")
                                          (Expr.local "n@4773")))
                                      (Expr.andThen
                                        (Expr.lit
                                          (Value.bool true))
                                        (Expr.lit
                                          (Value.bool true)))),
                   site := { file := "lexer.lsr", line := 207, column := 53, inlineFrames := [] } },
                 { proposition := Expr.andThen
                                    (Expr.binary
                                      (BinOp.le)
                                      (Signedness.unsigned)
                                      (Expr.local "physical_end@5453")
                                      (Expr.local "n@4773"))
                                    (Expr.binary
                                      (BinOp.le)
                                      (Signedness.unsigned)
                                      (Expr.local "n@4773")
                                      (Expr.len "b")),
                   site := { file := "lexer.lsr", line := 207, column := 53, inlineFrames := [] } }],
  rank := Expr.binary
            (BinOp.sub)
            (Signedness.unsigned)
            (Expr.local "n@4773")
            (Expr.local "physical_end@5453"),
  site := { file := "lexer.lsr", line := 207, column := 5, inlineFrames := [] },
  rankChecks := [{ proposition := Expr.andThen
                                    (Expr.andThen
                                      (Expr.lit
                                        (Value.bool true))
                                      (Expr.lit
                                        (Value.bool true)))
                                    (Expr.safe
                                      (BinOp.sub)
                                      (Signedness.unsigned)
                                      (Expr.local "n@4773")
                                      (Expr.local "physical_end@5453")
                                      0
                                      9007199254740991),
                   site := { file := "lexer.lsr", line := 207, column := 97, inlineFrames := [] } }],
  extraRanks := [],
  iterationInvariants := [] }

def physicalBody : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.assign
      "$compoundPlace59"
      (Expr.local "physical_end@5453"))
    (Stmt.assign
      "$assignmentRhs60"
      (Expr.lit
        (Value.bits (Width.w64) 0x0000000000000001#64))))
  (Stmt.seq
    (Stmt.guard
      (Expr.safe
        (BinOp.add)
        (Signedness.unsigned)
        (Expr.local "$compoundPlace59")
        (Expr.local "$assignmentRhs60")
        0
        9007199254740991)
      { file := "lexer.lsr", line := 208, column := 7, inlineFrames := [] }
      "E_OVERFLOW")
    (Stmt.assign
      "physical_end@5453"
      (Expr.binary
        (BinOp.add)
        (Signedness.unsigned)
        (Expr.local "$compoundPlace59")
        (Expr.local "$assignmentRhs60"))))

def nextSetup : Stmt :=
Stmt.seq
  (Stmt.ite
    (Stmt.seq
      (Stmt.assign
        "$lhs62"
        (Expr.local "physical_end@5453"))
      (Stmt.assign "$rhs63" (Expr.local "n@4773")))
    (Expr.binary
      (BinOp.lt)
      (Signedness.unsigned)
      (Expr.local "$lhs62")
      (Expr.local "$rhs63"))
    (Stmt.seq
      (Stmt.seq
        (Stmt.assign
          "$lhs64"
          (Expr.local "physical_end@5453"))
        (Stmt.assign
          "$rhs65"
          (Expr.lit
            (Value.bits
              (Width.w64)
              0x0000000000000001#64))))
      (Stmt.seq
        (Stmt.guard
          (Expr.safe
            (BinOp.add)
            (Signedness.unsigned)
            (Expr.local "$lhs64")
            (Expr.local "$rhs65")
            0
            9007199254740991)
          { file := "lexer.lsr", line := 211, column := 7, inlineFrames := [] }
          "E_OVERFLOW")
        (Stmt.assign
          "$ifResult61"
          (Expr.binary
            (BinOp.add)
            (Signedness.unsigned)
            (Expr.local "$lhs64")
            (Expr.local "$rhs65")))))
    (Stmt.assign "$ifResult61" (Expr.local "n@4773")))
  (Stmt.assign "$initializer66" (Expr.local "$ifResult61"))

def callSetup : Stmt :=
Stmt.seq
  (Stmt.assign "next@5638" (Expr.local "$initializer66"))
  (Stmt.seq
    (Stmt.assign
      "$callArgument67"
      (Expr.local "s@5117.base"))
    (Stmt.assign
      "$callArgument68"
      (Expr.local "physical_end@5453")))

def trimCall : Stmt :=
Stmt.call
  ["$callResult69"]
  "trimmed_end"
  [CallArg.buffer "b",
   CallArg.value (Expr.local "$callArgument67"),
   CallArg.value (Expr.local "$callArgument68")]
  { file := "lexer.lsr", line := 215, column := 15, inlineFrames := [] }

def endSetup : Stmt :=
Stmt.seq
  (Stmt.assign
    "$initializer70"
    (Expr.local "$callResult69"))
  (Stmt.assign "end@5725" (Expr.local "$initializer70"))

def posSetup : Stmt :=
Stmt.seq
  (Stmt.assign "$initializer71" (Expr.local "s@5117.base"))
  (Stmt.seq
    (Stmt.assign "pos@5780" (Expr.local "$initializer71"))
    (Stmt.assign
      "$initializer72"
      (Expr.lit (Value.bool false))))

def tabSetup : Stmt :=
Stmt.assign "tab@5805" (Expr.local "$initializer72")

def spacePrep : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.assign "$lhs73" (Expr.local "pos@5780"))
    (Stmt.assign "$rhs74" (Expr.local "end@5725")))
  (Stmt.seq
    (Stmt.assign
      "$shortCircuitLeft75"
      (Expr.binary
        (BinOp.lt)
        (Signedness.unsigned)
        (Expr.local "$lhs73")
        (Expr.local "$rhs74")))
    (Stmt.seq
      (Stmt.assign
        "$shortCircuitResult76"
        (Expr.local "$shortCircuitLeft75"))
      (Stmt.ite
        (Stmt.skip)
        (Expr.local "$shortCircuitLeft75")
        (Stmt.seq
          (Stmt.seq
            (Stmt.seq
              (Stmt.assign
                "$index77"
                (Expr.local "pos@5780"))
              (Stmt.guard
                (Expr.binary
                  (BinOp.lt)
                  (Signedness.unsigned)
                  (Expr.local "$index77")
                  (Expr.len "b"))
                { file := "lexer.lsr", line := 218, column := 30, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))
            (Stmt.seq
              (Stmt.load
                "$loadField78"
                "b"
                (Expr.local "$index77")
                "value"
                (Check.guard
                  { file := "lexer.lsr", line := 218, column := 30, inlineFrames := [] }
                  "E_INDEX_OUT_OF_RANGE"))
              (Stmt.seq
                (Stmt.assign
                  "$eagerPredicateArgument79"
                  (Expr.local "$loadField78"))
                (Stmt.fact
                  { name := "eager predicate expansion: 30d5dc1557a6",
                    proposition := Expr.lit
                                     (Value.bool true),
                    origin := Origin.source,
                    site := { file := "scan.lsr",
                              line := 20,
                              column := 4,
                              inlineFrames := ["space at ⟨\"lexer.lsr\", 218, 24, []⟩"] } }))))
          (Stmt.seq
            (Stmt.seq
              (Stmt.assign
                "$equalityLeft80"
                (Expr.local "$eagerPredicateArgument79"))
              (Stmt.seq
                (Stmt.assign
                  "$equalityRight81"
                  (Expr.lit
                    (Value.bits (Width.w8) 0x20#8)))
                (Stmt.assign
                  "$shortCircuitLeft82"
                  (Expr.andThen
                    (Expr.lit (Value.bool true))
                    (Expr.binary
                      (BinOp.eq)
                      (Signedness.unsigned)
                      (Expr.local "$equalityLeft80")
                      (Expr.local "$equalityRight81"))))))
            (Stmt.seq
              (Stmt.assign
                "$shortCircuitResult83"
                (Expr.local "$shortCircuitLeft82"))
              (Stmt.seq
                (Stmt.ite
                  (Stmt.skip)
                  (Expr.local "$shortCircuitLeft82")
                  (Stmt.skip)
                  (Stmt.seq
                    (Stmt.assign
                      "$equalityLeft84"
                      (Expr.local "$eagerPredicateArgument79"))
                    (Stmt.seq
                      (Stmt.assign
                        "$equalityRight85"
                        (Expr.lit
                          (Value.bits (Width.w8) 0x09#8)))
                      (Stmt.assign
                        "$shortCircuitResult83"
                        (Expr.andThen
                          (Expr.lit (Value.bool true))
                          (Expr.binary
                            (BinOp.eq)
                            (Signedness.unsigned)
                            (Expr.local "$equalityLeft84")
                            (Expr.local "$equalityRight85")))))))
                (Stmt.assign
                  "$shortCircuitResult76"
                  (Expr.local "$shortCircuitResult83"))))))
        (Stmt.skip))))

def spaceCond : Expr :=
Expr.local "$shortCircuitResult76"

def spaceAnn : LoopAnn :=
{ name := "while@5821",
  invariants := [{ proposition := Expr.andThen
                                    (Expr.andThen
                                      (Expr.lit
                                        (Value.bool true))
                                      (Expr.lit
                                        (Value.bool true)))
                                    (Expr.orElse
                                      (Expr.boolNot
                                        (Expr.binary
                                          (BinOp.le)
                                          (Signedness.unsigned)
                                          (Expr.local "pos@5780")
                                          (Expr.local "end@5725")))
                                      (Expr.andThen
                                        (Expr.lit
                                          (Value.bool true))
                                        (Expr.lit
                                          (Value.bool true)))),
                   site := { file := "lexer.lsr", line := 218, column := 38, inlineFrames := [] } },
                 { proposition := Expr.andThen
                                    (Expr.binary
                                      (BinOp.le)
                                      (Signedness.unsigned)
                                      (Expr.local "pos@5780")
                                      (Expr.local "end@5725"))
                                    (Expr.binary
                                      (BinOp.le)
                                      (Signedness.unsigned)
                                      (Expr.local "end@5725")
                                      (Expr.len "b")),
                   site := { file := "lexer.lsr", line := 218, column := 38, inlineFrames := [] } }],
  rank := Expr.binary
            (BinOp.sub)
            (Signedness.unsigned)
            (Expr.local "end@5725")
            (Expr.local "pos@5780"),
  site := { file := "lexer.lsr", line := 218, column := 5, inlineFrames := [] },
  rankChecks := [{ proposition := Expr.andThen
                                    (Expr.andThen
                                      (Expr.lit
                                        (Value.bool true))
                                      (Expr.lit
                                        (Value.bool true)))
                                    (Expr.safe
                                      (BinOp.sub)
                                      (Signedness.unsigned)
                                      (Expr.local "end@5725")
                                      (Expr.local "pos@5780")
                                      0
                                      9007199254740991),
                   site := { file := "lexer.lsr", line := 218, column := 77, inlineFrames := [] } }],
  extraRanks := [],
  iterationInvariants := [] }

def spaceBody : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.ite
      (Stmt.seq
        (Stmt.seq
          (Stmt.assign "$index86" (Expr.local "pos@5780"))
          (Stmt.guard
            (Expr.binary
              (BinOp.lt)
              (Signedness.unsigned)
              (Expr.local "$index86")
              (Expr.len "b"))
            { file := "lexer.lsr", line := 219, column := 10, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE"))
        (Stmt.seq
          (Stmt.load
            "$loadField87"
            "b"
            (Expr.local "$index86")
            "value"
            (Check.guard
              { file := "lexer.lsr", line := 219, column := 10, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.assign
              "$equalityLeft88"
              (Expr.local "$loadField87"))
            (Stmt.assign
              "$equalityRight89"
              (Expr.lit
                (Value.bits (Width.w8) 0x09#8))))))
      (Expr.andThen
        (Expr.lit (Value.bool true))
        (Expr.binary
          (BinOp.eq)
          (Signedness.unsigned)
          (Expr.local "$equalityLeft88")
          (Expr.local "$equalityRight89")))
      (Stmt.seq
        (Stmt.assign
          "$assignmentRhs90"
          (Expr.lit (Value.bool true)))
        (Stmt.assign
          "tab@5805"
          (Expr.local "$assignmentRhs90")))
      (Stmt.skip))
    (Stmt.assign
      "$compoundPlace91"
      (Expr.local "pos@5780")))
  (Stmt.seq
    (Stmt.assign
      "$assignmentRhs92"
      (Expr.lit
        (Value.bits (Width.w64) 0x0000000000000001#64)))
    (Stmt.seq
      (Stmt.guard
        (Expr.safe
          (BinOp.add)
          (Signedness.unsigned)
          (Expr.local "$compoundPlace91")
          (Expr.local "$assignmentRhs92")
          0
          9007199254740991)
        { file := "lexer.lsr", line := 222, column := 7, inlineFrames := [] }
        "E_OVERFLOW")
      (Stmt.assign
        "pos@5780"
        (Expr.binary
          (BinOp.add)
          (Signedness.unsigned)
          (Expr.local "$compoundPlace91")
          (Expr.local "$assignmentRhs92")))))

def blankBranch : Stmt :=
Stmt.ite
  (Stmt.seq
    (Stmt.seq
      (Stmt.assign
        "$equalityLeft93"
        (Expr.local "pos@5780"))
      (Stmt.assign
        "$equalityRight94"
        (Expr.local "end@5725")))
    (Stmt.seq
      (Stmt.assign
        "$shortCircuitLeft95"
        (Expr.andThen
          (Expr.lit (Value.bool true))
          (Expr.binary
            (BinOp.eq)
            (Signedness.unsigned)
            (Expr.local "$equalityLeft93")
            (Expr.local "$equalityRight94"))))
      (Stmt.seq
        (Stmt.assign
          "$shortCircuitResult96"
          (Expr.local "$shortCircuitLeft95"))
        (Stmt.ite
          (Stmt.skip)
          (Expr.local "$shortCircuitLeft95")
          (Stmt.skip)
          (Stmt.seq
            (Stmt.seq
              (Stmt.seq
                (Stmt.assign
                  "$index97"
                  (Expr.local "pos@5780"))
                (Stmt.guard
                  (Expr.binary
                    (BinOp.lt)
                    (Signedness.unsigned)
                    (Expr.local "$index97")
                    (Expr.len "b"))
                  { file := "lexer.lsr", line := 224, column := 22, inlineFrames := [] }
                  "E_INDEX_OUT_OF_RANGE"))
              (Stmt.seq
                (Stmt.load
                  "$loadField98"
                  "b"
                  (Expr.local "$index97")
                  "value"
                  (Check.guard
                    { file := "lexer.lsr", line := 224, column := 22, inlineFrames := [] }
                    "E_INDEX_OUT_OF_RANGE"))
                (Stmt.assign
                  "$equalityLeft99"
                  (Expr.local "$loadField98"))))
            (Stmt.seq
              (Stmt.seq
                (Stmt.assign
                  "$equalityRight100"
                  (Expr.lit
                    (Value.bits (Width.w8) 0x2f#8)))
                (Stmt.assign
                  "$shortCircuitLeft101"
                  (Expr.andThen
                    (Expr.lit (Value.bool true))
                    (Expr.binary
                      (BinOp.eq)
                      (Signedness.unsigned)
                      (Expr.local "$equalityLeft99")
                      (Expr.local "$equalityRight100")))))
              (Stmt.seq
                (Stmt.assign
                  "$shortCircuitResult102"
                  (Expr.local "$shortCircuitLeft101"))
                (Stmt.seq
                  (Stmt.ite
                    (Stmt.skip)
                    (Expr.local "$shortCircuitLeft101")
                    (Stmt.seq
                      (Stmt.seq
                        (Stmt.seq
                          (Stmt.assign
                            "$lhs103"
                            (Expr.local "pos@5780"))
                          (Stmt.assign
                            "$rhs104"
                            (Expr.lit
                              (Value.bits
                                (Width.w64)
                                0x0000000000000001#64))))
                        (Stmt.seq
                          (Stmt.guard
                            (Expr.safe
                              (BinOp.add)
                              (Signedness.unsigned)
                              (Expr.local "$lhs103")
                              (Expr.local "$rhs104")
                              0
                              9007199254740991)
                            { file := "lexer.lsr", line := 224, column := 44, inlineFrames := [] }
                            "E_OVERFLOW")
                          (Stmt.assign
                            "$callArgument105"
                            (Expr.binary
                              (BinOp.add)
                              (Signedness.unsigned)
                              (Expr.local "$lhs103")
                              (Expr.local "$rhs104")))))
                      (Stmt.seq
                        (Stmt.seq
                          (Stmt.call
                            ["$callResult106"]
                            "at"
                            [CallArg.buffer "b",
                             CallArg.value
                               (Expr.local "$callArgument105")]
                            { file := "lexer.lsr", line := 224, column := 38, inlineFrames := [] })
                          (Stmt.assign
                            "$equalityLeft107"
                            (Expr.local "$callResult106")))
                        (Stmt.seq
                          (Stmt.assign
                            "$equalityRight108"
                            (Expr.lit
                              (Value.bits
                                (Width.w8)
                                0x2f#8)))
                          (Stmt.assign
                            "$shortCircuitResult102"
                            (Expr.andThen
                              (Expr.lit (Value.bool true))
                              (Expr.binary
                                (BinOp.eq)
                                (Signedness.unsigned)
                                (Expr.local "$equalityLeft107")
                                (Expr.local "$equalityRight108")))))))
                    (Stmt.skip))
                  (Stmt.assign
                    "$shortCircuitResult96"
                    (Expr.local "$shortCircuitResult102"))))))))))
  (Expr.local "$shortCircuitResult96")
  (Stmt.seq
    (Stmt.assign
      "$assignmentRhs109"
      (Expr.local "next@5638"))
    (Stmt.seq
      (Stmt.assign
        "s@5117.base"
        (Expr.local "$assignmentRhs109"))
      (Stmt.continueLoop)))
  (Stmt.skip)

def indentSetup : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.assign "$lhs110" (Expr.local "pos@5780"))
    (Stmt.assign "$rhs111" (Expr.local "s@5117.base")))
  (Stmt.seq
    (Stmt.guard
      (Expr.safe
        (BinOp.sub)
        (Signedness.unsigned)
        (Expr.local "$lhs110")
        (Expr.local "$rhs111")
        0
        9007199254740991)
      { file := "lexer.lsr", line := 228, column := 18, inlineFrames := [] }
      "E_OVERFLOW")
    (Stmt.assign
      "$initializer112"
      (Expr.binary
        (BinOp.sub)
        (Signedness.unsigned)
        (Expr.local "$lhs110")
        (Expr.local "$rhs111"))))

def outerPrep : Stmt :=
Stmt.seq
  (Stmt.assign "$lhs46" (Expr.local "s@5117.base"))
  (Stmt.assign "$rhs47" (Expr.local "n@4773"))

def outerCond : Expr :=
Expr.binary
  (BinOp.lt)
  (Signedness.unsigned)
  (Expr.local "$lhs46")
  (Expr.local "$rhs47")

def outerAnn : LoopAnn :=
{ name := "while@5308",
  invariants := [{ proposition := Expr.andThen
                                    (Expr.andThen
                                      (Expr.lit
                                        (Value.bool true))
                                      (Expr.lit
                                        (Value.bool true)))
                                    (Expr.orElse
                                      (Expr.boolNot
                                        (Expr.binary
                                          (BinOp.le)
                                          (Signedness.unsigned)
                                          (Expr.local "s@5117.base")
                                          (Expr.local "n@4773")))
                                      (Expr.andThen
                                        (Expr.lit
                                          (Value.bool true))
                                        (Expr.lit
                                          (Value.bool true)))),
                   site := { file := "lexer.lsr", line := 204, column := 20, inlineFrames := [] } },
                 { proposition := Expr.andThen
                                    (Expr.binary
                                      (BinOp.le)
                                      (Signedness.unsigned)
                                      (Expr.local "s@5117.base")
                                      (Expr.local "n@4773"))
                                    (Expr.binary
                                      (BinOp.le)
                                      (Signedness.unsigned)
                                      (Expr.local "n@4773")
                                      (Expr.lit
                                        (Value.bits
                                          (Width.w64)
                                          0x0000000000fffffe#64))),
                   site := { file := "lexer.lsr", line := 204, column := 20, inlineFrames := [] } },
                 { proposition := Expr.andThen
                                    (Expr.andThen
                                      (Expr.lit
                                        (Value.bool true))
                                      (Expr.lit
                                        (Value.bool true)))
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
                                      (Expr.andThen
                                        (Expr.lit
                                          (Value.bool true))
                                        (Expr.lit
                                          (Value.bool true)))),
                   site := { file := "lexer.lsr", line := 204, column := 59, inlineFrames := [] } },
                 { proposition := Expr.andThen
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
                                      (Expr.lit
                                        (Value.bits
                                          (Width.w64)
                                          0x00000000000016a1#64))),
                   site := { file := "lexer.lsr", line := 204, column := 59, inlineFrames := [] } }],
  rank := Expr.binary
            (BinOp.sub)
            (Signedness.unsigned)
            (Expr.local "n@4773")
            (Expr.local "s@5117.base"),
  site := { file := "lexer.lsr", line := 204, column := 3, inlineFrames := [] },
  rankChecks := [{ proposition := Expr.andThen
                                    (Expr.andThen
                                      (Expr.lit
                                        (Value.bool true))
                                      (Expr.lit
                                        (Value.bool true)))
                                    (Expr.safe
                                      (BinOp.sub)
                                      (Signedness.unsigned)
                                      (Expr.local "n@4773")
                                      (Expr.local "s@5117.base")
                                      0
                                      9007199254740991),
                   site := { file := "lexer.lsr", line := 204, column := 97, inlineFrames := [] } }],
  extraRanks := [],
  iterationInvariants := [] }

def physicalLoop : Stmt := .while physicalPrep physicalCond physicalAnn physicalBody
def spaceLoop : Stmt := .while spacePrep spaceCond spaceAnn spaceBody

theorem front_shape : left body =
    .seq (.seq lineInit (.seq (.seq physicalLoop nextSetup) callSetup))
      (.seq (.seq (.seq trimCall endSetup) posSetup)
        (.seq (.seq tabSetup (.seq spaceLoop blankBranch)) indentSetup)) := rfl

theorem outer_prep : prep = outerPrep := rfl
theorem outer_cond : condition = outerCond := rfl
theorem outer_ann : annotation = outerAnn := rfl

end Validator.Showcase.FragmentV1.Lexer.RootPhysical
