import Validator.Showcase.LexerCore.RootSnapshot.Syntax

/-! [observed] Constructor projection of the frozen copy body.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — bounded kernel certificates for the original subtree.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot

def copyBodyCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.seq
      (Stmt.seq
        (Stmt.assign "$index171" (Expr.local "j@6629"))
        (Stmt.guard
          (Expr.binary
            (BinOp.lt)
            (Signedness.unsigned)
            (Expr.local "$index171")
            (Expr.len "saved"))
          { file := "lexer.lsr", line := 245, column := 7, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE"))
      (Stmt.seq
        (Stmt.checkAccess
          "saved"
          (Expr.local "$index171")
          ["indent"]
          true
          (Check.guard
            { file := "lexer.lsr", line := 245, column := 7, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE"))
        (Stmt.assign "$index172" (Expr.local "j@6629"))))
    (Stmt.seq
      (Stmt.seq
        (Stmt.guard
          (Expr.binary
            (BinOp.lt)
            (Signedness.unsigned)
            (Expr.local "$index172")
            (Expr.len "levels"))
          { file := "lexer.lsr", line := 245, column := 25, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE")
        (Stmt.load
          "$loadField173"
          "levels"
          (Expr.local "$index172")
          "indent"
          (Check.guard
            { file := "lexer.lsr", line := 245, column := 25, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE")))
      (Stmt.seq
        (Stmt.assign
          "$assignmentRhs174"
          (Expr.local "$loadField173"))
        (Stmt.store
          "saved"
          (Expr.local "$index171")
          "indent"
          (Expr.local "$assignmentRhs174")
          (Check.guard
            { file := "lexer.lsr", line := 245, column := 7, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE")))))
  (Stmt.seq
    (Stmt.seq
      (Stmt.seq
        (Stmt.assign "$index175" (Expr.local "j@6629"))
        (Stmt.guard
          (Expr.binary
            (BinOp.lt)
            (Signedness.unsigned)
            (Expr.local "$index175")
            (Expr.len "saved"))
          { file := "lexer.lsr", line := 246, column := 7, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE"))
      (Stmt.seq
        (Stmt.checkAccess
          "saved"
          (Expr.local "$index175")
          ["attributes"]
          true
          (Check.guard
            { file := "lexer.lsr", line := 246, column := 7, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE"))
        (Stmt.assign "$index176" (Expr.local "j@6629"))))
    (Stmt.seq
      (Stmt.seq
        (Stmt.guard
          (Expr.binary
            (BinOp.lt)
            (Signedness.unsigned)
            (Expr.local "$index176")
            (Expr.len "levels"))
          { file := "lexer.lsr", line := 246, column := 29, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE")
        (Stmt.load
          "$loadField177"
          "levels"
          (Expr.local "$index176")
          "attributes"
          (Check.guard
            { file := "lexer.lsr", line := 246, column := 29, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE")))
      (Stmt.seq
        (Stmt.assign
          "$assignmentRhs178"
          (Expr.local "$loadField177"))
        (Stmt.seq
          (Stmt.store
            "saved"
            (Expr.local "$index175")
            "attributes"
            (Expr.local "$assignmentRhs178")
            (Check.guard
              { file := "lexer.lsr", line := 246, column := 7, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.guard
              (Expr.safe
                (BinOp.add)
                (Signedness.unsigned)
                (Expr.local "$rangeCursor170")
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000001#64))
                0
                9007199254740991)
              { file := "lexer.lsr", line := 244, column := 5, inlineFrames := [] }
              "E_OVERFLOW")
            (Stmt.assign
              "$rangeCursor170"
              (Expr.binary
                (BinOp.add)
                (Signedness.unsigned)
                (Expr.local "$rangeCursor170")
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000001#64)))))))))

theorem copy_body_code : copyBody = copyBodyCode := rfl
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
