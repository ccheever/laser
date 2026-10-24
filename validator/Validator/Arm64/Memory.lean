import Validator.Arm64.ALU

namespace Validator.Arm64

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] fetch and data accesses share Mem, including unaligned accesses.
def address (s : State) (rn : Reg) (mode : Address) : BitVec 64 × Option (BitVec 64) :=
  let base := s.readX rn true
  match mode with
  | .offset off => (base + off, none)
  | .reg rm ext amount => (base + (extend ext (s.readX rm) <<< amount), none)
  | .pre off => (base + off, some (base + off))
  | .post off => (base, some (base + off))

def writeback (s : State) (rn : Reg) (wb : Option (BitVec 64)) : State :=
  match wb with | none => s | some x => s.writeX rn x true

def execMemory (s : State) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address) : State :=
  let (addr, wb) := address s rn mode
  let t := if load then
      if size == .q then s.writeV rt ((s.mem.readLE addr 16).setWidth 128)
      else s.writeX rt ((s.mem.readLE addr size.bytes).setWidth 64)
    else
      let value := if size == .q then s.readV rt else (s.readX rt).setWidth 128
      { s with mem := s.mem.writeLE addr size.bytes (value.setWidth (8*size.bytes)) }
  writeback t rn wb

def execPair (s : State) (load : Bool) (w : Width) (rt rt2 rn : Reg) (mode : Address) : State :=
  let (addr, wb) := address s rn mode
  let bytes := w.bits / 8
  let addr2 := addr + BitVec.ofNat 64 bytes
  let t := if load then
      let t := s.writeX rt ((s.mem.readLE addr bytes).setWidth 64)
      t.writeX rt2 ((s.mem.readLE addr2 bytes).setWidth 64)
    else
      let m := s.mem.writeLE addr bytes ((s.readX rt).setWidth (8*bytes))
      { s with mem := m.writeLE addr2 bytes ((s.readX rt2).setWidth (8*bytes)) }
  writeback t rn wb

def execLiteral (s : State) (vector : Bool) (rt : Reg) (off : BitVec 64) : State :=
  if vector then s.writeV rt (s.mem.readLE (s.pc + off) 16)
  else s.writeX rt (s.mem.readLE (s.pc + off) 8)

end Validator.Arm64
