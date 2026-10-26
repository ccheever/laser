import S4Shape.V2.RootJoint.DeclarationCalls
import Validator.Showcase.LexerCore.RootSnapshot.DeclarationCode

-- @ref LLP 0002.003#118-s4-the-route — exact scalar certificates for the joint declaration preparation.
namespace S4Shape.V2.RootJoint.SnapshotCopy.Declaration.Scalar
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def partA : Stmt := left Declaration.prep
def partB : Stmt := left (right Declaration.prep)
def partC : Stmt := left (right (right Declaration.prep))
def partD : Stmt := right (right (right Declaration.prep))

def partACode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.skip)
    (Stmt.skip))
  (Stmt.seq
    (Stmt.skip)
    (Stmt.assign
      "$shortCircuitResult116"
      (Expr.binary
        (BinOp.gt)
        (Signedness.unsigned)
        (Expr.local "s@5117.depth")
        (Expr.lit
          (Value.bits (Width.w64) 0x0000000000000000#64)))))
theorem partA_shape : partA = partACode := rfl

def partBCode : Stmt :=
Stmt.seq
  (Stmt.ite
    (Stmt.skip)
    (Expr.binary
      (BinOp.gt)
      (Signedness.unsigned)
      (Expr.local "s@5117.depth")
      (Expr.lit
        (Value.bits (Width.w64) 0x0000000000000000#64)))
    (Stmt.seq
      (Stmt.skip)
      (Stmt.seq
        (Stmt.skip)
        (Stmt.assign
          "$shortCircuitResult116"
          (Expr.binary
            (BinOp.eq)
            (Signedness.unsigned)
            (Expr.local "indent@6095")
            (Expr.lit
              (Value.bits
                (Width.w64)
                0x0000000000000000#64))))))
    (Stmt.skip))
  (Stmt.skip)
theorem partB_shape : partB = partBCode := rfl

def partCCode : Stmt :=
Stmt.assign
  "$shortCircuitResult120"
  (Expr.local "$shortCircuitResult116")
theorem partC_shape : partC = partCCode := rfl

def partDCode : Stmt :=
Stmt.ite
  (Stmt.skip)
  (Expr.local "$shortCircuitResult116")
  (Stmt.seq
    (Stmt.seq
      (Stmt.skip)
      (Stmt.skip))
    (Stmt.seq
      (Stmt.call
        ["$callResult123"]
        "declaration"
        [CallArg.buffer "b",
         CallArg.value (Expr.local "pos@5780"),
         CallArg.value (Expr.local "end@5725")]
        { file := "lexer.lsr", line := 229, column := 38, inlineFrames := [] })
      (Stmt.assign
        "$shortCircuitResult120"
        (Expr.local "$callResult123"))))
  (Stmt.skip)
theorem partD_shape : partD = partDCode := rfl

@[simp] private theorem result116 : shapeRoot.locals.find? (fun d => decide (d.name = "$shortCircuitResult116")) =
  some ⟨"$shortCircuitResult116",.bool,"$shortCircuitResult116"⟩ := rfl
@[simp] private theorem result120 : shapeRoot.locals.find? (fun d => decide (d.name = "$shortCircuitResult120")) =
  some ⟨"$shortCircuitResult120",.bool,"$shortCircuitResult120"⟩ := rfl

def envA (depth indent : Nat) : Symbolic.Env :=
  ("$shortCircuitResult116",.bool (decide (0 < depth)))::declEnv0 depth indent
def envB (depth indent : Nat) : Symbolic.Env :=
  if 0 < depth then ("$shortCircuitResult116",.bool (decide (indent = 0)))::envA depth indent else envA depth indent
def envC (depth indent : Nat) : Symbolic.Env :=
  ("$shortCircuitResult120",.bool (declFlag depth indent))::envB depth indent

theorem execA (depth indent : Nat) (bound : depth < 2^64) :
    Symbolic.exec shapeRoot.locals keep Symbolic.noLengths (declEnv0 depth indent) partA = .ok (envA depth indent,none) := by
  rw [partA_shape]
  simp [partACode,Symbolic.exec,Symbolic.eval,Symbolic.read,declEnv0,envA,keep,LexState.names,u64,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits,
    unsigned_gt,Nat.mod_eq_of_lt bound]

theorem execB (depth indent : Nat) (db : depth < 2^64) (bound : indent < 2^64) :
    Symbolic.exec shapeRoot.locals keep Symbolic.noLengths (envA depth indent) partB = .ok (envB depth indent,none) := by
  rw [partB_shape]
  have eqZero : (BitVec.ofNat 64 indent = BitVec.ofNat 64 0) ↔ indent=0 := by
    constructor
    · intro h; have h := congrArg BitVec.toNat h
      simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,BitVec.toNat_zero] using h
    · intro h; subst indent; rfl
  by_cases active : 0 < depth <;>
    simp [partBCode,Symbolic.exec,Symbolic.eval,Symbolic.read,declEnv0,envA,envB,keep,LexState.names,u64,Ty.accepts,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits,
      unsigned_eq,unsigned_gt,bits_beq,Nat.mod_eq_of_lt bound,Nat.mod_eq_of_lt db,Value.asBool,active,eqZero]

theorem execC (depth indent : Nat) :
    Symbolic.exec shapeRoot.locals keep Symbolic.noLengths (envB depth indent) partC = .ok (envC depth indent,none) := by
  rw [partC_shape]
  by_cases active : 0 < depth <;>
    simp [partCCode,Symbolic.exec,Symbolic.eval,Symbolic.read,declEnv0,envA,envB,envC,declFlag,keep,LexState.names,
      Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,active]

theorem readC (depth indent : Nat) :
    Symbolic.read (envC depth indent) "$shortCircuitResult116" = .ok (.bool (declFlag depth indent)) ∧
    Symbolic.read (envC depth indent) "$shortCircuitResult120" = .ok (.bool (declFlag depth indent)) := by
  by_cases active : 0 < depth <;>
    simp [envC,envB,envA,declEnv0,declFlag,Symbolic.read,Option.toExcept,active]

theorem execABC_F (depth indent : Nat) (db : depth < 2^64) (ib : indent < 2^64) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (declEnv0 depth indent)
      (.seq declA (.seq declB declC)) = .ok (declEnvC depth indent,none) := by
  have hA : Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (declEnv0 depth indent) declA = .ok (declEnvA depth indent,none) := by exact decl_a_exec depth indent db
  have hB : Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (declEnvA depth indent) declB = .ok (declEnvB depth indent,none) := by exact decl_b_exec depth indent ib
  have hC : Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (declEnvB depth indent) declC = .ok (declEnvC depth indent,none) := by exact decl_c_exec depth indent
  rw [Symbolic.exec,hA]
  simp only [Bind.bind,Except.bind]
  rw [Symbolic.exec,hB]
  simp only [Bind.bind,Except.bind]
  exact hC

theorem execABC_V (depth indent : Nat) (db : depth < 2^64) (ib : indent < 2^64) :
    Symbolic.exec shapeRoot.locals keep Symbolic.noLengths (declEnv0 depth indent)
      (.seq partA (.seq partB partC)) = .ok (envC depth indent,none) := by
  rw [Symbolic.exec,execA depth indent db]
  simp only [Bind.bind,Except.bind]
  rw [Symbolic.exec,execB depth indent db ib]
  simp only [Bind.bind,Except.bind]
  exact execC depth indent

#print axioms execABC_V
end S4Shape.V2.RootJoint.SnapshotCopy.Declaration.Scalar
