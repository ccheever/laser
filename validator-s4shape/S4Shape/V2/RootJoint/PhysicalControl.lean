import S4Shape.V2.RootJoint.CursorLoop

-- @ref LLP 0002.003#118-s4-the-route — exact literal cursor body and loop-annotation certificates.
namespace S4Shape.V2.RootJoint.Physical
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def bodyCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.skip)
    (Stmt.skip))
  (Stmt.seq
    (Stmt.guard
      (Expr.safe
        (BinOp.add)
        (Signedness.unsigned)
        (Expr.local "physical_end@5453")
        (Expr.lit
          (Value.bits (Width.w64) 0x0000000000000001#64))
        0
        9007199254740991)
      { file := "lexer.lsr", line := 208, column := 7, inlineFrames := [] }
      "E_OVERFLOW")
    (Stmt.assign
      "physical_end@5453"
      (Expr.binary
        (BinOp.add)
        (Signedness.unsigned)
        (Expr.local "physical_end@5453")
        (Expr.lit
          (Value.bits (Width.w64) 0x0000000000000001#64)))))

theorem body_shape : physicalBody = bodyCode := rfl

def annCode : LoopAnn :=
{ name := "while@5479",
  invariants := [{ proposition := Expr.orElse
                                    (Expr.boolNot
                                      (Expr.binary
                                        (BinOp.le)
                                        (Signedness.unsigned)
                                        (Expr.local "physical_end@5453")
                                        (Expr.local "n@4773")))
                                    (Expr.lit
                                      (Value.bool true)),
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
  rankChecks := [{ proposition := Expr.safe
                                    (BinOp.sub)
                                    (Signedness.unsigned)
                                    (Expr.local "n@4773")
                                    (Expr.local "physical_end@5453")
                                    0
                                    9007199254740991,
                   site := { file := "lexer.lsr", line := 207, column := 97, inlineFrames := [] } }],
  extraRanks := [],
  iterationInvariants := [] }

theorem ann_shape : physicalAnn = annCode := rfl

theorem physical_advance_exec (a : EntryInput) (m : Mem) (i : Nat) (known : Symbolic.Env)
    (hn : a.n ≤ 16777214) (bound : i < a.n)
    (ri : Symbolic.read known "physical_end@5453" = .ok (u64 i))
    (rn : Symbolic.read known "n@4773" = .ok (u64 a.n)) :
    ∃ after, readExec a m known physicalBody = .ok (after,.normal) ∧
      Symbolic.read after "physical_end@5453" = .ok (u64 (i+1)) ∧
      Symbolic.read after "n@4773" = .ok (u64 a.n) := by
  have safe : safeResult .add .unsigned (u64 i) (u64 1) 0 9007199254740991 = .ok true :=
    safe_size_add i 1 (by omega)
  have sum := RootPhysical.size_add_one i
  simp only [u64] at safe sum
  simp [readExec,body_shape,bodyCode,Symbolic.execControl,Symbolic.eval,Symbolic.read_cons,
    ri,rn,safe,sum,declCursor,RootPhysical.keep,LexState.names,Ty.accepts,u64,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Value.asBool]

end S4Shape.V2.RootJoint.Physical
