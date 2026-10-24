import Validator.Arm64

namespace Validator.Arm64.Tests

-- [inferred] Concrete expectations below are hand calculations of architectural effects.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — tests are evidence, not the conformance record or refinement theorem.
private def emptyMem : Mem := fun _ => 0

private def initial : State :=
  { sp := 0x100000020, pc := 0x1234, flags := ⟨true, false, true, true⟩ }

private def xs (pairs : List (Reg × BitVec 64)) (s : State := initial) : State :=
  pairs.foldl (fun s (r, v) => s.writeX r v) s
private def vs (pairs : List (Reg × BitVec 128)) (s : State := initial) : State :=
  pairs.foldl (fun s (r, v) => s.writeV r v) s
private def x (s : State) : BitVec 64 := s.readX 0
private def v (s : State) : BitVec 128 := s.readV 0
private def f (n z c ov : Bool) : Flags := ⟨n, z, c, ov⟩

private def aluCases : List (String × Bool) := Id.run do
  let mut out := []
  let a := exec (.addSub .w32 false true 0 1 (.imm 1)) (xs [(1, 0xffffffffffffffff)])
  out := out ++ [("ADDS W wraps, clears upper half, sets ZC", x a == 0 && a.flags == f false true true false)]
  let a := exec (.addSub .x64 false true 0 1 (.imm 1)) (xs [(1, 0x7fffffffffffffff)])
  out := out ++ [("ADDS X signed overflow", x a == 0x8000000000000000 && a.flags == f true false false true)]
  let a := exec (.addSub .w32 true true 0 1 (.imm 1)) (xs [(1, 0x80000000)])
  out := out ++ [("SUBS W signed overflow, no borrow", x a == 0x7fffffff && a.flags == f false false true true)]
  let a := exec (.addSub .x64 true true 0 31 (.imm 1)) { initial with sp := 0 }
  out := out ++ [("SUBS immediate reads SP, borrow", x a == 0xffffffffffffffff && a.flags == f true false false false)]
  let a := exec (.addSub .w32 false false 31 31 (.imm 1)) initial
  out := out ++ [("ADD WSP zero extension", a.sp == 0x21 && a.flags == initial.flags)]
  let a := exec (.addSub .x64 false false 31 31 (.shifted 31 .lsl 0)) initial
  out := out ++ [("ADD shifted uses ZR and discards destination", a.sp == initial.sp)]
  let a := exec (.addSub .x64 false false 0 31 (.extended 1 .sxtw 2)) (xs [(1, 0xfffffffe)])
  out := out ++ [("ADD extended reads SP and sign extends W", x a == initial.sp - 8)]
  let a := exec (.addSub .w32 false false 0 1 (.shifted 2 .asr 31)) (xs [(1, 2), (2, 0x80000000)])
  out := out ++ [("ADD shifted sign extends within width", x a == 1)]
  for (ext, want) in [(Extend.uxtb, 0x80), (.uxth, 0xff80), (.uxtw, 0xffffff80),
      (.uxtx, 0xffffffffffffff80), (.sxtb, 0xffffffffffffff80), (.sxth, 0xffffffffffffff80),
      (.sxtw, 0xffffffffffffff80), (.sxtx, 0xffffffffffffff80)] do
    out := out ++ [(s!"extend {repr ext}", extend ext 0xffffffffffffff80 == want)]
  for (op, inv, want) in [(Logic.and, false, 0x00), (.orr, false, 0xff), (.eor, false, 0xff),
      (.and, true, 0x0f), (.orr, true, 0xffffff0f)] do
    let a := exec (.logical .w32 op inv 0 1 (.shifted 2 .lsl 0)) (xs [(1, 0x0f), (2, 0xf0)])
    out := out ++ [(s!"logical {repr op}, invert={inv}", x a == want && a.flags == initial.flags)]
  let a := exec (.logical .w32 .ands false 0 1 (.imm 0)) initial
  out := out ++ [("ANDS clears CV", x a == 0 && a.flags == f false true false false)]
  let a := exec (.logical .x64 .orr false 31 31 (.imm 255)) initial
  out := out ++ [("logical immediate writes SP, reads XZR", a.sp == 255)]
  let a := exec (.logical .w32 .orr false 0 31 (.shifted 1 .ror 1)) (xs [(1, 1)])
  out := out ++ [("ROR rotates within W", x a == 0x80000000)]
  for (w, op, amount, old, want) in [
      (Width.w32, MoveWide.movn, 16, 0, 0xedcbffff),
      (.x64, .movn, 48, 0, 0xedcbffffffffffff),
      (.w32, .movz, 16, 0xffffffffffffffff, 0x12340000),
      (.x64, .movz, 32, 0xffffffffffffffff, 0x123400000000),
      (.w32, .movk, 0, 0xffffffffffffffff, 0xffff1234),
      (.x64, .movk, 16, 0xabcdef0198765432, 0xabcdef0112345432)] do
    out := out ++ [(s!"wide {repr w} {repr op}", x (exec (.moveWide w op 0 0x1234 amount) (xs [(0, old)])) == want)]
  for (w, signed, r, t, src, want) in [
      (Width.w32, false, 8, 31, 0xabcdef12, 0xabcdef),
      (.x64, false, 8, 63, 0xabcdef1234567890, 0xabcdef12345678),
      (.w32, false, 24, 23, 0x12345678, 0x34567800),
      (.w32, false, 23, 7, 0x12345678, 0xf000),
      (.w32, true, 0, 7, 0x80, 0xffffff80),
      (.x64, true, 0, 15, 0x8001, 0xffffffffffff8001),
      (.w32, true, 8, 31, 0x80000100, 0xff800001),
      (.x64, true, 60, 63, 0xf000000000000000, 0xffffffffffffffff)] do
    out := out ++ [(s!"bitfield {repr w} signed={signed} r={r} s={t}",
      x (exec (.bitfield w signed 0 1 r t) (xs [(1, src)])) == want)]
  for (w, op, src, amount, want) in [
      (Width.w32, Shift.lsl, 3, 33, 6), (.x64, .lsl, 3, 65, 6),
      (.w32, .lsr, 0x80000000, 31, 1), (.x64, .lsr, 0x8000000000000000, 63, 1),
      (.w32, .asr, 0xfffffffe, 1, 0xffffffff), (.x64, .asr, 0xfffffffffffffffe, 1, 0xffffffffffffffff)] do
    out := out ++ [(s!"variable shift {repr w} {repr op}",
      x (exec (.shiftVar w op 0 1 2) (xs [(1, src), (2, amount)])) == want)]
  for w in [Width.w32, .x64] do
    for (sub, want) in [(false, 25), (true, 1)] do
      out := out ++ [(s!"multiply {repr w} sub={sub}",
        x (exec (.multiply w sub 0 1 2 3) (xs [(1, 3), (2, 4), (3, 13)])) == want)]
  out := out ++ [("ADR uses instruction PC", x (exec (.adr false 0 12) initial) == 0x1240),
    ("ADRP clears page bits before signed offset", x (exec (.adr true 0 (BitVec.ofInt 64 (-4096))) initial) == 0)]
  for (w, op, src, want) in [
      (Width.w32, BitOp.rbit, 1, 0x80000000), (.x64, .rbit, 1, 0x8000000000000000),
      (.w32, .clz, 0, 32), (.x64, .clz, 0, 64), (.w32, .clz, 0x100, 23), (.x64, .clz, 1, 63),
      (.w32, .rev, 0x01234567, 0x67452301), (.x64, .rev, 0x0123456789abcdef, 0xefcdab8967452301)] do
    out := out ++ [(s!"bit {repr w} {repr op}", x (exec (.bit w op 0 1) (xs [(1, src)])) == want)]
  return out

private def controlCases : List (String × Bool) := Id.run do
  let mut out := []
  for bits in List.range 16 do
    let flags := flagsOfBits (BitVec.ofNat 4 bits)
    let wants := [flags.z, !flags.z, flags.c, !flags.c, flags.n, !flags.n, flags.v, !flags.v,
      flags.c && !flags.z, !flags.c || flags.z, flags.n == flags.v, flags.n != flags.v,
      !flags.z && (flags.n == flags.v), flags.z || (flags.n != flags.v), true, true]
    for (taken, cond) in wants.zipIdx do
      let a := exec (.branchCond (BitVec.ofNat 4 cond) 12) { initial with flags }
      out := out ++ [(s!"condition {cond} flags={bits}", a.pc == (if taken then 0x1240 else 0x1238))]
  let a := exec (.branch true (BitVec.ofInt 64 (-12))) initial
  out := out ++ [("BL targets original PC and saves next PC", a.pc == 0x1228 && a.readX 30 == 0x1238)]
  let a := exec (.branch false 12) (xs [(30, 99)])
  out := out ++ [("B preserves LR", a.pc == 0x1240 && a.readX 30 == 99)]
  for ret in [false, true] do
    out := out ++ [(s!"register branch ret={ret}", (exec (.branchReg 1 ret) (xs [(1, 0x2000)])).pc == 0x2000)]
  for w in [Width.w32, .x64] do
    for nonzero in [false, true] do
      let a := exec (.compareBranch w nonzero 1 12) (xs [(1, 0x100000000)])
      let taken := if w == .w32 then !nonzero else nonzero
      out := out ++ [(s!"compare branch {repr w} nonzero={nonzero}", a.pc == (if taken then 0x1240 else 0x1238))]
  for bit in [0, 31, 32, 63] do
    for nonzero in [false, true] do
      let a := exec (.testBranch nonzero 1 bit 12) (xs [(1, (1#64 <<< bit))])
      out := out ++ [(s!"test branch bit={bit} nonzero={nonzero}", a.pc == (if nonzero then 0x1240 else 0x1238))]
  for w in [Width.w32, .x64] do
    let s := xs [(1, 3), (2, 4)] { initial with flags := f false true false false }
    let a := exec (.condCompare w true 1 (.shifted 2 .lsl 0) 0 10) s
    out := out ++ [(s!"CCMP register {repr w}", a.flags == f true false false false)]
    let a := exec (.condCompare w false 1 (.imm 4) 0 10) s
    out := out ++ [(s!"CCMN immediate {repr w}", a.flags == f false false false false)]
    let a := exec (.condCompare w false 1 (.shifted 2 .lsl 0) 1 10) s
    out := out ++ [(s!"conditional compare fallback {repr w}", a.flags == f true false true false)]
    for (op, want) in [(Select.csel, 4), (.csinc, 5), (.csinv, if w == .w32 then 0xfffffffb else 0xfffffffffffffffb),
        (.csneg, if w == .w32 then 0xfffffffc else 0xfffffffffffffffc)] do
      let a := exec (.select w op 0 1 2 1) s
      let b := exec (.select w op 0 1 2 0) s
      out := out ++ [(s!"select {repr w} {repr op} false", x a == want && a.flags == s.flags),
        (s!"select {repr w} {repr op} true", x b == 3)]
  return out

private def memoryCases : List (String × Bool) := Id.run do
  let mut out := []
  let payload : BitVec 128 := 0xffeeddccbbaa99887766554433221100
  let m : Mem := emptyMem.writeLE 0x2001 16 payload
  let s := xs [(1, 0x2001), (2, 0xffffffffffffffff)] { initial with mem := m }
  for (size, want) in [(Size.b, 0), (.h, 0x1100), (.w, 0x33221100), (.x, 0x7766554433221100)] do
    let a := exec (.memory true size 0 1 (.offset 0)) s
    out := out ++ [(s!"unaligned LE load {repr size}", x a == want && a.readX 1 == 0x2001)]
  let a := exec (.memory true .q 0 1 (.offset 0)) s
  out := out ++ [("Q load includes all 16 bytes", v a == payload)]
  for size in [Size.b, .h, .w, .x, .q] do
    let s := vs [(0, payload)] (xs [(0, 0x7766554433221100), (1, 0x2001)]
      { initial with mem := fun _ => 0xaa })
    let a := exec (.memory false size 0 1 (.offset 0)) s
    out := out ++ [(s!"LE store {repr size}",
      a.mem.readLE 0x2001 size.bytes == payload.setWidth (8*size.bytes) &&
      a.mem 0x2000 == 0xaa && a.mem (0x2001 + BitVec.ofNat 64 size.bytes) == 0xaa)]
  for mode in [Address.pre 3, .post 3] do
    let a := exec (.memory true .b 0 1 mode) s
    out := out ++ [(s!"load writeback {repr mode}",
      x a == (match mode with | .pre _ => 0x33 | _ => 0) && a.readX 1 == 0x2004)]
    let a := exec (.memory false .b 2 1 mode) s
    let addr := match mode with | .pre _ => 0x2004 | _ => 0x2001
    out := out ++ [(s!"store writeback {repr mode}", a.mem addr == 0xff && a.readX 1 == 0x2004)]
  for (ext, offset) in [(Extend.uxtw, 0xfffffffe), (.sxtw, 0xfffffffffffffffe), (.uxtx, 0x12345678fffffffe)] do
    let t := xs [(2, 0x12345678fffffffe)] s
    let (addr, wb) := address t 1 (.reg 2 ext 2)
    out := out ++ [(s!"memory register extend {repr ext}", addr == 0x2001 + (offset <<< 2) && wb.isNone)]
  for w in [Width.w32, .x64] do
    let a := exec (.pair true w 0 2 1 (.post 16)) s
    let want1 := if w == .w32 then 0x33221100 else 0x7766554433221100
    let want2 := if w == .w32 then 0x77665544 else 0xffeeddccbbaa9988
    out := out ++ [(s!"LDP {repr w} post", x a == want1 && a.readX 2 == want2 && a.readX 1 == 0x2011)]
    let t := xs [(0, 0x1122334455667788), (2, 0x99aabbccddeeff00)] s
    let a := exec (.pair false w 0 2 1 (.pre (BitVec.ofInt 64 (-16)))) t
    let bytes := w.bits/8
    out := out ++ [(s!"STP {repr w} pre", a.readX 1 == 0x1ff1 &&
      a.mem.readLE 0x1ff1 bytes == (0x1122334455667788#64).setWidth (8*bytes) &&
      a.mem.readLE (0x1ff1 + BitVec.ofNat 64 bytes) bytes == (0x99aabbccddeeff00#64).setWidth (8*bytes))]
  let s := { s with pc := 0x1ff5 }
  out := out ++ [("literal X uses PC", x (exec (.literal false 0 12) s) == 0x7766554433221100),
    ("literal Q uses PC", v (exec (.literal true 0 12) s) == payload)]
  let a := exec (.memory true .x 31 31 (.post 8)) { s with sp := 0x2001 }
  out := out ++ [("load XZR discards value, SP writeback", a.readX 31 == 0 && a.sp == 0x2009)]
  let a := exec (.memory false .w 31 31 (.offset 0)) { s with sp := 0x2001 }
  out := out ++ [("store WZR writes zero", a.mem.readLE 0x2001 4 == 0)]
  let wrap : Mem := emptyMem.writeLE 0xffffffffffffffff 2 0x1234
  out := out ++ [("memory address wraps at 64 bits", wrap 0xffffffffffffffff == 0x34 && wrap 0 == 0x12)]
  return out

private def neonCases : List (String × Bool) := Id.run do
  let mut out := []
  let bytes : BitVec 128 := 0x0f0e0d0c0b0a09080706050403020100
  let reversed : BitVec 128 := 0x000102030405060708090a0b0c0d0e0f
  let s := vs [(0, ~~~0), (1, bytes), (2, reversed)] (xs [(1, 0x1122334455667788)])
  out := out ++ [("MOVI 16B replication", v (exec (.vecMovi 0 0xa5 false) s) == 0xa5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5),
    ("MOVI D zero clears upper vector", v (exec (.vecMovi 0 0 true) s) == 0),
    ("DUP GP byte", v (exec (.vecDup 0 1 none) s) == 0x88888888888888888888888888888888),
    ("DUP highest byte", v (exec (.vecDup 0 1 (some 15)) s) == 0x0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f),
    ("TBL indexes are bytes", v (exec (.vecTbl 0 1 2) s) == reversed)]
  let t := vs [(2, 0xff801f100f0e0d0c0b0a090807060504)] s
  out := out ++ [("TBL out of range becomes zero", v (exec (.vecTbl 0 1 2) t) == 0x000000000f0e0d0c0b0a090807060504)]
  out := out ++ [("CMEQ zero byte only", v (exec (.vecCompare .eq 0 1 none) s) == 0xff),
    ("CMEQ all equal", v (exec (.vecCompare .eq 0 1 (some 1)) s) == ~~~0),
    ("CMHI unsigned lanes", v (exec (.vecCompare .hi 0 1 (some 2)) s) == 0xffffffffffffffff0000000000000000),
    ("CMHS equal lanes included", v (exec (.vecCompare .hs 0 1 (some 1)) s) == ~~~0)]
  let t := vs [(1, 0x80), (2, 0x7f)] s
  out := out ++ [("CMHI is unsigned", v (exec (.vecCompare .hi 0 1 (some 2)) t) == 255)]
  for (op, want) in [(VecLogic.and, 0x00), (.orr, 0xff), (.eor, 0xff),
      (.bic, 0x0f), (.orn, ~~~(0xf0#128)), (.not, ~~~(0x0f#128))] do
    let t := vs [(1, 0x0f), (2, 0xf0)] s
    out := out ++ [(s!"vector logic {repr op}", v (exec (.vecLogical op 0 1 2) t) == want)]
  let t := vs [(1, 0x80018001800180018001800180018001)] s
  out := out ++ [("USHR bytes no cross-lane bits", v (exec (.vecShift false 8 0 1 1) t) == 0x40004000400040004000400040004000),
    ("USHR halfwords no cross-lane bits", v (exec (.vecShift false 16 0 1 1) t) == 0x40004000400040004000400040004000),
    ("USHR by byte width gives zero", v (exec (.vecShift false 8 0 1 8) t) == 0),
    ("USHR by halfword width gives zero", v (exec (.vecShift false 16 0 1 16) t) == 0),
    ("SHL byte truncation", v (exec (.vecShift true 8 0 1 7) t) == 0x00800080008000800080008000800080),
    ("SHL halfword truncation", v (exec (.vecShift true 16 0 1 15) t) == 0x80008000800080008000800080008000)]
  let t := vs [(1, 0xff008000010000ff00fe008000020001)] s
  out := out ++ [("SHRN #8 selects high byte, clears upper half", v (exec (.vecShrn 0 1 8) t) == 0xff80010000000000),
    ("SHRN #1 narrows each shifted halfword", v (exec (.vecShrn 0 1 1) t) == 0x8000807f7f400100),
    ("ADDV wraps byte sum", v (exec (.vecReduce .add 0 1) s) == 120),
    ("UMAXV", v (exec (.vecReduce .umax 0 1) s) == 15),
    ("UMINV", v (exec (.vecReduce .umin 0 1) s) == 0),
    ("ADDV wraps 16 times 255", v (exec (.vecReduce .add 0 0) s) == 240)]
  out := out ++ [("UMOV W B[15]", x (exec (.vecToGP .w32 8 0 1 15) s) == 15),
    ("UMOV X D[1]", x (exec (.vecToGP .x64 64 0 1 1) s) == 0x0f0e0d0c0b0a0908),
    ("FMOV W S bit transfer", x (exec (.vecToGP .w32 32 0 1 0) s) == 0x03020100),
    ("FMOV X D bit transfer", x (exec (.vecToGP .x64 64 0 1 0) s) == 0x0706050403020100),
    ("INS highest byte preserves other bits", v (exec (.vecIns 8 0 1 15) s) == 0x88ffffffffffffffffffffffffffffff),
    ("INS S[3] preserves other bits", v (exec (.vecIns 32 0 1 3) s) == 0x55667788ffffffffffffffffffffffff),
    ("INS D[1] preserves other bits", v (exec (.vecIns 64 0 1 1) s) == 0x1122334455667788ffffffffffffffff),
    ("EXT #0 is first source", v (exec (.vecExt 0 1 2 0) s) == bytes),
    ("EXT #15 crosses to second source", v (exec (.vecExt 0 1 2 15) s) == 0x0102030405060708090a0b0c0d0e0f0f)]
  let a := exec (.vecIns 8 1 1 0) s
  out := out ++ [("vector/GP register banks are distinct", a.readX 1 == s.readX 1 && a.readV 1 == 0x0f0e0d0c0b0a09080706050403020188),
    ("vector ops preserve flags and PC advances", a.flags == s.flags && a.pc == s.pc + 4)]
  return out

private def systemCases : List (String × Bool) := Id.run do
  let mut out := []
  -- [inferred] MOVZ X0,#1; ADD X0,X0,#2; unknown word. Fetch intentionally starts unaligned.
  let code : Mem := ((emptyMem.writeLE 0x1001 4 0xd2800020).writeLE 0x1005 4 0x91000800)
  let s : State := { pc := 0x1001, mem := code }
  out := out ++ [("run zero executes nothing", (run 0 s).any (fun t => t.pc == 0x1001 && x t == 0)),
    ("fetches four LE bytes at unaligned PC", (step s).any (fun t => x t == 1 && t.pc == 0x1005)),
    ("run composes fetched instructions", (run 2 s).any (fun t => x t == 3 && t.pc == 0x1009)),
    ("unknown decode stops run", (run 3 s).isNone),
    ("instruction fetch observes modified memory", (step { s with mem := s.mem.writeLE s.pc 4 0 }).isNone)]
  let s := vs [(31, 0x123456789abcdef00123456789abcdef)] (xs [(0, 0xffffffffffffffff), (30, 7)]
    { initial with mem := emptyMem.writeLE 0xffffffffffffffff 2 0xa1b2 })
  let addresses := [0xffffffffffffffff, 0, 100]
  let restored := State.fromJson (s.toJson addresses)
  out := out ++ [("JSON roundtrip registers/flags/selected memory", match restored with
    | .error _ => false
    | .ok t => (List.finRange 31).all (fun i => s.x i == t.x i) &&
      (List.finRange 32).all (fun i => s.v i == t.v i) && s.sp == t.sp && s.pc == t.pc && s.flags == t.flags &&
      addresses.all (fun a => s.mem a == t.mem a))]
  let bad := Lean.Json.mkObj [("x", Lean.toJson ([] : List String)), ("v", Lean.toJson ([] : List String))]
  out := out ++ [("JSON rejects wrong register counts", (match State.fromJson bad with | .error _ => true | .ok _ => false))]
  return out

def execCases : List (String × Bool) := aluCases ++ controlCases ++ memoryCases ++ neonCases ++ systemCases

-- [observed] Kernel-reduced concrete decode and symbolic branch/zero-step identities compile here.
-- [inferred] The explicit form inventory needs deeper kernel reduction than four-family dispatch.
set_option maxRecDepth 4096 in
example : decode 0xd2800020 = some (.moveWide .x64 .movz 0 1 0) := by decide
example (s : State) (off : BitVec 64) : (exec (.branch false off) s).pc = s.pc + off := rfl
example (s : State) : run 0 s = some s := rfl

end Validator.Arm64.Tests
