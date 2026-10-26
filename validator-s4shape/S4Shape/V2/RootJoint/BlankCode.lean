import S4Shape.V2.RootJoint.PhysicalTail
import S4Shape.V2.IdentReadExec

-- @ref LLP 0002.003#118-s4-the-route — exact candidate blank/comment tree and checked direct lookahead certificate.
namespace S4Shape.V2.RootJoint.Physical.Blank
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def code : Stmt :=
Stmt.ite
  (Stmt.seq
    (Stmt.seq
      (Stmt.skip)
      (Stmt.skip))
    (Stmt.seq
      (Stmt.skip)
      (Stmt.seq
        (Stmt.assign
          "$shortCircuitResult96"
          (Expr.binary
            (BinOp.eq)
            (Signedness.unsigned)
            (Expr.local "pos@5780")
            (Expr.local "end@5725")))
        (Stmt.ite
          (Stmt.skip)
          (Expr.binary
            (BinOp.eq)
            (Signedness.unsigned)
            (Expr.local "pos@5780")
            (Expr.local "end@5725"))
          (Stmt.skip)
          (Stmt.seq
            (Stmt.seq
              (Stmt.seq
                (Stmt.skip)
                (Stmt.guard
                  (Expr.binary
                    (BinOp.lt)
                    (Signedness.unsigned)
                    (Expr.local "pos@5780")
                    (Expr.len "b"))
                  { file := "lexer.lsr", line := 224, column := 22, inlineFrames := [] }
                  "E_INDEX_OUT_OF_RANGE"))
              (Stmt.seq
                (Stmt.load
                  "$loadField98"
                  "b"
                  (Expr.local "pos@5780")
                  "value"
                  (Check.guard
                    { file := "lexer.lsr", line := 224, column := 22, inlineFrames := [] }
                    "E_INDEX_OUT_OF_RANGE"))
                (Stmt.skip)))
            (Stmt.seq
              (Stmt.seq
                (Stmt.skip)
                (Stmt.skip))
              (Stmt.seq
                (Stmt.assign
                  "$shortCircuitResult102"
                  (Expr.binary
                    (BinOp.eq)
                    (Signedness.unsigned)
                    (Expr.local "$loadField98")
                    (Expr.lit
                      (Value.bits (Width.w8) 0x2f#8))))
                (Stmt.seq
                  (Stmt.ite
                    (Stmt.skip)
                    (Expr.binary
                      (BinOp.eq)
                      (Signedness.unsigned)
                      (Expr.local "$loadField98")
                      (Expr.lit
                        (Value.bits (Width.w8) 0x2f#8)))
                    (Stmt.seq
                      (Stmt.seq
                        (Stmt.seq
                          (Stmt.skip)
                          (Stmt.skip))
                        (Stmt.seq
                          (Stmt.guard
                            (Expr.safe
                              (BinOp.add)
                              (Signedness.unsigned)
                              (Expr.local "pos@5780")
                              (Expr.lit
                                (Value.bits
                                  (Width.w64)
                                  0x0000000000000001#64))
                              0
                              9007199254740991)
                            { file := "lexer.lsr", line := 224, column := 44, inlineFrames := [] }
                            "E_OVERFLOW")
                          (Stmt.skip)))
                      (Stmt.seq
                        (Stmt.seq
                          (Stmt.call
                            ["$callResult106"]
                            "at"
                            [CallArg.buffer "b",
                             CallArg.value
                               (Expr.binary
                                 (BinOp.add)
                                 (Signedness.unsigned)
                                 (Expr.local "pos@5780")
                                 (Expr.lit
                                   (Value.bits
                                     (Width.w64)
                                     0x0000000000000001#64)))]
                            { file := "lexer.lsr", line := 224, column := 38, inlineFrames := [] })
                          (Stmt.skip))
                        (Stmt.seq
                          (Stmt.skip)
                          (Stmt.assign
                            "$shortCircuitResult102"
                            (Expr.binary
                              (BinOp.eq)
                              (Signedness.unsigned)
                              (Expr.local "$callResult106")
                              (Expr.lit
                                (Value.bits
                                  (Width.w8)
                                  0x2f#8)))))))
                    (Stmt.skip))
                  (Stmt.assign
                    "$shortCircuitResult96"
                    (Expr.local "$shortCircuitResult102"))))))))))
  (Expr.local "$shortCircuitResult96")
  (Stmt.seq
    (Stmt.skip)
    (Stmt.seq
      (Stmt.assign "s@5117.base" (Expr.local "next@5638"))
      (Stmt.continueLoop)))
  (Stmt.skip)

theorem code_shape : blankBranch = code := rfl

theorem decl0 : shapeRoot.locals.find? (fun d => decide (d.name = "$shortCircuitResult96")) =
    some ⟨"$shortCircuitResult96",.bool,"$shortCircuitResult96"⟩ := rfl

theorem decl1 : shapeRoot.locals.find? (fun d => decide (d.name = "$shortCircuitResult102")) =
    some ⟨"$shortCircuitResult102",.bool,"$shortCircuitResult102"⟩ := rfl

theorem decl2 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField98")) =
    some ⟨"$loadField98",.int .w8 .unsigned .machine,"$loadField98"⟩ := rfl

theorem decl3 : shapeRoot.locals.find? (fun d => decide (d.name = "$callResult106")) =
    some ⟨"$callResult106",.int .w8 .unsigned .machine,"$callResult106"⟩ := rfl

theorem decl4 : shapeRoot.locals.find? (fun d => decide (d.name = "s@5117.base")) =
    some ⟨"s@5117.base",.int .w64 .unsigned .size,"s@5117"⟩ := rfl

end S4Shape.V2.RootJoint.Physical.Blank
