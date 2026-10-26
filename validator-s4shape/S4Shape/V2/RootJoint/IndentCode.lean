import S4Shape.V2.RootJoint.ScalarPair
import Validator.Showcase.LexerCore.RootIndentScan.TabStep

-- @ref LLP 0002.003#118-s4-the-route — quote finite literal indentation and classification subtrees without reducing the optimizer.
namespace S4Shape.V2.RootJoint.Indentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open RootMemory RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def indentation : Stmt := left Stages.afterSnapshot
def flags : Stmt := left (right Stages.afterSnapshot)
def scanConditional : Stmt := left (left (right (right Stages.afterSnapshot)))

def indentationCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.skip)
    (Stmt.seq
      (Stmt.assign
        "bad_col@6782"
        (Expr.lit
          (Value.bits (Width.w32) 0x00000001#32)))
      (Stmt.ite
        (Stmt.seq
          (Stmt.skip)
          (Stmt.skip))
        (Expr.binary
          (BinOp.eq)
          (Signedness.unsigned)
          (Expr.local "s@5117.depth")
          (Expr.lit
            (Value.bits (Width.w64) 0x0000000000000000#64)))
        (Stmt.ite
          (Stmt.skip)
          (Expr.local "tab@5805")
          (Stmt.seq
            (Stmt.skip)
            (Stmt.assign
              "refusal@6753"
              (Expr.lit
                (Value.bits (Width.w32) 0x00000001#32))))
          (Stmt.ite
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
                        (Value.bits
                          (Width.w64)
                          0x0000000000000001#64)))
                    "indent"
                    (Check.guard
                      { file := "lexer.lsr", line := 253, column := 26, inlineFrames := [] }
                      "E_INDEX_OUT_OF_RANGE"))
                  (Stmt.skip))))
            (Expr.binary
              (BinOp.gt)
              (Signedness.unsigned)
              (Expr.local "indent@6095")
              (Expr.local "$loadField188"))
            (Stmt.seq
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
                             (Value.bits
                               (Width.w32)
                               0x00000007#32)),
                         CallArg.value
                           (Expr.local "s@5117.base"),
                         CallArg.value
                           (Expr.local "s@5117.base"),
                         CallArg.value
                           (Expr.lit
                             (Value.bits
                               (Width.w64)
                               0x0000000000000001#64)),
                         CallArg.inout
                           ["s@5117.ntok", "s@5117.nref", "s@5117.depth", "s@5117.line", "s@5117.base", "s@5117.seen",
                            "s@5117.first", "s@5117.second"]]
                        { file := "lexer.lsr", line := 257, column := 9, inlineFrames := [] }))))))
            (Stmt.ite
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
                          (Value.bits
                            (Width.w64)
                            0x0000000000000001#64)))
                      "indent"
                      (Check.guard
                        { file := "lexer.lsr", line := 258, column := 26, inlineFrames := [] }
                        "E_INDEX_OUT_OF_RANGE"))
                    (Stmt.skip))))
              (Expr.binary
                (BinOp.lt)
                (Signedness.unsigned)
                (Expr.local "indent@6095")
                (Expr.local "$loadField204"))
              (Stmt.seq
                (Stmt.seq
                  (Stmt.skip)
                  (Stmt.seq
                    (Stmt.assign
                      "popped@7117"
                      (Expr.lit
                        (Value.bits
                          (Width.w64)
                          0x0000000000000000#64)))
                    (Stmt.skip)))
                (Stmt.seq
                  (Stmt.assign
                    "only_attributes@7150"
                    (Expr.lit (Value.bool false)))
                  (Stmt.seq
                    (Stmt.while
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
                                  (Value.bits
                                    (Width.w64)
                                    0x0000000000000001#64)))
                              "indent"
                              (Check.guard
                                { file := "lexer.lsr", line := 261, column := 24, inlineFrames := [] }
                                "E_INDEX_OUT_OF_RANGE"))
                            (Stmt.skip))))
                      (Expr.binary
                        (BinOp.lt)
                        (Signedness.unsigned)
                        (Expr.local "indent@6095")
                        (Expr.local "$loadField212"))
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
                                                                  (Expr.local
                                                                    "count@5214")
                                                                  (Expr.lit
                                                                    (Value.bits
                                                                      (Width.w64)
                                                                      0x0000000000000001#64)))
                                                                (Expr.binary
                                                                  (BinOp.le)
                                                                  (Signedness.unsigned)
                                                                  (Expr.local
                                                                    "count@5214")
                                                                  (Expr.local
                                                                    "saved_count@6571"))))
                                                            (Expr.lit
                                                              (Value.bool true))),
                                         site := { file := "lexer.lsr",
                                                   line := 261,
                                                   column := 49,
                                                   inlineFrames := [] } },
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
                                                              (Expr.local
                                                                "saved_count@6571")))
                                                          (Expr.binary
                                                            (BinOp.le)
                                                            (Signedness.unsigned)
                                                            (Expr.local
                                                              "saved_count@6571")
                                                            (Expr.lit
                                                              (Value.bits
                                                                (Width.w64)
                                                                0x00000000000016a1#64))),
                                         site := { file := "lexer.lsr",
                                                   line := 261,
                                                   column := 49,
                                                   inlineFrames := [] } }],
                        rank := Expr.local "count@5214",
                        site := { file := "lexer.lsr", line := 261, column := 9, inlineFrames := [] },
                        rankChecks := [{ proposition := Expr.lit
                                                          (Value.bool true),
                                         site := { file := "lexer.lsr",
                                                   line := 261,
                                                   column := 117,
                                                   inlineFrames := [] } }],
                        extraRanks := [],
                        iterationInvariants := [] }
                      (Stmt.seq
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
                                      0x0000000000000001#64)))))))))
                    (Stmt.ite
                      (Stmt.seq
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
                                  (Value.bits
                                    (Width.w64)
                                    0x0000000000000001#64)))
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
                              (Stmt.skip)))))
                      (Expr.local "$shortCircuitResult234")
                      (Stmt.seq
                        (Stmt.seq
                          (Stmt.seq
                            (Stmt.skip)
                            (Stmt.seq
                              (Stmt.guard
                                (Expr.binary
                                  (BinOp.lt)
                                  (Signedness.unsigned)
                                  (Expr.local "count@5214")
                                  (Expr.len "levels"))
                                { file := "lexer.lsr", line := 267, column := 11, inlineFrames := [] }
                                "E_INDEX_OUT_OF_RANGE")
                              (Stmt.checkAccess
                                "levels"
                                (Expr.local "count@5214")
                                ["indent"]
                                true
                                (Check.guard
                                  { file := "lexer.lsr", line := 267, column := 11, inlineFrames := [] }
                                  "E_INDEX_OUT_OF_RANGE"))))
                          (Stmt.seq
                            (Stmt.seq
                              (Stmt.skip)
                              (Stmt.store
                                "levels"
                                (Expr.local "count@5214")
                                "indent"
                                (Expr.local "indent@6095")
                                (Check.guard
                                  { file := "lexer.lsr", line := 267, column := 11, inlineFrames := [] }
                                  "E_INDEX_OUT_OF_RANGE")))
                            (Stmt.seq
                              (Stmt.skip)
                              (Stmt.guard
                                (Expr.binary
                                  (BinOp.lt)
                                  (Signedness.unsigned)
                                  (Expr.local "count@5214")
                                  (Expr.len "levels"))
                                { file := "lexer.lsr", line := 268, column := 11, inlineFrames := [] }
                                "E_INDEX_OUT_OF_RANGE"))))
                        (Stmt.seq
                          (Stmt.seq
                            (Stmt.checkAccess
                              "levels"
                              (Expr.local "count@5214")
                              ["attributes"]
                              true
                              (Check.guard
                                { file := "lexer.lsr", line := 268, column := 11, inlineFrames := [] }
                                "E_INDEX_OUT_OF_RANGE"))
                            (Stmt.seq
                              (Stmt.skip)
                              (Stmt.store
                                "levels"
                                (Expr.local "count@5214")
                                "attributes"
                                (Expr.lit (Value.bool true))
                                (Check.guard
                                  { file := "lexer.lsr", line := 268, column := 11, inlineFrames := [] }
                                  "E_INDEX_OUT_OF_RANGE"))))
                          (Stmt.seq
                            (Stmt.seq
                              (Stmt.skip)
                              (Stmt.skip))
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
                                { file := "lexer.lsr", line := 269, column := 11, inlineFrames := [] }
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
                                      0x0000000000000001#64))))))))
                      (Stmt.seq
                        (Stmt.seq
                          (Stmt.seq
                            (Stmt.skip)
                            (Stmt.assign
                              "$rangeEnd242"
                              (Expr.local "popped@7117")))
                          (Stmt.seq
                            (Stmt.skip)
                            (Stmt.seq
                              (Stmt.assign
                                "$rangeCursor243"
                                (Expr.lit
                                  (Value.bits
                                    (Width.w64)
                                    0x0000000000000000#64)))
                              (Stmt.while
                                (Stmt.skip)
                                (Expr.binary
                                  (BinOp.lt)
                                  (Signedness.unsigned)
                                  (Expr.local "$rangeCursor243")
                                  (Expr.local "$rangeEnd242"))
                                { name := "range@7629",
                                  invariants := [{ proposition := Expr.binary
                                                                    (BinOp.ge)
                                                                    (Signedness.unsigned)
                                                                    (Expr.local
                                                                      "$rangeCursor243")
                                                                    (Expr.lit
                                                                      (Value.bits
                                                                        (Width.w64)
                                                                        0x0000000000000000#64)),
                                                   site := { file := "lexer.lsr",
                                                             line := 271,
                                                             column := 11,
                                                             inlineFrames := [] } }],
                                  rank := Expr.binary
                                            (BinOp.sub)
                                            (Signedness.unsigned)
                                            (Expr.lit
                                              (Value.bits
                                                (Width.w64)
                                                0x001fffffffffffff#64))
                                            (Expr.local "$rangeCursor243"),
                                  site := { file := "lexer.lsr", line := 271, column := 11, inlineFrames := [] },
                                  rankChecks := [],
                                  extraRanks := [],
                                  iterationInvariants := [] }
                                (Stmt.seq
                                  (Stmt.seq
                                    (Stmt.skip)
                                    (Stmt.seq
                                      (Stmt.skip)
                                      (Stmt.skip)))
                                  (Stmt.seq
                                    (Stmt.skip)
                                    (Stmt.seq
                                      (Stmt.call
                                        []
                                        "emit"
                                        [CallArg.buffer "toks",
                                         CallArg.value
                                           (Expr.lit
                                             (Value.bits
                                               (Width.w32)
                                               0x00000008#32)),
                                         CallArg.value
                                           (Expr.local "s@5117.base"),
                                         CallArg.value
                                           (Expr.local "s@5117.base"),
                                         CallArg.value
                                           (Expr.lit
                                             (Value.bits
                                               (Width.w64)
                                               0x0000000000000001#64)),
                                         CallArg.inout
                                           ["s@5117.ntok", "s@5117.nref", "s@5117.depth", "s@5117.line", "s@5117.base",
                                            "s@5117.seen", "s@5117.first", "s@5117.second"]]
                                        { file := "lexer.lsr", line := 272, column := 13, inlineFrames := [] })
                                      (Stmt.seq
                                        (Stmt.guard
                                          (Expr.safe
                                            (BinOp.add)
                                            (Signedness.unsigned)
                                            (Expr.local "$rangeCursor243")
                                            (Expr.lit
                                              (Value.bits
                                                (Width.w64)
                                                0x0000000000000001#64))
                                            0
                                            9007199254740991)
                                          { file := "lexer.lsr", line := 271, column := 11, inlineFrames := [] }
                                          "E_OVERFLOW")
                                        (Stmt.assign
                                          "$rangeCursor243"
                                          (Expr.binary
                                            (BinOp.add)
                                            (Signedness.unsigned)
                                            (Expr.local "$rangeCursor243")
                                            (Expr.lit
                                              (Value.bits
                                                (Width.w64)
                                                0x0000000000000001#64))))))))))))
                        (Stmt.seq
                          (Stmt.seq
                            (Stmt.skip)
                            (Stmt.seq
                              (Stmt.assign
                                "$rangeEnd249"
                                (Expr.local "count@5214"))
                              (Stmt.assign
                                "j@7724"
                                (Expr.lit
                                  (Value.bits
                                    (Width.w64)
                                    0x0000000000000000#64)))))
                          (Stmt.seq
                            (Stmt.assign
                              "$rangeCursor250"
                              (Expr.lit
                                (Value.bits
                                  (Width.w64)
                                  0x0000000000000000#64)))
                            (Stmt.seq
                              (Stmt.while
                                (Stmt.assign
                                  "j@7724"
                                  (Expr.local "$rangeCursor250"))
                                (Expr.binary
                                  (BinOp.lt)
                                  (Signedness.unsigned)
                                  (Expr.local "$rangeCursor250")
                                  (Expr.local "$rangeEnd249"))
                                { name := "range@7720",
                                  invariants := [{ proposition := Expr.binary
                                                                    (BinOp.ge)
                                                                    (Signedness.unsigned)
                                                                    (Expr.local
                                                                      "$rangeCursor250")
                                                                    (Expr.lit
                                                                      (Value.bits
                                                                        (Width.w64)
                                                                        0x0000000000000000#64)),
                                                   site := { file := "lexer.lsr",
                                                             line := 274,
                                                             column := 11,
                                                             inlineFrames := [] } }],
                                  rank := Expr.binary
                                            (BinOp.sub)
                                            (Signedness.unsigned)
                                            (Expr.lit
                                              (Value.bits
                                                (Width.w64)
                                                0x001fffffffffffff#64))
                                            (Expr.local "$rangeCursor250"),
                                  site := { file := "lexer.lsr", line := 274, column := 11, inlineFrames := [] },
                                  rankChecks := [],
                                  extraRanks := [],
                                  iterationInvariants := [] }
                                (Stmt.seq
                                  (Stmt.seq
                                    (Stmt.skip)
                                    (Stmt.seq
                                      (Stmt.guard
                                        (Expr.binary
                                          (BinOp.lt)
                                          (Signedness.unsigned)
                                          (Expr.local "j@7724")
                                          (Expr.len "levels"))
                                        { file := "lexer.lsr", line := 275, column := 13, inlineFrames := [] }
                                        "E_INDEX_OUT_OF_RANGE")
                                      (Stmt.checkAccess
                                        "levels"
                                        (Expr.local "j@7724")
                                        ["attributes"]
                                        true
                                        (Check.guard
                                          { file := "lexer.lsr", line := 275, column := 13, inlineFrames := [] }
                                          "E_INDEX_OUT_OF_RANGE"))))
                                  (Stmt.seq
                                    (Stmt.skip)
                                    (Stmt.seq
                                      (Stmt.store
                                        "levels"
                                        (Expr.local "j@7724")
                                        "attributes"
                                        (Expr.lit
                                          (Value.bool false))
                                        (Check.guard
                                          { file := "lexer.lsr", line := 275, column := 13, inlineFrames := [] }
                                          "E_INDEX_OUT_OF_RANGE"))
                                      (Stmt.seq
                                        (Stmt.guard
                                          (Expr.safe
                                            (BinOp.add)
                                            (Signedness.unsigned)
                                            (Expr.local "$rangeCursor250")
                                            (Expr.lit
                                              (Value.bits
                                                (Width.w64)
                                                0x0000000000000001#64))
                                            0
                                            9007199254740991)
                                          { file := "lexer.lsr", line := 274, column := 11, inlineFrames := [] }
                                          "E_OVERFLOW")
                                        (Stmt.assign
                                          "$rangeCursor250"
                                          (Expr.binary
                                            (BinOp.add)
                                            (Signedness.unsigned)
                                            (Expr.local "$rangeCursor250")
                                            (Expr.lit
                                              (Value.bits
                                                (Width.w64)
                                                0x0000000000000001#64)))))))))
                              (Stmt.ite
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
                                      (Value.bits
                                        (Width.w32)
                                        0x00000002#32))))
                                (Stmt.skip))))))))))
              (Stmt.skip))))
        (Stmt.skip))))
  (Stmt.seq
    (Stmt.skip)
    (Stmt.seq
      (Stmt.assign
        "s@5117.seen"
        (Expr.lit
          (Value.bits (Width.w64) 0x0000000000000000#64)))
      (Stmt.skip)))
theorem indentation_shape : indentation = indentationCode := rfl

def flagsCode : Stmt :=
Stmt.seq
  (Stmt.assign
    "s@5117.first"
    (Expr.lit
      (Value.bits (Width.w32) 0x00000000#32)))
  (Stmt.seq
    (Stmt.skip)
    (Stmt.assign
      "s@5117.second"
      (Expr.lit
        (Value.bits (Width.w32) 0x00000000#32))))
theorem flags_shape : flags = flagsCode := rfl

def scanConditionalCode : Stmt :=
Stmt.ite
  (Stmt.seq
    (Stmt.skip)
    (Stmt.skip))
  (Expr.binary
    (BinOp.eq)
    (Signedness.unsigned)
    (Expr.local "refusal@6753")
    (Expr.lit
      (Value.bits (Width.w32) 0x00000000#32)))
  (Stmt.seq
    (Stmt.seq
      (Stmt.skip)
      (Stmt.skip))
    (Stmt.seq
      (Stmt.call
        ["$callResult267"]
        "scan_line"
        [CallArg.buffer "b",
         CallArg.value (Expr.local "end@5725"),
         CallArg.value (Expr.local "pos@5780"),
         CallArg.inout
           ["s@5117.ntok", "s@5117.nref", "s@5117.depth", "s@5117.line", "s@5117.base", "s@5117.seen", "s@5117.first",
            "s@5117.second"],
         CallArg.buffer "toks",
         CallArg.inout ["bad_col@6782"]]
        { file := "lexer.lsr", line := 287, column := 17, inlineFrames := [] })
      (Stmt.seq
        (Stmt.skip)
        (Stmt.assign
          "refusal@6753"
          (Expr.local "$callResult267")))))
  (Stmt.skip)
theorem scanConditional_shape : scanConditional = scanConditionalCode := rfl

end S4Shape.V2.RootJoint.Indentation
