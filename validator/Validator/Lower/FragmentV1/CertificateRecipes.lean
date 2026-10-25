import Validator.Lower.FragmentV1.Interface
import Std.Data.TreeMap.Basic

/-!
[inferred] Syntactic specification of B2's 2026-10-25 scalar recipes, read
from FragmentV1Alloc/Symbolic.lean. No IR or machine execution is assumed.
-- @ref LLP 0002.003#34-producers — compiler output must match structural recipes.
-/
namespace Validator.Lower.FragmentV1.Certificate
open Showcase.FragmentV1 Lower.FragmentV1
abbrev Label := String

/-- Labels have zero size; every other recipe item occupies one word. -/
inductive Item where
  | label (name : Label)
  | instruction (instruction : Arm64.Instr)
  | branch (link : Bool) (target : Label)
  | branchCond (condition : BitVec 4) (target : Label)
  | compareBranch (width : Arm64.Width) (nonzero : Bool) (reg : Arm64.Reg) (target : Label)
  | adr (reg : Arm64.Reg) (target : Label)
  deriving Repr, DecidableEq


abbrev LowerM := Except CompileError

def requireSome (value : Option α) (message : String) : LowerM α :=
  match value with | some x => .ok x | none => .error (.layout message)

def fromIR (value : Except String α) : LowerM α :=
  value.mapError CompileError.invalidProgram

structure SymbolicNode where
  function : Name
  path : List Nat
  source : ControlPoint
  startLabel : Label
  endLabel : Label
  returnLabel : Label
  breakLabel : Label
  continueLabel : Label
  deriving Repr

structure SymbolicCall where
  caller : Name
  callee : Name
  path : List Nat
  returnLabel : Label
  continuation : ControlPoint
  deriving Repr

structure BuildState where
  /-- Cons in reverse order so kernel reduction does not copy every array prefix. -/
  items : List Item := []
  nodes : List SymbolicNode := []
  calls : List SymbolicCall := []
  fresh : Nat := 0
  deriving Repr

abbrev Build := StateT BuildState LowerM

def emit (item : Item) : Build Unit := modify fun s => { s with items := item :: s.items }
def ins (i : Arm64.Instr) : Build Unit := emit (.instruction i)
def mark (label : Label) : Build Unit := emit (.label label)
def freshLabel : Build Label := do
  let s ← get
  set { s with fresh := s.fresh+1 }
  return "L" ++ toString s.fresh

def functionLabel (name : Name) : Label := "function:" ++ name
def returnLabel (name : Name) : Label := "return:" ++ name

def move (dst src : Arm64.Reg) : Build Unit :=
  ins (.logical .x64 .orr false dst 31 (.shifted src .lsl 0))

def constant (dst : Arm64.Reg) (value : BitVec 64) : Build Unit := do
  ins (.moveWide .x64 .movz dst (value.extractLsb' 0 16) 0)
  for k in [1:4] do
    let part := value.extractLsb' (16*k) 16
    if part != 0 then ins (.moveWide .x64 .movk dst part (16*k))

def addReg (dst lhs rhs : Arm64.Reg) : Build Unit :=
  ins (.addSub .x64 false false dst lhs (.shifted rhs .lsl 0))

/-- x17 is reserved for materializing offsets. No recipe keeps a value in x17. -/
def memoryAt (load : Bool) (size : Arm64.Size) (reg base : Arm64.Reg) (offset : Nat) : Build Unit := do
  if offset % size.bytes == 0 && offset / size.bytes < 4096 then
    ins (.memory load size reg base (.offset (BitVec.ofNat 64 offset)))
  else
    constant 17 (BitVec.ofNat 64 offset)
    addReg 17 base 17
    ins (.memory load size reg 17 (.offset 0))

def slot (load : Bool) (reg : Arm64.Reg) (frame : FunctionFrame) (offset : Nat) : Build Unit :=
  memoryAt load .x reg 6 (frame.offset + offset)

def sizeOf : Ty → LowerM Arm64.Size
  | .bool | .int .w8 .. => .ok .b
  | .int .w16 .. => .ok .h
  | .int .w32 .. => .ok .w
  | .int .w64 .. => .ok .x
  | .lane128 => .error (.unsupported "lane128 home")

def bitsOf : Ty → Nat
  | .bool => 1 | .int w .. => w.bits | .lane128 => 128

def normalize (reg : Arm64.Reg) (ty : Ty) : Build Unit := do
  if bitsOf ty < 64 then ins (.bitfield .x64 false reg reg 0 (bitsOf ty - 1))

def signedExtend (reg : Arm64.Reg) (ty : Ty) (sign : Signedness) : Build Unit := do
  if sign == .signed && bitsOf ty < 64 then
    ins (.bitfield .x64 true reg reg 0 (bitsOf ty - 1))

def home (frame : FunctionFrame) (name : Name) : LowerM Home :=
  requireSome (frame.homes.find? (·.name == name)) ("unknown home: " ++ name)

def descriptor (frame : FunctionFrame) (name : Name) : LowerM DescriptorHome :=
  requireSome (frame.descriptors.find? (·.name == name)) ("unknown descriptor: " ++ name)

def homeRegister (r : Fin 31) : Arm64.Reg := BitVec.ofNat 5 r.val

/-- Forwarding an inout reads its address slot, preserving ancestor identity. -/
def homePointer (frame : FunctionFrame) (h : Home) (dst : Arm64.Reg) : Build Unit := do
  if h.indirect then slot true dst frame h.offset
  else
    constant dst (BitVec.ofNat 64 (frame.offset + h.offset))
    addReg dst 6 dst

def readHome (frame : FunctionFrame) (h : Home) (dst : Arm64.Reg) : Build Unit := do
  if h.indirect then
    slot true 16 frame h.offset
    memoryAt true (← sizeOf h.ty) dst 16 0
  else if let some r := h.register then move dst (homeRegister r)
  else memoryAt true (← sizeOf h.ty) dst 6 (frame.offset + h.offset)

def writeHome (frame : FunctionFrame) (h : Home) (src : Arm64.Reg) : Build Unit := do
  if h.indirect then
    slot true 16 frame h.offset
    memoryAt false (← sizeOf h.ty) src 16 0
  else if let some r := h.register then move (homeRegister r) src
  else memoryAt false (← sizeOf h.ty) src 6 (frame.offset + h.offset)

/-- Spill all assigned registers, including those whose IR cells are undefined. -/
def spill (frame : FunctionFrame) (load : Bool) : Build Unit := do
  for h in frame.homes do
    if let some r := h.register then slot load (homeRegister r) frame h.offset

structure Context where
  program : Program
  allocation : AllocationCandidate
  fn : Function
  frame : FunctionFrame
  types : Frame
  locations : Std.TreeMap Name Home Ord.compare

def contextHome (ctx : Context) (name : Name) : LowerM Home :=
  requireSome (ctx.locations.get? name) ("unknown home: " ++ name)

/-- Constants have immutable implicit descriptors; mutable descriptors are always reloaded. -/
def bufferPart (ctx : Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg) : Build Unit := do
  if buffer == ctx.program.entry.frameArea then
    throw (.unsupported "executable access to private frame arena")
  if let some pool := ctx.program.constants.find? (·.name == buffer) then
    if length then constant dst (BitVec.ofNat 64 pool.bytes.length)
    else emit (.adr dst pool.name)
  else
    let d ← descriptor ctx.frame buffer
    slot true dst ctx.frame (if length then d.lengthOffset else d.baseOffset)

/-- Validation has already checked operand compatibility. Lowering needs only
the result width/sign and the checked local type, without repeated list scans. -/
def expressionType (ctx : Context) : Expr → LowerM Ty
  | .local name => return (← contextHome ctx name).ty
  | .lit (.bool _) => .ok .bool
  | .lit (.bits width _) => .ok (.int width .unsigned)
  | .len _ => .ok (.int .w64 .unsigned .size)
  | .unary op sign arg => do
    let .int width _ _ ← expressionType ctx arg
      | .error (.unsupported "noninteger unary operand")
    return if op == .ctz || op == .clz then .int .w32 .unsigned else .int width sign
  | .binary op sign lhs _ => do
    match op with
    | .eq | .ne | .lt | .le | .gt | .ge => return .bool
    | _ =>
      let .int width _ _ ← expressionType ctx lhs
        | .error (.unsupported "noninteger binary operand")
      return .int width sign
  | .andThen .. | .orElse .. | .boolNot .. | .inRange .. | .safe .. => .ok .bool
  | .cast width sign _ => .ok (.int width sign)
  | .lit (.lane128 _) | .lane .. => .error (.unsupported "lane128 expression type")

def compare (lhs rhs : Arm64.Reg) : Build Unit :=
  ins (.addSub .x64 true true 31 lhs (.shifted rhs .lsl 0))

/-- The select tests the inverse condition, so its false arm constructs one. -/
def setCondition (dst : Arm64.Reg) (condition : Nat) : Build Unit :=
  ins (.select .x64 .csinc dst 31 31 (BitVec.ofNat 4 (condition ^^^ 1)))

def comparisonCondition (op : BinOp) (sign : Signedness) : Nat :=
  match op with
  | .eq => 0 | .ne => 1
  | .lt => if sign == .signed then 11 else 3
  | .le => if sign == .signed then 13 else 9
  | .gt => if sign == .signed then 12 else 8
  | .ge => if sign == .signed then 10 else 2
  | _ => 0

/-- All expressions return in x0. At depth d, slot d protects the left operand. -/
def expression (ctx : Context) (depth : Nat) (e : Expr) : Build Unit := do
  if depth ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries")
  match e with
  | .local name => readHome ctx.frame (← contextHome ctx name) 0
  | .lit (.bool b) => constant 0 (if b then 1 else 0)
  | .lit (.bits _ b) => constant 0 (b.setWidth 64)
  | .lit (.lane128 _) => throw (.unsupported "lane128 literal")
  | .len buffer => bufferPart ctx buffer true 0
  | .unary op sign arg =>
    expression ctx (depth+1) arg
    let ty ← expressionType ctx arg
    match op with
    | .neg => ins (.addSub .x64 true false 0 31 (.shifted 0 .lsl 0)); normalize 0 ty
    | .not => ins (.logical .x64 .orr true 0 31 (.shifted 0 .lsl 0)); normalize 0 ty
    | .clz | .ctz =>
      signedExtend 0 ty sign
      if op == .ctz then ins (.bit .x64 .rbit 0 0)
      ins (.bit .x64 .clz 0 0)
  | .binary op sign lhs rhs =>
    if op == .div || op == .rem then throw (.unsupported "integer division/remainder")
    expression ctx (depth+1) lhs
    slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
    expression ctx (depth+1) rhs
    move 1 0
    slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)
    let ty ← expressionType ctx lhs
    match op with
    | .add | .sub =>
      ins (.addSub .x64 (op == .sub) false 0 0 (.shifted 1 .lsl 0)); normalize 0 ty
    | .mul => ins (.multiply .x64 false 0 0 1 31); normalize 0 ty
    | .and | .or | .xor =>
      ins (.logical .x64 (if op == .and then .and else if op == .or then .orr else .eor)
        false 0 0 (.shifted 1 .lsl 0))
      normalize 0 ty
    | .shl | .shr =>
      if op == .shr then signedExtend 0 ty sign
      ins (.shiftVar .x64 (if op == .shl then .lsl else if sign == .signed then .asr else .lsr) 0 0 1)
      normalize 0 ty
    | .eq | .ne | .lt | .le | .gt | .ge =>
      signedExtend 0 ty sign
      signedExtend 1 ty sign
      compare 0 1
      setCondition 0 (comparisonCondition op sign)
    | .div | .rem => throw (.unsupported "integer division/remainder")
  | .andThen lhs rhs | .orElse lhs rhs =>
    let doneLabel ← freshLabel
    expression ctx (depth+1) lhs
    let shortTrue := match e with | .orElse .. => true | _ => false
    emit (.compareBranch .x64 shortTrue 0 doneLabel)
    expression ctx (depth+1) rhs
    mark doneLabel
  | .boolNot arg =>
    expression ctx (depth+1) arg
    constant 1 1
    ins (.logical .x64 .eor false 0 0 (.shifted 1 .lsl 0))
  | .cast width sign arg =>
    expression ctx (depth+1) arg
    signedExtend 0 (← expressionType ctx arg) sign
    normalize 0 (.int width .unsigned)
  | .inRange sign arg lo hi =>
    expression ctx (depth+1) arg
    let ty ← expressionType ctx arg
    let bits := bitsOf ty
    let domainLo : Int := if sign == .signed then -(2^(bits-1) : Nat) else 0
    let domainHi : Int := if sign == .signed then (2^(bits-1) : Nat)-1 else (2^bits : Nat)-1
    if hi < domainLo || domainHi < lo || hi < lo then constant 0 0
    else
      signedExtend 0 ty sign
      let failed ← freshLabel
      let doneLabel ← freshLabel
      if domainLo < lo then
        constant 1 (BitVec.ofInt 64 lo)
        compare 0 1
        emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .lt sign)) failed)
      if hi < domainHi then
        constant 1 (BitVec.ofInt 64 hi)
        compare 0 1
        emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .gt sign)) failed)
      constant 0 1
      emit (.branch false doneLabel)
      mark failed
      constant 0 0
      mark doneLabel
  | .safe .. => throw (.unsupported "executable safe expression")
  | .lane .. => throw (.unsupported "executable lane expression")
termination_by structural e

end Validator.Lower.FragmentV1.Certificate
