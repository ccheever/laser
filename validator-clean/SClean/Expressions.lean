import SPromote.WordView
import SPromote.PureSound

/-!
[inferred] A small, total expression language for scalar instructions. Producer
value numbers are merely syntax; their meanings are the actual Arm64 operators.
-- @ref LLP 0002.003#34-producers — generic scalar expressions support checked forwarding and dead values.
-/
namespace SClean.Expressions
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

inductive Operation where
  | narrow (width : Arm64.Width)
  | shift (width : Arm64.Width) (kind : Shift) (amount : Nat)
  | extend (width : Arm64.Width) (kind : Extend) (amount : Nat)
  | add (width : Arm64.Width) (subtract : Bool) (flags : Bool)
  | logic (width : Arm64.Width) (kind : Logic) (invert : Bool) (flags : Bool)
  | wide (width : Arm64.Width) (kind : MoveWide) (immediate : BitVec 16) (amount : Nat)
  | field (width : Arm64.Width) (signed : Bool) (rotate top : Nat)
  | shiftVar (width : Arm64.Width) (kind : Shift)
  | multiply (width : Arm64.Width) (subtract : Bool)
  | select (width : Arm64.Width) (kind : Select) (condition : BitVec 4)
  | bit (width : Arm64.Width) (kind : BitOp)
  deriving Repr, DecidableEq, BEq

def Operation.eval (operation : Operation) (a b c d : Addr) : Addr :=
  match operation with
  | .narrow w => (a.setWidth w.bits).setWidth 64
  | .shift w kind amount => (Arm64.shift kind (a.setWidth w.bits) amount).setWidth 64
  | .extend w kind amount => ((Arm64.extend kind a <<< amount).setWidth w.bits).setWidth 64
  | .add w sub flags =>
    let result := addWithCarry (a.setWidth w.bits) (if sub then ~~~(b.setWidth w.bits) else b.setWidth w.bits) sub
    if flags then SPromote.WordView.flagsWord result.2 else result.1.setWidth 64
  | .logic w kind invert flags =>
    let lhs := a.setWidth w.bits
    let rhs := if invert then ~~~(b.setWidth w.bits) else b.setWidth w.bits
    let result : BitVec w.bits := match kind with | .and | .ands => lhs &&& rhs | .orr => lhs ||| rhs | .eor => lhs ^^^ rhs
    if flags then SPromote.WordView.flagsWord ⟨result.msb,result == 0,false,false⟩ else result.setWidth 64
  | .wide w kind immediate amount =>
    let literal := immediate.setWidth w.bits <<< amount
    let result := match kind with
      | .movz => literal
      | .movn => ~~~literal
      | .movk => ((a.setWidth w.bits) &&& ~~~((65535 : BitVec w.bits) <<< amount)) ||| literal
    result.setWidth 64
  | .field w signed rotate top =>
    let masks := (decodeBitMasks w (w == .x64) top rotate false).getD (0,0)
    let src := a.setWidth w.bits
    let bottom := src.rotateRight rotate &&& masks.1.setWidth w.bits
    let high := if signed && src.getLsbD top then ~~~(0 : BitVec w.bits) else 0
    ((high &&& ~~~(masks.2.setWidth w.bits)) ||| (bottom &&& masks.2.setWidth w.bits)).setWidth 64
  | .shiftVar w kind =>
    let amount := (b.setWidth w.bits) &&& BitVec.ofNat w.bits (w.bits-1)
    (Arm64.shift kind (a.setWidth w.bits) amount.toNat).setWidth 64
  | .multiply w sub =>
    let product := (a.setWidth w.bits) * (b.setWidth w.bits)
    (if sub then (c.setWidth w.bits)-product else (c.setWidth w.bits)+product).setWidth 64
  | .select w kind cond =>
    let other := match kind with
      | .csel => b.setWidth w.bits
      | .csinc => b.setWidth w.bits + 1
      | .csinv => ~~~(b.setWidth w.bits)
      | .csneg => -(b.setWidth w.bits)
    (if Arm64.condition (flagsOfBits (d.setWidth 4)) cond then a.setWidth w.bits else other).setWidth 64
  | .bit w kind =>
    let value := a.setWidth w.bits
    let result := match kind with
      | .rbit => value.reverse
      | .clz => value.clz
      | .rev => (List.range (w.bits/8)).foldl (fun acc i =>
        acc ||| ((value.extractLsb' (i*8) 8).setWidth w.bits <<< (w.bits-8-i*8))) 0
    result.setWidth 64

structure Variable where
  kind : Nat
  index : Nat
  location : Nat
  deriving Repr, DecidableEq, BEq

inductive Term where
  | input (location : Variable)
  | literal (value : Addr)
  | apply (operation : Operation) (a b c d : Term)
  deriving Repr, DecidableEq, BEq

def Term.eval (values : Variable → Addr) : Term → Addr
  | .input location => values location
  | .literal value => value
  | .apply operation a b c d => operation.eval (a.eval values) (b.eval values) (c.eval values) (d.eval values)

def zero : Term := .literal 0

def apply (operation : Operation) (a : Term) (b c d : Term := zero) : Term :=
  match a,b,c,d with
  | .literal av,.literal bv,.literal cv,.literal dv => .literal (operation.eval av bv cv dv)
  | _,_,_,_ => .apply operation a b c d

@[simp] theorem apply_eval (values : Variable → Addr) (operation : Operation) (a b c d : Term) :
    (apply operation a b c d).eval values = operation.eval (a.eval values) (b.eval values) (c.eval values) (d.eval values) := by
  cases a <;> cases b <;> cases c <;> cases d <;> rfl

def read (values : Nat → Term) (register : Reg) (stack : Bool := false) : Term :=
  if register.toNat < 31 then values register.toNat else if stack then values 33 else zero

def operand (values : Nat → Term) (width : Arm64.Width) : Arm64.Operand → Term
  | .imm value => apply (.narrow width) (.literal value)
  | .shifted register shift amount => apply (.shift width shift amount) (read values register)
  | .extended register extend amount => apply (.extend width extend amount) (read values register)

def view (state : Arm64.State) (location : Nat) : Addr :=
  if h : location < 31 then state.x ⟨location,h⟩
  else if location = 32 then SPromote.WordView.flagsWord state.flags
  else if location = 33 then state.sp else 0

def Holds (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State) : Prop :=
  ∀ location, location < 31 ∨ location = 32 ∨ location = 33 →
    (values location).eval environment = view state location

theorem flags_roundtrip (flags : Arm64.Flags) :
    flagsOfBits ((SPromote.WordView.flagsWord flags).setWidth 4) = flags := by
  rcases flags with ⟨n,z,c,v⟩
  cases n <;> cases z <;> cases c <;> cases v <;> decide +kernel

theorem read_eval (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (holds : Holds values environment state) (register : Reg) (stack : Bool) :
    (read values register stack).eval environment = state.readX register stack := by
  unfold read Arm64.State.readX
  by_cases valid : register.toNat < 31
  · simp only [valid,↓reduceIte,↓reduceDIte]
    simpa [view,valid] using holds register.toNat (Or.inl valid)
  · simp only [valid,↓reduceIte,↓reduceDIte]
    cases stack with
    | false => rfl
    | true => exact holds 33 (by simp)

theorem operand_eval (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (holds : Holds values environment state) (width : Arm64.Width) (rhs : Arm64.Operand) :
    ((operand values width rhs).eval environment).setWidth width.bits = Arm64.operand state width rhs := by
  cases rhs with
  | imm value => cases width <;> simp [operand,Operation.eval,Term.eval,Arm64.operand,Arm64.Width.bits,BitVec.setWidth_setWidth_of_le]
  | shifted register shift amount =>
    simp only [operand,apply_eval,Operation.eval,read_eval values environment state holds]
    cases width <;> simp [Arm64.operand,Arm64.State.read,Arm64.Width.bits,BitVec.setWidth_setWidth_of_le]
  | extended register extend amount =>
    simp only [operand,apply_eval,Operation.eval,read_eval values environment state holds]
    cases width <;> simp [Arm64.operand,Arm64.Width.bits,BitVec.setWidth_setWidth_of_le]

/-- Terms may be replaced only by a kernel-checked equality or by computation
on literal operands. Python equality claims never enter the interpretation. -/
theorem checked_equal (left right : Term) (checked : decide (left = right) = true)
    (environment : Variable → Addr) : left.eval environment = right.eval environment := by
  exact congrArg (Term.eval environment) (of_decide_eq_true checked)

#print axioms flags_roundtrip
#print axioms operand_eval
#print axioms checked_equal
end SClean.Expressions
