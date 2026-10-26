import S4Shape.V2.RootJoint.PhysicalFirstHalf

-- @ref LLP 0002.003#118-s4-the-route — exact leading-whitespace loop and its checked scalar/read certificates.
namespace S4Shape.V2.RootJoint.Physical.Space
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def prep : Stmt := match spaceLoop with | .while p _ _ _ => p | _ => .skip
def cond : Expr := match spaceLoop with | .while _ e _ _ => e | _ => .lit (.bool false)
def ann : LoopAnn := match spaceLoop with | .while _ _ a _ => a | _ => physicalAnn
def body : Stmt := match spaceLoop with | .while _ _ _ b => b | _ => .skip

theorem shape : spaceLoop = .while prep cond ann body := rfl
theorem condition_shape : cond = .local "$shortCircuitResult76" := rfl

def prepCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.skip)
    (Stmt.skip))
  (Stmt.seq
    (Stmt.skip)
    (Stmt.seq
      (Stmt.assign
        "$shortCircuitResult76"
        (Expr.binary
          (BinOp.lt)
          (Signedness.unsigned)
          (Expr.local "pos@5780")
          (Expr.local "end@5725")))
      (Stmt.ite
        (Stmt.skip)
        (Expr.binary
          (BinOp.lt)
          (Signedness.unsigned)
          (Expr.local "pos@5780")
          (Expr.local "end@5725"))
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
                { file := "lexer.lsr", line := 218, column := 30, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))
            (Stmt.seq
              (Stmt.load
                "$loadField78"
                "b"
                (Expr.local "pos@5780")
                "value"
                (Check.guard
                  { file := "lexer.lsr", line := 218, column := 30, inlineFrames := [] }
                  "E_INDEX_OUT_OF_RANGE"))
              (Stmt.seq
                (Stmt.skip)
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
              (Stmt.skip)
              (Stmt.seq
                (Stmt.skip)
                (Stmt.skip)))
            (Stmt.seq
              (Stmt.assign
                "$shortCircuitResult83"
                (Expr.binary
                  (BinOp.eq)
                  (Signedness.unsigned)
                  (Expr.local "$loadField78")
                  (Expr.lit
                    (Value.bits (Width.w8) 0x20#8))))
              (Stmt.seq
                (Stmt.ite
                  (Stmt.skip)
                  (Expr.binary
                    (BinOp.eq)
                    (Signedness.unsigned)
                    (Expr.local "$loadField78")
                    (Expr.lit
                      (Value.bits (Width.w8) 0x20#8)))
                  (Stmt.skip)
                  (Stmt.seq
                    (Stmt.skip)
                    (Stmt.seq
                      (Stmt.skip)
                      (Stmt.assign
                        "$shortCircuitResult83"
                        (Expr.binary
                          (BinOp.eq)
                          (Signedness.unsigned)
                          (Expr.local "$loadField78")
                          (Expr.lit
                            (Value.bits
                              (Width.w8)
                              0x09#8)))))))
                (Stmt.assign
                  "$shortCircuitResult76"
                  (Expr.local "$shortCircuitResult83"))))))
        (Stmt.skip))))

theorem prepCode_shape : prep = prepCode := rfl

def annCode : LoopAnn :=
{ name := "while@5821",
  invariants := [{ proposition := Expr.orElse
                                    (Expr.boolNot
                                      (Expr.binary
                                        (BinOp.le)
                                        (Signedness.unsigned)
                                        (Expr.local "pos@5780")
                                        (Expr.local "end@5725")))
                                    (Expr.lit
                                      (Value.bool true)),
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
  rankChecks := [{ proposition := Expr.safe
                                    (BinOp.sub)
                                    (Signedness.unsigned)
                                    (Expr.local "end@5725")
                                    (Expr.local "pos@5780")
                                    0
                                    9007199254740991,
                   site := { file := "lexer.lsr", line := 218, column := 77, inlineFrames := [] } }],
  extraRanks := [],
  iterationInvariants := [] }

theorem annCode_shape : ann = annCode := rfl

def bodyCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.ite
      (Stmt.seq
        (Stmt.seq
          (Stmt.skip)
          (Stmt.guard
            (Expr.binary
              (BinOp.lt)
              (Signedness.unsigned)
              (Expr.local "pos@5780")
              (Expr.len "b"))
            { file := "lexer.lsr", line := 219, column := 10, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE"))
        (Stmt.seq
          (Stmt.load
            "$loadField87"
            "b"
            (Expr.local "pos@5780")
            "value"
            (Check.guard
              { file := "lexer.lsr", line := 219, column := 10, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.skip)
            (Stmt.skip))))
      (Expr.binary
        (BinOp.eq)
        (Signedness.unsigned)
        (Expr.local "$loadField87")
        (Expr.lit
          (Value.bits (Width.w8) 0x09#8)))
      (Stmt.seq
        (Stmt.skip)
        (Stmt.assign
          "tab@5805"
          (Expr.lit (Value.bool true))))
      (Stmt.skip))
    (Stmt.skip))
  (Stmt.seq
    (Stmt.skip)
    (Stmt.seq
      (Stmt.guard
        (Expr.safe
          (BinOp.add)
          (Signedness.unsigned)
          (Expr.local "pos@5780")
          (Expr.lit
            (Value.bits (Width.w64) 0x0000000000000001#64))
          0
          9007199254740991)
        { file := "lexer.lsr", line := 222, column := 7, inlineFrames := [] }
        "E_OVERFLOW")
      (Stmt.assign
        "pos@5780"
        (Expr.binary
          (BinOp.add)
          (Signedness.unsigned)
          (Expr.local "pos@5780")
          (Expr.lit
            (Value.bits
              (Width.w64)
              0x0000000000000001#64))))))

theorem bodyCode_shape : body = bodyCode := rfl

theorem declFlag76 : shapeRoot.locals.find? (fun d => decide (d.name = "$shortCircuitResult76")) =
    some ⟨"$shortCircuitResult76",.bool,"$shortCircuitResult76"⟩ := rfl
theorem declFlag83 : shapeRoot.locals.find? (fun d => decide (d.name = "$shortCircuitResult83")) =
    some ⟨"$shortCircuitResult83",.bool,"$shortCircuitResult83"⟩ := rfl
theorem declByte78 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField78")) =
    some ⟨"$loadField78",.int .w8 .unsigned .machine,"$loadField78"⟩ := rfl
theorem declByte87 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField87")) =
    some ⟨"$loadField87",.int .w8 .unsigned .machine,"$loadField87"⟩ := rfl

end S4Shape.V2.RootJoint.Physical.Space
