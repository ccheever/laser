import Validator.Arm64.Exec
import Std.Data.HashSet

namespace Validator.Arm64.Conformance

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] the checker owns range classes; templates also drive deterministic boundary sampling.
structure Field where
  name : String
  lo : Nat
  bits : Nat
  low : Nat
  high : Nat
  required : List Nat
  deriving Inhabited

private def fld (name : String) (lo bits : Nat) (high : Nat := 0) : Field :=
  let hi := if high == 0 then 2^bits-1 else high
  ⟨name, lo, bits, 0, hi, [0, hi/2, hi].eraseDups⟩
private def register (name : String) (lo : Nat) (max := 31) : Field :=
  { fld name lo 5 max with required := [0,15,28,max].eraseDups }
private def displacement (lo bits : Nat) : Field :=
  { fld "disp" lo bits with required := [2^(bits-1), 2^(bits-1)-1, 11] }

def fields (f : Form) : List Field := Id.run do
  let fam := f.family
  let width := if f.bits.getLsbD 31 then 64 else 32
  let rd := register "rd" 0
  let rn := register "rn" 5
  let rm := register "rm" 16
  let rr := [rd,rn,rm]
  if fam.startsWith "mem-" then
    let base := [rd,rn]
    return base ++ (if fam == "mem-unsigned" then [fld "imm12" 10 12]
      else if fam == "mem-register" then
        [rm, ⟨"option",13,3,2,7,[2,3,6,7]⟩,fld "scaled" 12 1]
      else [{ fld "imm9" 12 9 with required := [256,0,255] }])
  if fam == "pair" then return [rd,rn,register "rt2" 10,{ fld "imm7" 15 7 with required := [64,0,63] }]
  if fam == "structure" then return [rd,rn]
  if fam == "branch" then return [displacement 0 26]
  if fam == "cond-branch" then return [fld "cond" 0 4,displacement 5 19]
  if fam == "compare-branch" then return [rd,displacement 5 19]
  if fam == "test-branch" then return [rd,displacement 5 14,fld "bit" 19 5,fld "bitHi" 31 1]
  if fam == "reg-branch" then return [register "rn" 5 30]
  if fam == "literal" then return [rd,displacement 5 19]
  if fam == "add-imm" then return [rd,rn,fld "imm12" 10 12,fld "shift12" 22 1]
  if fam == "add-shift" then return rr ++ [fld "shift" 22 2 2,fld "amount" 10 6 (width-1)]
  if fam == "logic-shift" then return rr ++ [fld "shift" 22 2,fld "amount" 10 6 (width-1)]
  if fam == "add-extend" then return rr ++ [fld "extend" 13 3,fld "amount" 10 3 4]
  if fam == "logic-imm" then
    return [rd,rn,fld "immr" 16 6,fld "imms" 10 6 (if width == 64 then 62 else 60)] ++
      (if width == 64 then [fld "N" 22 1] else [])
  if fam == "wide" then return [rd,fld "imm16" 5 16,fld "hw" 21 2 (width/16-1)]
  if fam == "bitfield" then return [rd,rn,fld "immr" 16 6 (width-1),fld "imms" 10 6 (width-1)]
  if fam == "alu-reg" then return rr
  if fam == "multiply" then return rr ++ [register "ra" 10]
  if fam == "adr" then return [rd,{ fld "imm21" 32 21 with required := [1048576,0,1048575] }]
  if fam == "alu-unary" then return [rd,rn]
  if fam == "ccmp" then return [rn,fld "cond" 12 4,fld "nzcv" 0 4] ++
    (if f.bits.getLsbD 11 then [fld "imm5" 16 5] else [rm])
  if fam == "select" then return rr ++ [fld "cond" 12 4]
  if f.name == "movi.16b" then return [rd,fld "imm8" 33 8]
  if f.name == "movi.d.zero" then return [rd]
  if fam == "vec-shift" then
    let bits := if f.name.endsWith "8h" then 4 else 3
    return [rd,rn,fld "shiftImm" 16 bits]
  if f.name == "shrn" then return [rd,rn,fld "shiftImm" 16 3]
  if fam == "ins" || f.name == "dup.lane" || f.name == "umov.b" then
    return [rd,rn, if f.name == "ins.s" then fld "lane" 19 2 else
      if f.name == "ins.d" then fld "lane" 20 1 else fld "lane" 17 4]
  if f.name == "umov.d" then return [rd,rn,fld "lane" 20 1]
  if f.name == "ext" then return rr ++ [fld "lane" 11 4]
  if fam == "vec-reg" then return rr
  return [rd,rn]

def Field.value (f : Field) (w : BitVec 32) : Nat :=
  if f.lo == 32 then ((w.extractLsb' 5 19 ++ w.extractLsb' 29 2) : BitVec 21).toNat
  else if f.lo == 33 then ((w.extractLsb' 16 3 ++ w.extractLsb' 5 5) : BitVec 8).toNat
  else (w >>> f.lo).toNat % 2^f.bits

def Field.template (f : Field) : String :=
  s!"{f.name}:{f.lo}:{f.bits}:{f.low}:{f.high}:" ++
    String.intercalate "," (f.required.map toString)

structure Coverage where
  words : Std.HashSet Nat := {}
  values : Array (Std.HashSet Nat) := #[]
  taken : Bool := false
  untaken : Bool := false
  pageOffsets : Std.HashSet Nat := {}
  pageQuarters : Std.HashSet Nat := {}
  zeroIndex : Bool := false
  aliasIndex : Bool := false
  largeIndex : Bool := false
  negativeIndex : Bool := false
  misalignedWB : Bool := false
  deriving Inhabited

def Coverage.add (c : Coverage) (f : Form) (w : BitVec 32) (pre post : State) : Coverage := Id.run do
  let fs := fields f |>.toArray
  let mut vals := if c.values.isEmpty then fs.map (fun _ => ({} : Std.HashSet Nat)) else c.values
  for k in [:fs.size] do vals := vals.set! k (vals[k]!.insert (fs[k]!.value w))
  let rm := w.extractLsb' 16 5
  let rn := w.extractLsb' 5 5
  let idx := match decode w with
    | some (.memory _ _ _ _ (.reg r e _)) => extend e (pre.readX r)
    | _ => 0
  return {
    words := c.words.insert w.toNat, values := vals,
    taken := c.taken || (post.pc != pre.pc+4), untaken := c.untaken || (post.pc == pre.pc+4),
    pageOffsets := c.pageOffsets.insert (pre.pc.toNat % 4096),
    pageQuarters := c.pageQuarters.insert (pre.pc.toNat / 4096 % 4),
    zeroIndex := c.zeroIndex || (rm == 31),
    aliasIndex := c.aliasIndex || (rm == rn && rn != 31),
    largeIndex := c.largeIndex || (!idx.getLsbD 63 && idx.toNat > 65535),
    negativeIndex := c.negativeIndex || (idx.getLsbD 63 && (-idx).toNat > 65535),
    misalignedWB := c.misalignedWB || (rn == 31 && post.sp.toNat % 16 != 0) }

def Coverage.missing (c : Coverage) (f : Form) (count : Nat) : List String := Id.run do
  let mut missing := []
  let fs := fields f |>.toArray
  for k in [:fs.size] do
    for v in fs[k]!.required do
      if !(c.values[k]?.getD {}).contains v then missing := missing ++ [s!"{fs[k]!.name}={v}"]
  let freeBits := (List.range 32).countP (fun k => !f.mask.getLsbD k)
  -- [inferred] BR/RET have 30 safe words: X18 is reserved and XZR targets address zero.
  let safeWords := if f.family == "reg-branch" then 30 else 2^freeBits
  let distinct := min safeWords ((count+3)/4)
  if c.words.size < distinct then missing := missing ++ [s!"distinct>={distinct}"]
  if c.pageOffsets.size < 3 || c.pageQuarters.size < 4 then missing := missing ++ ["PC-page-offsets"]
  if ["cond-branch","compare-branch","test-branch"].contains f.family && (!c.taken || !c.untaken) then
    missing := missing ++ ["both-outcomes"]
  if f.family == "mem-register" then
    if !c.zeroIndex then missing := missing ++ ["Rm=31"]
    if !c.aliasIndex then missing := missing ++ ["Rm=Rn"]
    if !c.largeIndex || !c.negativeIndex then missing := missing ++ ["large-positive-and-negative-index"]
  if (["mem-pre","mem-post"].contains f.family ||
      (f.family == "pair" && !f.name.endsWith "offset")) && !c.misalignedWB then
    missing := missing ++ ["SP-misaligned-writeback"]
  return missing

def Coverage.report (c : Coverage) (f : Form) : String :=
  String.intercalate " " ((fields f).zipIdx.map fun (v,k) =>
    s!"{v.name}=[" ++ String.intercalate "," (v.required.map fun n =>
      s!"{n}:{if (c.values[k]?.getD {}).contains n then "yes" else "NO"}") ++ "]") ++
    s!" distinct={c.words.size} outcomes={c.taken}/{c.untaken} pcOffsets={c.pageOffsets.size} pcQuarters={c.pageQuarters.size}" ++
    (if f.family == "mem-register" then s!" zr={c.zeroIndex} alias={c.aliasIndex} positiveLarge={c.largeIndex} negativeLarge={c.negativeIndex}" else "")

end Validator.Arm64.Conformance
