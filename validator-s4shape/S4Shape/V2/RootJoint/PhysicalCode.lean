import S4Shape.V2.RootJoint.Replay
import Validator.Showcase.LexerCore.RootPhysical.ControlEval

-- @ref LLP 0002.003#118-s4-the-route — exact physical-front literal projections and finite scalar certificates.
namespace S4Shape.V2.RootJoint.Physical
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit (left right)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def front : Stmt := left RootMemory.Stages.body
def firstHalf : Stmt := left front
def lineInit : Stmt := left firstHalf
def physicalLoop : Stmt := left (left (right firstHalf))
def nextSetup : Stmt := right (left (right firstHalf))
def callSetup : Stmt := right (right firstHalf)
def trimPosition : Stmt := left (right front)
def trimCall : Stmt := left (left trimPosition)
def endSetup : Stmt := right (left trimPosition)
def posSetup : Stmt := right trimPosition
def routeTail : Stmt := right (right front)
def tabSetup : Stmt := left (left routeTail)
def spaceLoop : Stmt := left (right (left routeTail))
def blankBranch : Stmt := right (right (left routeTail))
def indentSetup : Stmt := right routeTail
def physicalPrep : Stmt := match physicalLoop with | .while p _ _ _ => p | _ => .skip
def physicalCond : Expr := match physicalLoop with | .while _ e _ _ => e | _ => .lit (.bool false)
def physicalAnn : LoopAnn := match physicalLoop with | .while _ _ ann _ => ann | _ => RootMemory.Stages.annotation
def physicalBody : Stmt := match physicalLoop with | .while _ _ _ b => b | _ => .skip

theorem front_shape : front = .seq (.seq lineInit (.seq (.seq physicalLoop nextSetup) callSetup))
    (.seq (.seq (.seq trimCall endSetup) posSetup)
      (.seq (.seq tabSetup (.seq spaceLoop blankBranch)) indentSetup)) := rfl
theorem physical_shape : physicalLoop = .while physicalPrep physicalCond physicalAnn physicalBody := rfl
theorem physical_condition : physicalCond = .local "$shortCircuitResult54" := rfl
theorem physical_rank : physicalAnn.rank = RootPhysical.physicalAnn.rank := rfl
theorem physical_iteration : physicalAnn.iterationInvariants = [] := rfl
theorem physical_extra : physicalAnn.extraRanks = [] := rfl

theorem declCursor : shapeRoot.locals.find? (fun d => decide (d.name = "physical_end@5453")) =
    some ⟨"physical_end@5453",.int .w64 .unsigned .size,"physical_end@5453"⟩ := rfl
theorem declFlag : shapeRoot.locals.find? (fun d => decide (d.name = "$shortCircuitResult54")) =
    some ⟨"$shortCircuitResult54",.bool,"$shortCircuitResult54"⟩ := rfl
theorem declByte : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField56")) =
    some ⟨"$loadField56",.int .w8 .unsigned .machine,"$loadField56"⟩ := rfl

def readExec (a : EntryInput) (m : Mem) (known : Symbolic.Env) (stmt : Stmt) :=
  Symbolic.execControl (Symbolic.controlReadAtom shapeRoot.locals RootPhysical.keep (Scan.sourceLengths a)
    (Symbolic.byteFetch "b" a.source (a.n+64) m))
    shapeRoot.locals RootPhysical.keep (Scan.sourceLengths a) known stmt

def prepCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.skip)
    (Stmt.skip))
  (Stmt.seq
    (Stmt.skip)
    (Stmt.seq
      (Stmt.assign
        "$shortCircuitResult54"
        (Expr.binary
          (BinOp.lt)
          (Signedness.unsigned)
          (Expr.local "physical_end@5453")
          (Expr.local "n@4773")))
      (Stmt.ite
        (Stmt.skip)
        (Expr.binary
          (BinOp.lt)
          (Signedness.unsigned)
          (Expr.local "physical_end@5453")
          (Expr.local "n@4773"))
        (Stmt.seq
          (Stmt.seq
            (Stmt.skip)
            (Stmt.seq
              (Stmt.guard
                (Expr.binary
                  (BinOp.lt)
                  (Signedness.unsigned)
                  (Expr.local "physical_end@5453")
                  (Expr.len "b"))
                { file := "lexer.lsr", line := 207, column := 31, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE")
              (Stmt.load
                "$loadField56"
                "b"
                (Expr.local "physical_end@5453")
                "value"
                (Check.guard
                  { file := "lexer.lsr", line := 207, column := 31, inlineFrames := [] }
                  "E_INDEX_OUT_OF_RANGE"))))
          (Stmt.seq
            (Stmt.skip)
            (Stmt.seq
              (Stmt.skip)
              (Stmt.assign
                "$shortCircuitResult54"
                (Expr.boolNot
                  (Expr.binary
                    (BinOp.eq)
                    (Signedness.unsigned)
                    (Expr.local "$loadField56")
                    (Expr.lit
                      (Value.bits (Width.w8) 0x0a#8))))))))
        (Stmt.skip))))

theorem prep_shape : physicalPrep = prepCode := rfl

theorem physical_prepare_exec (a : EntryInput) (m : Mem) (i : Nat) (known : Symbolic.Env)
    (hn : a.n ≤ 16777214) (bound : i ≤ a.n)
    (ri : Symbolic.read known "physical_end@5453" = .ok (u64 i))
    (rn : Symbolic.read known "n@4773" = .ok (u64 a.n)) :
    ∃ after, readExec a m known physicalPrep = .ok (after,.normal) ∧
      Symbolic.read after "physical_end@5453" = .ok (u64 i) ∧
      Symbolic.read after "n@4773" = .ok (u64 a.n) ∧
      Symbolic.eval after (Scan.sourceLengths a) physicalCond = .ok (.bool (RootPhysical.physicalTest a m i)) := by
  have loadBound : i < a.n+64 := by omega
  by_cases inside : i < a.n
  · simp (disch := omega) [readExec,prep_shape,prepCode,physical_condition,
      Symbolic.execControl,Symbolic.controlReadAtom,Symbolic.eval,Symbolic.read_cons,ri,rn,
      declCursor,declFlag,declByte,RootPhysical.keep,LexState.names,
      Symbolic.byteFetch,Scan.sourceLengths,RootPhysical.physicalTest,inside,loadBound,u64,unsigned_lt,unsigned_eq,
      bits_beq,Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  · simp (disch := omega) [readExec,prep_shape,prepCode,physical_condition,
      Symbolic.execControl,Symbolic.controlReadAtom,Symbolic.eval,Symbolic.read_cons,ri,rn,
      declCursor,declFlag,declByte,RootPhysical.keep,LexState.names,
      Symbolic.byteFetch,Scan.sourceLengths,RootPhysical.physicalTest,inside,loadBound,u64,unsigned_lt,unsigned_eq,
      bits_beq,Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

end S4Shape.V2.RootJoint.Physical
