import S4Shape.V2.RootJoint.NormalClear
import S4Shape.V2.RootJoint.PopTail

-- @ref LLP 0002.003#118-s4-the-route — pin the literal dedent range and its actual prepared emit boundary.
namespace S4Shape.V2.RootJoint.Indentation.Dedent
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def loop : Stmt := (findIndentLoop "range@7629" Pop.dedentV).getD .skip
def code : JointRange.Code dedentRangeCode where
  ann := loopAnn loop
  body := loopBody loop
  site := ⟨"lexer.lsr",271,11,[]⟩
  invariants := rfl
  rank := rfl
  iteration := rfl
  checks := rfl
  extra := rfl
  usesIndex := false
  indexDecl := by intro h; cases h
  cursorDecl := rfl

theorem loop_shape : loop = .while code.prep dedentRangeCode.cond code.ann code.body := rfl

def setupFirst : Stmt :=
Stmt.seq
  (Stmt.skip)
  (Stmt.assign "$rangeEnd242" (Expr.local "popped@7117"))

def setupSecond : Stmt :=
Stmt.skip

def setupThird : Stmt :=
Stmt.assign
  "$rangeCursor243"
  (Expr.lit
    (Value.bits (Width.w64) 0x0000000000000000#64))

def annCode : LoopAnn :=
{ name := "range@7629",
  invariants := [{ proposition := Expr.binary
                                    (BinOp.ge)
                                    (Signedness.unsigned)
                                    (Expr.local "$rangeCursor243")
                                    (Expr.lit
                                      (Value.bits
                                        (Width.w64)
                                        0x0000000000000000#64)),
                   site := { file := "lexer.lsr", line := 271, column := 11, inlineFrames := [] } }],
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

def bodyCode : Stmt :=
Stmt.seq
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
             (Value.bits (Width.w32) 0x00000008#32)),
         CallArg.value (Expr.local "s@5117.base"),
         CallArg.value (Expr.local "s@5117.base"),
         CallArg.value
           (Expr.lit
             (Value.bits
               (Width.w64)
               0x0000000000000001#64)),
         CallArg.inout
           ["s@5117.ntok", "s@5117.nref", "s@5117.depth", "s@5117.line", "s@5117.base", "s@5117.seen", "s@5117.first",
            "s@5117.second"]]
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
                0x0000000000000001#64)))))))

def callV : Stmt := left (right (right bodyCode))
def incrementV : Stmt := right (right (right bodyCode))
theorem body_shape : code.body=bodyCode := rfl
theorem branch_shape : Pop.dedentV = .seq (.seq setupFirst (.seq setupSecond (.seq setupThird loop))) Normal.clearRangeV := rfl

def setupEnvV (popped : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("$rangeCursor243",u64 0),("$rangeEnd242",u64 popped),("popped@7117",u64 popped)]

@[simp] private theorem declrangeCursor243 : shapeRoot.locals.find? (fun d => decide (d.name = "$rangeCursor243")) =
  some ⟨"$rangeCursor243",.int .w64 .unsigned .size,"$rangeCursor243"⟩ := rfl

@[simp] private theorem declrangeEnd242 : shapeRoot.locals.find? (fun d => decide (d.name = "$rangeEnd242")) =
  some ⟨"$rangeEnd242",.int .w64 .unsigned .size,"$rangeEnd242"⟩ := rfl

theorem setup_execV (popped : Nat) (rest : List Task) :
    focusRun (focusReadRunV rangeSetupProtected levelLengths (fun _ _ _ => .error "no reads")) levelLengths
      dedentSetupRoute Pop.dedentV rest ([("popped@7117",u64 popped)],()) =
      .ok ((setupEnvV popped,()),.stmt loop :: .stmt Normal.clearRangeV :: rest) := by
  rw [branch_shape]
  simp [focusRun,focusReadRunV,dedentSetupRoute,setupFirst,setupSecond,setupThird,execWith,Symbolic.eval,Symbolic.read,
    rangeSetupProtected,routeProtected,admitProtected,tabProtected,setupEnvV,u64,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem arguments_execV (base : Nat) (rest : List Task) :
    focusRun (focusReadRunV dedentArgsProtected levelLengths (fun _ _ _ => .error "no reads")) levelLengths
      dedentCallRoute code.body rest ([("s@5117.base",u64 base)],()) =
      .ok (([("s@5117.base",u64 base)],()),.stmt callV :: .stmt incrementV :: rest) := by
  rw [body_shape]
  rfl

theorem increment_execV (i : Nat) (bound : i≤5793) :
    Symbolic.exec shapeRoot.locals dedentProtected noLengths [("$rangeCursor243",u64 i)] incrementV =
      .ok ([("$rangeCursor243",u64 (i+1)),("$rangeCursor243",u64 i)],none) := by
  have shape : incrementV = .seq
    (.guard (.safe .add .unsigned (.local "$rangeCursor243") (.lit (u64 1)) 0 9007199254740991) ⟨"lexer.lsr",271,11,[]⟩ "E_OVERFLOW")
    (.assign "$rangeCursor243" (.binary .add .unsigned (.local "$rangeCursor243") (.lit (u64 1)))) := rfl
  have safe : safeResult .add .unsigned (u64 i) (u64 1) 0 9007199254740991 = .ok true := safe_size_add i 1 (by omega)
  have add : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
    simpa only [u64,BitVec.ofNat_add] using unsigned_add .w64 (BitVec.ofNat 64 i) (BitVec.ofNat 64 1)
  rw [shape]
  apply Symbolic.pure_seq (env' := [("$rangeCursor243",u64 i)])
  · apply Symbolic.pure_guard
    simp only [Symbolic.eval,Symbolic.read,List.find?,beq_self_eq_true,↓reduceIte,Option.map,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
    rw [safe]
  · apply Symbolic.pure_assign (value := u64 (i+1)) (decl := ⟨"$rangeCursor243",.int .w64 .unsigned .size,"$rangeCursor243"⟩)
    · simpa only [Symbolic.eval,Symbolic.read,List.find?,beq_self_eq_true,↓reduceIte,Option.map,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure] using add
    · rfl
    · decide +kernel
    · rfl

#print axioms setup_execV
#print axioms increment_execV
end S4Shape.V2.RootJoint.Indentation.Dedent
