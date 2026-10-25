import Validator.Showcase.LexerCore.RootSnapshot.NewlineSyntax

/-! [observed] Exact frozen constructor projection of the last-token newline.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — check the literal stores and packed-column guards.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot

def manualCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.seq
      (Stmt.seq
        (Stmt.seq
          (Stmt.assign "$lhs131" (Expr.local "s@5117.ntok"))
          (Stmt.seq
            (Stmt.assign
              "$rhs132"
              (Expr.lit
                (Value.bits
                  (Width.w64)
                  0x0000000000000001#64)))
            (Stmt.guard
              (Expr.safe
                (BinOp.sub)
                (Signedness.unsigned)
                (Expr.local "$lhs131")
                (Expr.local "$rhs132")
                0
                9007199254740991)
              { file := "lexer.lsr", line := 232, column := 25, inlineFrames := [] }
              "E_OVERFLOW")))
        (Stmt.seq
          (Stmt.seq
            (Stmt.assign
              "$index133"
              (Expr.binary
                (BinOp.sub)
                (Signedness.unsigned)
                (Expr.local "$lhs131")
                (Expr.local "$rhs132")))
            (Stmt.guard
              (Expr.binary
                (BinOp.lt)
                (Signedness.unsigned)
                (Expr.local "$index133")
                (Expr.len "toks"))
              { file := "lexer.lsr", line := 232, column := 20, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.load
              "$loadField134"
              "toks"
              (Expr.local "$index133")
              "start"
              (Check.guard
                { file := "lexer.lsr", line := 232, column := 20, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))
            (Stmt.load
              "$loadField135"
              "toks"
              (Expr.local "$index133")
              "end"
              (Check.guard
                { file := "lexer.lsr", line := 232, column := 20, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE")))))
      (Stmt.seq
        (Stmt.seq
          (Stmt.load
            "$loadField136"
            "toks"
            (Expr.local "$index133")
            "line"
            (Check.guard
              { file := "lexer.lsr", line := 232, column := 20, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.load
              "$loadField137"
              "toks"
              (Expr.local "$index133")
              "col_kind"
              (Check.guard
                { file := "lexer.lsr", line := 232, column := 20, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))
            (Stmt.assign
              "$initializer138"
              (Expr.local "$loadField134"))))
        (Stmt.seq
          (Stmt.seq
            (Stmt.assign
              "$initializer139"
              (Expr.local "$loadField135"))
            (Stmt.assign
              "$initializer140"
              (Expr.local "$loadField136")))
          (Stmt.seq
            (Stmt.assign
              "$initializer141"
              (Expr.local "$loadField137"))
            (Stmt.assign
              "last@6248.start"
              (Expr.local "$initializer138"))))))
    (Stmt.seq
      (Stmt.seq
        (Stmt.seq
          (Stmt.assign
            "last@6248.end"
            (Expr.local "$initializer139"))
          (Stmt.seq
            (Stmt.assign
              "last@6248.line"
              (Expr.local "$initializer140"))
            (Stmt.assign
              "last@6248.col_kind"
              (Expr.local "$initializer141"))))
        (Stmt.seq
          (Stmt.seq
            (Stmt.assign
              "$index142"
              (Expr.local "s@5117.ntok"))
            (Stmt.guard
              (Expr.binary
                (BinOp.lt)
                (Signedness.unsigned)
                (Expr.local "$index142")
                (Expr.len "toks"))
              { file := "lexer.lsr", line := 233, column := 9, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.checkAccess
              "toks"
              (Expr.local "$index142")
              ["start"]
              true
              (Check.guard
                { file := "lexer.lsr", line := 233, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))
            (Stmt.assign
              "$assignmentRhs143"
              (Expr.local "last@6248.end")))))
      (Stmt.seq
        (Stmt.seq
          (Stmt.seq
            (Stmt.store
              "toks"
              (Expr.local "$index142")
              "start"
              (Expr.local "$assignmentRhs143")
              (Check.guard
                { file := "lexer.lsr", line := 233, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))
            (Stmt.assign
              "$index144"
              (Expr.local "s@5117.ntok")))
          (Stmt.seq
            (Stmt.guard
              (Expr.binary
                (BinOp.lt)
                (Signedness.unsigned)
                (Expr.local "$index144")
                (Expr.len "toks"))
              { file := "lexer.lsr", line := 234, column := 9, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE")
            (Stmt.checkAccess
              "toks"
              (Expr.local "$index144")
              ["end"]
              true
              (Check.guard
                { file := "lexer.lsr", line := 234, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))))
        (Stmt.seq
          (Stmt.seq
            (Stmt.assign
              "$assignmentRhs145"
              (Expr.local "last@6248.end"))
            (Stmt.store
              "toks"
              (Expr.local "$index144")
              "end"
              (Expr.local "$assignmentRhs145")
              (Check.guard
                { file := "lexer.lsr", line := 234, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE")))
          (Stmt.seq
            (Stmt.assign
              "$index146"
              (Expr.local "s@5117.ntok"))
            (Stmt.guard
              (Expr.binary
                (BinOp.lt)
                (Signedness.unsigned)
                (Expr.local "$index146")
                (Expr.len "toks"))
              { file := "lexer.lsr", line := 235, column := 9, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))))))
  (Stmt.seq
    (Stmt.seq
      (Stmt.seq
        (Stmt.seq
          (Stmt.checkAccess
            "toks"
            (Expr.local "$index146")
            ["line"]
            true
            (Check.guard
              { file := "lexer.lsr", line := 235, column := 9, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.assign
              "$assignmentRhs147"
              (Expr.local "last@6248.line"))
            (Stmt.store
              "toks"
              (Expr.local "$index146")
              "line"
              (Expr.local "$assignmentRhs147")
              (Check.guard
                { file := "lexer.lsr", line := 235, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))))
        (Stmt.seq
          (Stmt.seq
            (Stmt.assign
              "$index148"
              (Expr.local "s@5117.ntok"))
            (Stmt.guard
              (Expr.binary
                (BinOp.lt)
                (Signedness.unsigned)
                (Expr.local "$index148")
                (Expr.len "toks"))
              { file := "lexer.lsr", line := 236, column := 9, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.checkAccess
              "toks"
              (Expr.local "$index148")
              ["col_kind"]
              true
              (Check.guard
                { file := "lexer.lsr", line := 236, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))
            (Stmt.assign
              "$lhs149"
              (Expr.local "last@6248.col_kind")))))
      (Stmt.seq
        (Stmt.seq
          (Stmt.assign
            "$rhs150"
            (Expr.lit
              (Value.bits
                (Width.w64)
                0x0000000000000008#64)))
          (Stmt.seq
            (Stmt.guard
              (Expr.inRange
                (Signedness.signed)
                (Expr.local "$rhs150")
                0
                31)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW")
            (Stmt.guard
              (Expr.safe
                (BinOp.shr)
                (Signedness.unsigned)
                (Expr.local "$lhs149")
                (Expr.local "$rhs150")
                0
                4294967295)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW")))
        (Stmt.seq
          (Stmt.seq
            (Stmt.assign
              "$lhs151"
              (Expr.binary
                (BinOp.shr)
                (Signedness.unsigned)
                (Expr.local "$lhs149")
                (Expr.local "$rhs150")))
            (Stmt.assign
              "$rhs152"
              (Expr.local "last@6248.end")))
          (Stmt.seq
            (Stmt.guard
              (Expr.safe
                (BinOp.add)
                (Signedness.unsigned)
                (Expr.local "$lhs151")
                (Expr.local "$rhs152")
                0
                4294967295)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW")
            (Stmt.assign
              "$lhs153"
              (Expr.binary
                (BinOp.add)
                (Signedness.unsigned)
                (Expr.local "$lhs151")
                (Expr.local "$rhs152")))))))
    (Stmt.seq
      (Stmt.seq
        (Stmt.seq
          (Stmt.assign
            "$rhs154"
            (Expr.local "last@6248.start"))
          (Stmt.seq
            (Stmt.guard
              (Expr.safe
                (BinOp.sub)
                (Signedness.unsigned)
                (Expr.local "$lhs153")
                (Expr.local "$rhs154")
                0
                4294967295)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW")
            (Stmt.assign
              "$lhs155"
              (Expr.binary
                (BinOp.sub)
                (Signedness.unsigned)
                (Expr.local "$lhs153")
                (Expr.local "$rhs154")))))
        (Stmt.seq
          (Stmt.seq
            (Stmt.assign
              "$rhs156"
              (Expr.lit
                (Value.bits
                  (Width.w64)
                  0x0000000000000008#64)))
            (Stmt.guard
              (Expr.inRange
                (Signedness.signed)
                (Expr.local "$rhs156")
                0
                31)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW"))
          (Stmt.seq
            (Stmt.guard
              (Expr.safe
                (BinOp.shl)
                (Signedness.unsigned)
                (Expr.local "$lhs155")
                (Expr.local "$rhs156")
                0
                4294967295)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW")
            (Stmt.assign
              "$lhs157"
              (Expr.binary
                (BinOp.shl)
                (Signedness.unsigned)
                (Expr.local "$lhs155")
                (Expr.local "$rhs156"))))))
      (Stmt.seq
        (Stmt.seq
          (Stmt.seq
            (Stmt.assign
              "$rhs158"
              (Expr.lit
                (Value.bits (Width.w32) 0x00000006#32)))
            (Stmt.guard
              (Expr.inRange
                (Signedness.unsigned)
                (Expr.binary
                  (BinOp.or)
                  (Signedness.unsigned)
                  (Expr.local "$lhs157")
                  (Expr.local "$rhs158"))
                0
                4294967295)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW"))
          (Stmt.seq
            (Stmt.assign
              "$assignmentRhs159"
              (Expr.binary
                (BinOp.or)
                (Signedness.unsigned)
                (Expr.local "$lhs157")
                (Expr.local "$rhs158")))
            (Stmt.store
              "toks"
              (Expr.local "$index148")
              "col_kind"
              (Expr.local "$assignmentRhs159")
              (Check.guard
                { file := "lexer.lsr", line := 236, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))))
        (Stmt.seq
          (Stmt.seq
            (Stmt.assign
              "$compoundPlace160"
              (Expr.local "s@5117.ntok"))
            (Stmt.assign
              "$assignmentRhs161"
              (Expr.lit
                (Value.bits
                  (Width.w64)
                  0x0000000000000001#64))))
          (Stmt.seq
            (Stmt.guard
              (Expr.safe
                (BinOp.add)
                (Signedness.unsigned)
                (Expr.local "$compoundPlace160")
                (Expr.local "$assignmentRhs161")
                0
                9007199254740991)
              { file := "lexer.lsr", line := 237, column := 9, inlineFrames := [] }
              "E_OVERFLOW")
            (Stmt.assign
              "s@5117.ntok"
              (Expr.binary
                (BinOp.add)
                (Signedness.unsigned)
                (Expr.local "$compoundPlace160")
                (Expr.local "$assignmentRhs161"))))))))

theorem manual_code : manualNewline = manualCode := rfl
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
