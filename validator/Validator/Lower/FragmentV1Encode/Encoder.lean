import Validator.Lower.FragmentV1Encode.Api

/-!
[inferred] Scalar encodings follow the actual decoder's field assignments.
Range checks precede field packing. The final decoder check is intentional:
it also protects against decoder inventory/priority changes, as in Utf8Encode.
-- @ref LLP 0002.003#34-producers — fail closed on unrepresentable instructions.
-/
namespace Validator.Lower.FragmentV1.Encode
open Arm64

private def field (value shift : Nat) : Nat := value * 2^shift
private def regs (base : Nat) (d n : Reg) (m : Reg := 0) : BitVec 32 :=
  BitVec.ofNat 32 (base + d.toNat + field n.toNat 5 + field m.toNat 16)
private def sf : Width → Nat | .w32 => 0 | .x64 => 0x80000000
private def shiftBits : Shift → Nat | .lsl => 0 | .lsr => 1 | .asr => 2 | .ror => 3
private def extendBits : Extend → Nat
  | .uxtb => 0 | .uxth => 1 | .uxtw => 2 | .uxtx => 3
  | .sxtb => 4 | .sxth => 5 | .sxtw => 6 | .sxtx => 7
private def logicBits : Logic → Nat | .and => 0 | .orr => 1 | .eor => 2 | .ands => 3
private def sizeBits : Size → Nat
  | .b => 0 | .h => 0x40000000 | .w => 0x80000000 | .x => 0xc0000000 | .q => 0x04800000
private def sizeScale : Size → Nat | .b => 0 | .h => 1 | .w => 2 | .x => 3 | .q => 4

private def require (test : Bool) (message : String) : Except EncodeError Unit :=
  if test then .ok () else .error (.encoding message)

/-- A signed byte displacement must be aligned and representable BEFORE packing.
`toInt` permits negative offsets supplied as two's-complement `Addr` values. -/
def displacement (off : Addr) (bits scale : Nat) : Except EncodeError Nat := do
  let n := off.toInt
  let unit : Int := 2^scale
  let limit : Int := 2^(bits-1)
  require (n % unit == 0 && -limit ≤ n / unit && n / unit < limit)
    s!"displacement {n}: expected aligned signed {bits}-bit field scaled by {unit}"
  return (BitVec.ofInt bits (n / unit)).toNat

/-- Candidate generation is total and supports exactly the scalar lowering
families (plus the harmless MOVN/REV/BR/select variants already in those families).
No masking is used to turn an invalid immediate into a valid one. -/
def encodeCandidate : Instr → Except EncodeError (BitVec 32)
  | .addSub w sub flags d n rhs => do
    let base := sf w + (if sub then 0x40000000 else 0) + (if flags then 0x20000000 else 0)
    match rhs with
    | .imm v =>
      if v.toNat < 4096 then
        return regs (0x11000000 + base + field v.toNat 10) d n
      else
        require (v.toNat % 4096 == 0 && v.toNat / 4096 < 4096) "ADD/SUB immediate"
        return regs (0x11400000 + base + field (v.toNat/4096) 10) d n
    | .shifted m sh k =>
      require (sh != .ror && k < w.bits) "ADD/SUB shift"
      return regs (0x0b000000 + base + field (shiftBits sh) 22 + field k 10) d n m
    | .extended m ext k =>
      require (k ≤ 4) "ADD/SUB extension shift"
      return regs (0x0b200000 + base + field (extendBits ext) 13 + field k 10) d n m
  | .logical w op inv d n (.shifted m sh k) => do
    require (k < w.bits && (!inv || op == .and || op == .orr)) "logical shift/inversion"
    return regs (0x0a000000 + sf w + field (logicBits op) 29 +
      (if inv then 0x200000 else 0) + field (shiftBits sh) 22 + field k 10) d n m
  | .moveWide w op d imm k => do
    require (k % 16 == 0 && k < w.bits) "MOV wide shift"
    let opc := match op with | .movn => 0 | .movz => 2 | .movk => 3
    return regs (0x12800000 + sf w + field opc 29 + field (k/16) 21 + field imm.toNat 5) d 0
  | .bitfield w signed d n r t => do
    require (r < w.bits && t < w.bits) "bitfield immediate"
    return regs (0x13000000 + sf w + (if w == .x64 then 0x400000 else 0) +
      (if signed then 0 else 0x40000000) + field r 16 + field t 10) d n
  | .shiftVar w op d n m => do
    require (op != .ror) "variable ROR unsupported"
    return regs (0x1ac02000 + sf w + field (shiftBits op) 10) d n m
  | .multiply w sub d n m a =>
    .ok (regs (0x1b000000 + sf w + (if sub then 0x8000 else 0) + field a.toNat 10) d n m)
  | .adr page d off => do
    let imm ← displacement off 21 (if page then 12 else 0)
    return regs (0x10000000 + (if page then 0x80000000 else 0) +
      field (imm % 4) 29 + field (imm/4) 5) d 0
  | .branch link off => do
    let imm ← displacement off 26 2
    return BitVec.ofNat 32 (0x14000000 + (if link then 0x80000000 else 0) + imm)
  | .branchCond cond off => do
    let imm ← displacement off 19 2
    return BitVec.ofNat 32 (0x54000000 + field imm 5 + cond.toNat)
  | .compareBranch w nz r off => do
    let imm ← displacement off 19 2
    return BitVec.ofNat 32 (0x34000000 + sf w + (if nz then 0x1000000 else 0) + field imm 5 + r.toNat)
  | .branchReg r ret => .ok (regs (if ret then 0xd65f0000 else 0xd61f0000) 0 r)
  | .select w op d n m cond =>
    .ok (regs (0x1a800000 + sf w + field cond.toNat 12 + (match op with
      | .csel => 0 | .csinc => 0x400 | .csinv => 0x40000000 | .csneg => 0x40000400)) d n m)
  | .bit w op d n =>
    .ok (regs (sf w + (match op with
      | .rbit => 0x5ac00000 | .clz => 0x5ac01000
      | .rev => if w == .w32 then 0x5ac00800 else 0x5ac00c00)) d n)
  | .memory load size t n (.offset off) => do
    require (size != .q) "vector memory outside scalar lowering"
    require (off.toNat % size.bytes == 0 && off.toNat / size.bytes < 4096) "unsigned memory offset"
    return regs (0x39000000 + sizeBits size + (if load then 0x400000 else 0) +
      field (off.toNat/size.bytes) 10) t n
  | .memory load size t n (.reg m ext k) => do
    require (size != .q && (ext == .uxtw || ext == .uxtx || ext == .sxtw || ext == .sxtx) &&
      (k == 0 || k == sizeScale size)) "memory register offset/shift"
    return regs (0x38200800 + sizeBits size + (if load then 0x400000 else 0) +
      field (extendBits ext) 13 + (if k == 0 then 0 else 0x1000)) t n m
  | _ => .error (.encoding "unsupported scalar encoding form")

/-- Validate the requested *instruction*, including every decoded operand;
checking only an opcode or a truncated field would be insufficient. -/
def checkedEncode (instruction : Instr) : Except EncodeError (BitVec 32) := do
  let word ← encodeCandidate instruction
  if Arm64.decode word = some instruction then return word
  else .error (.encoding "candidate does not decode to the requested instruction")

/-- A single decoder-validation lemma applies to every candidate form. Unlike
an unchecked encoder it also rejects any unrepresentable decoded operand. -/
theorem checkedEncode_roundTrip (instruction : Instr) (word : BitVec 32)
    (h : checkedEncode instruction = .ok word) : Arm64.decode word = some instruction := by
  unfold checkedEncode at h
  cases hc : encodeCandidate instruction with
  | error e => simp [hc, bind, pure, Except.bind, Except.pure] at h
  | ok candidate =>
    simp only [hc, bind, pure, Except.bind, Except.pure] at h
    split at h
    · rename_i decoded
      cases h
      exact decoded
    · cases h

/-- The frozen compiler interface can use this projection directly. -/
theorem EncodeRoundTrip (compiler : Compiler)
    (h : compiler.checkedEncode = checkedEncode) : FragmentV1.EncodeRoundTrip compiler := by
  intro i word encoded
  exact checkedEncode_roundTrip i word (by simpa [h] using encoded)

#print axioms checkedEncode_roundTrip
#print axioms EncodeRoundTrip

end Validator.Lower.FragmentV1.Encode
