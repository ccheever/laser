import Validator.Arm64.ALU

namespace Validator.Arm64

-- @ref LLP 0002.003#4-sequence-gates-and-cost — [inferred] S1 accepts only the showcase instruction families.
private def field (b : BitVec 32) (lo count : Nat) : Nat := (b.extractLsb' lo count).toNat
private def reg (b : BitVec 32) (lo : Nat) : Reg := b.extractLsb' lo 5
private def bit (b : BitVec 32) (i : Nat) : Bool := b.getLsbD i
private def matchBits (b : BitVec 32) (mask value : BitVec 32) : Bool := b &&& mask == value
private def width (b : BitVec 32) : Width := if bit b 31 then .x64 else .w32
private def signedField (b : BitVec 32) (lo count scale : Nat) : BitVec 64 :=
  (b.extractLsb' lo count).signExtend 64 <<< scale
private def shiftOf : Nat → Shift | 0 => .lsl | 1 => .lsr | 2 => .asr | _ => .ror
private def extendOf : Nat → Extend
  | 0 => .uxtb | 1 => .uxth | 2 => .uxtw | 3 => .uxtx
  | 4 => .sxtb | 5 => .sxth | 6 => .sxtw | _ => .sxtx
private def logicOf : Nat → Logic | 0 => .and | 1 => .orr | 2 => .eor | _ => .ands
private def sizeOf : Nat → Size | 0 => .b | 1 => .h | 2 => .w | _ => .x

private def decodeMemory (b : BitVec 32) : Option Instr := do
  let rt := reg b 0
  let rn := reg b 5
  let scalar := !(bit b 26) && !(bit b 23)
  let quad := bit b 26 && field b 30 2 == 0 && bit b 23
  let size := if quad then Size.q else sizeOf (field b 30 2)
  let scale := if quad then 4 else field b 30 2
  let load := bit b 22
  if matchBits b 0x3b000000 0x39000000 && (scalar || quad) then
    return .memory load size rt rn (.offset ((b.extractLsb' 10 12).setWidth 64 <<< scale))
  if matchBits b 0x3b200c00 0x38200800 && (scalar || quad) then
    let opt := field b 13 3
    if opt != 2 && opt != 3 && opt != 6 then none else
      return .memory load size rt rn (.reg (reg b 16) (extendOf opt) (if bit b 12 then scale else 0))
  if matchBits b 0x3b200000 0x38000000 && (scalar || quad) then
    let imm := signedField b 12 9 0
    let mode := field b 10 2
    let addr ← match mode with
      | 1 => some (.post imm) | 3 => some (.pre imm)
      | 0 => if scalar && (size == .w || size == .x || (size == .b && load)) then some (.offset imm) else none
      | _ => none
    if mode != 0 && scalar && rn == rt && rn != 31 then none else
      return .memory load size rt rn addr
  if matchBits b 0x7e000000 0x28000000 then
    let w := width b
    let rt2 := reg b 10
    let imm := signedField b 15 7 (if w == .x64 then 3 else 2)
    let mode := field b 23 2
    let addr ← match mode with
      | 1 => some (.post imm) | 2 => some (.offset imm) | 3 => some (.pre imm) | _ => none
    if (load && rt == rt2) || (mode != 2 && rn != 31 && (rn == rt || rn == rt2)) then none else
      return .pair load w rt rt2 rn addr
  if matchBits b 0xff000000 0x58000000 then
    return .literal false rt (signedField b 5 19 2)
  if matchBits b 0xff000000 0x9c000000 then
    return .literal true rt (signedField b 5 19 2)
  -- [inferred] Single-register LD1/ST1 share Q load/store effects; no other structures are accepted.
  if matchBits b 0xffbffc00 0x4c007000 then
    return .memory load .q rt rn (.offset 0)
  if matchBits b 0xfffffc00 0x4cdf7000 then
    return .memory load .q rt rn (.post 16)
  none

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] extend acceptance without changing the original memory parser or old decoded results.
private def decodeMemoryWithSXTX (b : BitVec 32) : Option Instr :=
  decodeMemory b <|> do
    if !matchBits b 0x3b200c00 0x38200800 || field b 13 3 != 7 then none else
      let original ← decodeMemory (b ^^^ 0x00008000)
      match original with
      | .memory load size rt rn (.reg rm _ amount) =>
        some (.memory load size rt rn (.reg rm .sxtx amount))
      | _ => none

private theorem decodeMemoryWithSXTX_preserves (b : BitVec 32) (i : Instr)
    (old : decodeMemory b = some i) : decodeMemoryWithSXTX b = some i := by
  simp [decodeMemoryWithSXTX, old]

private def decodeALU (b : BitVec 32) : Option Instr := do
  let w := width b
  let rd := reg b 0
  let rn := reg b 5
  let rm := reg b 16
  if matchBits b 0x1f800000 0x11000000 then
    return .addSub w (bit b 30) (bit b 29) rd rn
      (.imm ((b.extractLsb' 10 12).setWidth 64 <<< (if bit b 22 then 12 else 0)))
  if matchBits b 0x1f200000 0x0b000000 then
    let sh := field b 22 2
    let amount := field b 10 6
    if sh == 3 || amount >= w.bits then none else
      return .addSub w (bit b 30) (bit b 29) rd rn (.shifted rm (shiftOf sh) amount)
  if matchBits b 0x1fe00000 0x0b200000 then
    let amount := field b 10 3
    if amount > 4 then none else
      return .addSub w (bit b 30) (bit b 29) rd rn (.extended rm (extendOf (field b 13 3)) amount)
  if matchBits b 0x1f000000 0x0a000000 then
    let amount := field b 10 6
    let opc := field b 29 2
    -- [inferred] EON and BICS are outside this lane's enumerated subset.
    if amount >= w.bits || (bit b 21 && (opc == 2 || opc == 3)) then none else
      return .logical w (logicOf opc) (bit b 21) rd rn (.shifted rm (shiftOf (field b 22 2)) amount)
  if matchBits b 0x1f800000 0x12000000 then
    if w == .w32 && bit b 22 then none else do
      let masks ← decodeBitMasks w (bit b 22) (field b 10 6) (field b 16 6) true
      return .logical w (logicOf (field b 29 2)) false rd rn (.imm masks.1)
  if matchBits b 0x1f800000 0x12800000 then
    let opc := field b 29 2
    let hw := field b 21 2
    if opc == 1 || (w == .w32 && hw > 1) then none else
      return .moveWide w (if opc == 0 then .movn else if opc == 2 then .movz else .movk)
        rd (b.extractLsb' 5 16) (16*hw)
  if matchBits b 0x1f800000 0x13000000 then
    let opc := field b 29 2
    let r := field b 16 6
    let t := field b 10 6
    if (opc != 0 && opc != 2) || bit b 22 != bit b 31 || r >= w.bits || t >= w.bits then none else
      return .bitfield w (opc == 0) rd rn r t
  if matchBits b 0x7fe0fc00 0x1ac02000 then return .shiftVar w .lsl rd rn rm
  if matchBits b 0x7fe0fc00 0x1ac02400 then return .shiftVar w .lsr rd rn rm
  if matchBits b 0x7fe0fc00 0x1ac02800 then return .shiftVar w .asr rd rn rm
  if matchBits b 0x7fe00000 0x1b000000 then
    return .multiply w (bit b 15) rd rn rm (reg b 10)
  if matchBits b 0x1f000000 0x10000000 then
    let imm : BitVec 21 := (b.extractLsb' 5 19 ++ b.extractLsb' 29 2)
    return .adr (bit b 31) rd (imm.signExtend 64 <<< (if bit b 31 then 12 else 0))
  if matchBits b 0x7ffffc00 0x5ac00000 then return .bit w .rbit rd rn
  if matchBits b 0x7ffffc00 0x5ac01000 then return .bit w .clz rd rn
  if (w == .w32 && matchBits b 0xfffffc00 0x5ac00800) ||
      (w == .x64 && matchBits b 0xfffffc00 0xdac00c00) then return .bit w .rev rd rn
  none

private def decodeControl (b : BitVec 32) : Option Instr := do
  let w := width b
  let rd := reg b 0
  let rn := reg b 5
  let rm := reg b 16
  if matchBits b 0x7c000000 0x14000000 then return .branch (bit b 31) (signedField b 0 26 2)
  if matchBits b 0xff000010 0x54000000 then return .branchCond (b.extractLsb' 0 4) (signedField b 5 19 2)
  if matchBits b 0x7e000000 0x34000000 then return .compareBranch w (bit b 24) rd (signedField b 5 19 2)
  if matchBits b 0x7e000000 0x36000000 then
    return .testBranch (bit b 24) rd (field b 19 5 + if bit b 31 then 32 else 0) (signedField b 5 14 2)
  if matchBits b 0xfffffc1f 0xd61f0000 then return .branchReg rn false
  if matchBits b 0xfffffc1f 0xd65f0000 then return .branchReg rn true
  if matchBits b 0x3fe00410 0x3a400000 then
    let rhs := if bit b 11 then Operand.imm ((b.extractLsb' 16 5).setWidth 64) else .shifted rm .lsl 0
    return .condCompare w (bit b 30) rn rhs (b.extractLsb' 12 4) (b.extractLsb' 0 4)
  if matchBits b 0x3fe00800 0x1a800000 then
    let op := if bit b 30 then (if bit b 10 then Select.csneg else .csinv)
      else if bit b 10 then .csinc else .csel
    return .select w op rd rn rm (b.extractLsb' 12 4)
  none

private def decodeNeon (b : BitVec 32) : Option Instr := do
  let rd := reg b 0
  let rn := reg b 5
  let rm := reg b 16
  if matchBits b 0xfff8fc00 0x4f00e400 then
    let imm : BitVec 8 := b.extractLsb' 16 3 ++ b.extractLsb' 5 5
    return .vecMovi rd imm false
  if matchBits b 0xffffffe0 0x2f00e400 then return .vecMovi rd 0 true
  if matchBits b 0xfffffc00 0x4e010c00 then return .vecDup rd rn none
  if matchBits b 0xffe1fc00 0x4e010400 then return .vecDup rd rn (some (field b 17 4))
  if matchBits b 0xffe0fc00 0x4e000000 then return .vecTbl rd rn rm
  if matchBits b 0xffe0fc00 0x6e208c00 then return .vecCompare .eq rd rn (some rm)
  if matchBits b 0xfffffc00 0x4e209800 then return .vecCompare .eq rd rn none
  if matchBits b 0xffe0fc00 0x6e203400 then return .vecCompare .hi rd rn (some rm)
  if matchBits b 0xffe0fc00 0x6e203c00 then return .vecCompare .hs rd rn (some rm)
  let logicTable : List (BitVec 32 × VecLogic) :=
    [(0x4e201c00, .and), (0x4ea01c00, .orr), (0x6e201c00, .eor),
     (0x4e601c00, .bic), (0x4ee01c00, .orn)]
  if let some (_, op) := logicTable.find? (fun (value, _) => matchBits b 0xffe0fc00 value) then
    return .vecLogical op rd rn rm
  if matchBits b 0xfffffc00 0x6e205800 then return .vecLogical .not rd rn 0
  if matchBits b 0xffc0fc00 0x6f000400 || matchBits b 0xffc0fc00 0x4f005400 then
    let imm := field b 16 6
    let esize := if imm >= 16 then 16 else 8
    if imm < 8 || imm >= 32 then none else
      let left := bit b 29 == false
      return .vecShift left esize rd rn (if left then imm - esize else 2*esize-imm)
  if matchBits b 0xfff8fc00 0x0f088400 then
    return .vecShrn rd rn (16-field b 16 4)
  if matchBits b 0xfffffc00 0x4e31b800 then return .vecReduce .add rd rn
  if matchBits b 0xfffffc00 0x6e30a800 then return .vecReduce .umax rd rn
  if matchBits b 0xfffffc00 0x6e31a800 then return .vecReduce .umin rd rn
  if matchBits b 0xffe1fc00 0x0e013c00 then return .vecToGP .w32 8 rd rn (field b 17 4)
  if matchBits b 0xffeffc00 0x4e083c00 then return .vecToGP .x64 64 rd rn (field b 20 1)
  if matchBits b 0xfffffc00 0x9e660000 then return .vecToGP .x64 64 rd rn 0
  if matchBits b 0xfffffc00 0x1e260000 then return .vecToGP .w32 32 rd rn 0
  if matchBits b 0xffe0fc00 0x4e001c00 then
    let imm := field b 16 5
    let size := if imm % 2 == 1 then 8 else if imm % 8 == 4 then 32 else if imm % 16 == 8 then 64 else 0
    if size == 0 then none else return .vecIns size rd rn (imm / (size/4))
  if matchBits b 0xffe08400 0x6e000000 then return .vecExt rd rn rm (field b 11 4)
  none

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] decoding and mandatory hardware coverage share this form inventory.
structure Form where
  name : String
  family : String
  mask : BitVec 32
  bits : BitVec 32
  parse : BitVec 32 → Option Instr
  deriving Inhabited

private def form (name family : String) (mask bits : BitVec 32)
    (parse : BitVec 32 → Option Instr) : Form := ⟨name, family, mask, bits, parse⟩

/-- [observed] Every accepted word comes through exactly one listed form.
Widths, operations, sizes and addressing modes have separate coverage counters;
registers, immediates, conditions, shifts, extensions and lanes are sampled fields. -/
def forms : List Form := Id.run do
  let mut fs := []
  for (size, sizeBits) in [("b", 0x00000000), ("h", 0x40000000),
      ("w", 0x80000000), ("x", 0xc0000000), ("q", 0x04800000)] do
    for (op, load) in [("str", 0), ("ldr", 0x00400000)] do
      for (mode, mask, bits, family) in [
          ("unsigned", 0x3b000000, 0x39000000, "mem-unsigned"),
          ("register", 0x3b200c00, 0x38200800, "mem-register"),
          ("pre", 0x3b200c00, 0x38000c00, "mem-pre"),
          ("post", 0x3b200c00, 0x38000400, "mem-post")] do
        fs := fs ++ [form s!"{op}.{size}.{mode}" family (mask ||| 0xc4c00000)
          (bits ||| sizeBits ||| load) (if mode == "register" then decodeMemoryWithSXTX else decodeMemory)]
      if (size == "b" && op == "ldr") || size == "w" || size == "x" then
        fs := fs ++ [form s!"{op}.{size}.unscaled" "mem-unscaled" 0xffe00c00
          (0x38000000 ||| sizeBits ||| load) decodeMemory]
  for (w, sf) in [("w32", 0), ("x64", 0x80000000)] do
    for (op, load) in [("stp", 0), ("ldp", 0x00400000)] do
      for (mode, bits) in [("post", 0x28800000), ("offset", 0x29000000), ("pre", 0x29800000)] do
        fs := fs ++ [form s!"{op}.{w}.{mode}" "pair" 0xffc00000 (bits ||| sf ||| load) decodeMemory]
    for (op, opc) in [("add", 0), ("adds", 0x20000000), ("sub", 0x40000000), ("subs", 0x60000000)] do
      for (mode, mask, bits, family) in [("imm", 0x1f800000, 0x11000000, "add-imm"),
          ("shift", 0x1f200000, 0x0b000000, "add-shift"),
          ("extend", 0x1fe00000, 0x0b200000, "add-extend")] do
        fs := fs ++ [form s!"{op}.{w}.{mode}" family (mask ||| 0xe0000000) (bits ||| sf ||| opc) decodeALU]
    for (op, opc) in [("and", 0), ("orr", 0x20000000), ("eor", 0x40000000),
        ("ands", 0x60000000), ("bic", 0x00200000), ("orn", 0x20200000)] do
      fs := fs ++ [form s!"{op}.{w}.shift" "logic-shift" 0xff200000 (0x0a000000 ||| sf ||| opc) decodeALU]
      if op != "bic" && op != "orn" then
        fs := fs ++ [form s!"{op}.{w}.imm" "logic-imm" 0xff800000 (0x12000000 ||| sf ||| opc) decodeALU]
    for (op, opc) in [("movn", 0), ("movz", 0x40000000), ("movk", 0x60000000)] do
      fs := fs ++ [form s!"{op}.{w}" "wide" 0xff800000 (0x12800000 ||| sf ||| opc) decodeALU]
    for (op, opc) in [("sbfm", 0), ("ubfm", 0x40000000)] do
      fs := fs ++ [form s!"{op}.{w}" "bitfield" 0xffc00000
        (0x13000000 ||| sf ||| (if sf == 0 then 0 else 0x00400000) ||| opc) decodeALU]
    for (op, bits) in [("lslv", 0x1ac02000), ("lsrv", 0x1ac02400), ("asrv", 0x1ac02800)] do
      fs := fs ++ [form s!"{op}.{w}" "alu-reg" 0xffe0fc00 (bits ||| sf) decodeALU]
    for (op, bits) in [("madd", 0x1b000000), ("msub", 0x1b008000)] do
      fs := fs ++ [form s!"{op}.{w}" "multiply" 0xffe08000 (bits ||| sf) decodeALU]
    for (op, bits) in [("rbit", 0x5ac00000), ("clz", 0x5ac01000),
        ("rev", if sf == 0 then 0x5ac00800 else 0x5ac00c00)] do
      fs := fs ++ [form s!"{op}.{w}" "alu-unary" 0xfffffc00 (bits ||| sf) decodeALU]
    for (op, bits) in [("cbz", 0x34000000), ("cbnz", 0x35000000)] do
      fs := fs ++ [form s!"{op}.{w}" "compare-branch" 0xff000000 (bits ||| sf) decodeControl]
    for (op, opc) in [("ccmn", 0), ("ccmp", 0x40000000)] do
      for (mode, imm) in [("reg", 0), ("imm", 0x800)] do
        fs := fs ++ [form s!"{op}.{w}.{mode}" "ccmp" 0xffe00c10
          (0x3a400000 ||| sf ||| opc ||| imm) decodeControl]
    for (op, opc) in [("csel", 0), ("csinc", 0x400), ("csinv", 0x40000000), ("csneg", 0x40000400)] do
      fs := fs ++ [form s!"{op}.{w}" "select" 0xffe00c00 (0x1a800000 ||| sf ||| opc) decodeControl]
  for (name, family, mask, bits) in [
      ("adr", "adr", 0x9f000000, 0x10000000), ("adrp", "adr", 0x9f000000, 0x90000000),
      ("ldr.x.literal", "literal", 0xff000000, 0x58000000),
      ("ldr.q.literal", "literal", 0xff000000, 0x9c000000),
      ("ld1.base", "structure", 0xfffffc00, 0x4c407000),
      ("st1.base", "structure", 0xfffffc00, 0x4c007000),
      ("ld1.post", "structure", 0xfffffc00, 0x4cdf7000),
      ("b", "branch", 0xfc000000, 0x14000000), ("bl", "branch", 0xfc000000, 0x94000000),
      ("b.cond", "cond-branch", 0xff000010, 0x54000000),
      ("tbz", "test-branch", 0x7f000000, 0x36000000),
      ("tbnz", "test-branch", 0x7f000000, 0x37000000),
      ("br", "reg-branch", 0xfffffc1f, 0xd61f0000),
      ("ret", "reg-branch", 0xfffffc1f, 0xd65f0000)] do
    let parse := if family == "adr" then decodeALU else
      if family == "literal" || family == "structure" then decodeMemory else decodeControl
    fs := fs ++ [form name family mask bits parse]
  for (name, family, mask, bits) in [
      ("movi.16b", "movi", 0xfff8fc00, 0x4f00e400),
      ("movi.d.zero", "vec-unary", 0xffffffe0, 0x2f00e400),
      ("dup.gp", "dup-gp", 0xfffffc00, 0x4e010c00),
      ("dup.lane", "vec-unary", 0xffe1fc00, 0x4e010400),
      ("tbl", "vec-reg", 0xffe0fc00, 0x4e000000),
      ("cmeq.reg", "vec-reg", 0xffe0fc00, 0x6e208c00),
      ("cmeq.zero", "vec-unary", 0xfffffc00, 0x4e209800),
      ("cmhi", "vec-reg", 0xffe0fc00, 0x6e203400),
      ("cmhs", "vec-reg", 0xffe0fc00, 0x6e203c00),
      ("and.vec", "vec-reg", 0xffe0fc00, 0x4e201c00),
      ("orr.vec", "vec-reg", 0xffe0fc00, 0x4ea01c00),
      ("eor.vec", "vec-reg", 0xffe0fc00, 0x6e201c00),
      ("bic.vec", "vec-reg", 0xffe0fc00, 0x4e601c00),
      ("orn.vec", "vec-reg", 0xffe0fc00, 0x4ee01c00),
      ("not.vec", "vec-unary", 0xfffffc00, 0x6e205800),
      ("ushr.16b", "vec-shift", 0xfff8fc00, 0x6f080400),
      ("ushr.8h", "vec-shift", 0xfff0fc00, 0x6f100400),
      ("shl.16b", "vec-shift", 0xfff8fc00, 0x4f085400),
      ("shl.8h", "vec-shift", 0xfff0fc00, 0x4f105400),
      ("shrn", "vec-unary", 0xfff8fc00, 0x0f088400),
      ("addv", "vec-unary", 0xfffffc00, 0x4e31b800),
      ("umaxv", "vec-unary", 0xfffffc00, 0x6e30a800),
      ("uminv", "vec-unary", 0xfffffc00, 0x6e31a800),
      ("umov.b", "vec-to-gp", 0xffe1fc00, 0x0e013c00),
      ("umov.d", "vec-to-gp", 0xffeffc00, 0x4e083c00),
      ("fmov.x", "vec-to-gp", 0xfffffc00, 0x9e660000),
      ("fmov.w", "vec-to-gp", 0xfffffc00, 0x1e260000),
      ("ins.b", "ins", 0xffe1fc00, 0x4e011c00),
      ("ins.s", "ins", 0xffe7fc00, 0x4e041c00),
      ("ins.d", "ins", 0xffeffc00, 0x4e081c00),
      ("ext", "vec-reg", 0xffe08400, 0x6e000000)] do
    fs := fs ++ [form name family mask bits decodeNeon]
  return fs

def decodeWithForm (b : BitVec 32) : Option (String × Instr) :=
  forms.findSome? fun f =>
    if matchBits b f.mask f.bits then (f.parse b).map (f.name, ·) else none

/-- [observed] The exported inventory is also the public decoder's entry path. -/
def decode (b : BitVec 32) : Option Instr := (decodeWithForm b).map Prod.snd

end Validator.Arm64
