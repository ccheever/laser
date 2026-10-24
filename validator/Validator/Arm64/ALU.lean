import Validator.Arm64.Types

namespace Validator.Arm64

-- @ref LLP 0002.003#2-the-precedents-and-the-route-they-point-to — [inferred] bit-vector operations expose the arithmetic to proofs.
def shift {n : Nat} (op : Shift) (x : BitVec n) (amount : Nat) : BitVec n :=
  match op with
  | .lsl => x <<< amount | .lsr => x >>> amount
  | .asr => x.sshiftRight amount | .ror => x.rotateRight amount

def extend (e : Extend) (x : BitVec 64) : BitVec 64 :=
  match e with
  | .uxtb => (x.setWidth 8).setWidth 64 | .uxth => (x.setWidth 16).setWidth 64
  | .uxtw => (x.setWidth 32).setWidth 64 | .uxtx => x
  | .sxtb => (x.setWidth 8).signExtend 64 | .sxth => (x.setWidth 16).signExtend 64
  | .sxtw => (x.setWidth 32).signExtend 64 | .sxtx => x

def operand (s : State) (w : Width) : Operand → BitVec w.bits
  | .imm v => v.setWidth w.bits
  | .shifted r op n => shift op (s.read w r) n
  | .extended r e n => (extend e (s.readX r) <<< n).setWidth w.bits

def flagsOfBits (v : BitVec 4) : Flags :=
  ⟨v.getLsbD 3, v.getLsbD 2, v.getLsbD 1, v.getLsbD 0⟩

def condition (f : Flags) (cond : BitVec 4) : Bool :=
  let base := match cond.toNat / 2 with
    | 0 => f.z | 1 => f.c | 2 => f.n | 3 => f.v
    | 4 => f.c && !f.z | 5 => f.n == f.v
    | 6 => !f.z && (f.n == f.v) | _ => true
  if cond.getLsbD 0 && cond != 15 then !base else base

/-- [inferred] AddWithCarry, including unsigned carry and signed overflow. -/
def addWithCarry {n : Nat} (a b : BitVec n) (carry : Bool) : BitVec n × Flags :=
  let wide := a.setWidth (n+1) + b.setWidth (n+1) + (if carry then 1 else 0)
  let r := wide.setWidth n
  (r, ⟨r.msb, r == 0, wide.getLsbD n, (a.msb == b.msb) && (r.msb != a.msb)⟩)

/-- [inferred] Arm DecodeBitMasks; returns (wmask,tmask), or none for reserved fields.
The dynamic element width is replicated with shifts, without converting data to Nat. -/
def decodeBitMasks (w : Width) (n : Bool) (imms immr : Nat) (immediate : Bool) :
    Option (BitVec 64 × BitVec 64) := do
  let encoded : BitVec 7 := (if n then 64 else 0) ||| (~~~(BitVec.ofNat 7 imms) &&& 63)
  let len := (List.range 7).reverse.find? (encoded.getLsbD ·)
  let len ← len
  if len < 1 then none else do
    let esize := 2^len
    if esize > w.bits then none else do
      let levels := esize - 1
      let s := imms % esize
      let r := immr % esize
      if immediate && s == levels then none else do
        let d := (BitVec.ofNat 6 s - BitVec.ofNat 6 r).toNat % esize
        let ones := fun k => ((1#64 <<< k) - 1)
        let elem := ones (s+1)
        let rotated := ((elem >>> r) ||| (elem <<< (esize-r))) &&& ones esize
        let replicate := fun (x : BitVec 64) => (List.range (w.bits / esize)).foldl
          (fun acc i => acc ||| (x <<< (i*esize))) (0#64)
        return (replicate rotated, replicate (ones (d+1)))

def execAdd (s : State) (w : Width) (sub setFlags : Bool) (rd rn : Reg) (rhs : Operand) : State :=
  let spAllowed := match rhs with | .shifted .. => false | _ => true
  let a := s.read w rn spAllowed
  let b := operand s w rhs
  let (r, f) := addWithCarry a (if sub then ~~~b else b) sub
  let t := s.write w rd r (spAllowed && !setFlags)
  if setFlags then { t with flags := f } else t

def execLogical (s : State) (w : Width) (op : Logic) (inv : Bool) (rd rn : Reg) (rhs : Operand) : State :=
  let a := s.read w rn
  let b := operand s w rhs
  let b := if inv then ~~~b else b
  let r := match op with | .and | .ands => a &&& b | .orr => a ||| b | .eor => a ^^^ b
  let spAllowed := match rhs with | .imm _ => op != .ands | _ => false
  let t := s.write w rd r spAllowed
  if op == .ands then { t with flags := ⟨r.msb, r == 0, false, false⟩ } else t

def execMoveWide (s : State) (w : Width) (op : MoveWide) (rd : Reg) (imm : BitVec 16) (amount : Nat) : State :=
  let v := imm.setWidth w.bits <<< amount
  let r := match op with
    | .movz => v | .movn => ~~~v
    | .movk => (s.read w rd &&& ~~~((65535 : BitVec w.bits) <<< amount)) ||| v
  s.write w rd r

def execBitfield (s : State) (w : Width) (signed : Bool) (rd rn : Reg) (r t : Nat) : State :=
  let masks := (decodeBitMasks w (w == .x64) t r false).getD (0, 0)
  let src := s.read w rn
  let bot := src.rotateRight r &&& masks.1.setWidth w.bits
  let top := if signed && src.getLsbD t then ~~~(0 : BitVec w.bits) else 0
  s.write w rd ((top &&& ~~~(masks.2.setWidth w.bits)) ||| (bot &&& masks.2.setWidth w.bits))

def execBit (s : State) (w : Width) (op : BitOp) (rd rn : Reg) : State :=
  let x := s.read w rn
  let r := match op with
    | .rbit => x.reverse | .clz => x.clz
    | .rev => (List.range (w.bits/8)).foldl (fun acc i =>
        acc ||| ((x.extractLsb' (i*8) 8).setWidth w.bits <<< (w.bits-8-i*8))) 0
  s.write w rd r

end Validator.Arm64
