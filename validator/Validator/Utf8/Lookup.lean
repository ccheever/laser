import Validator.Showcase.Variant.LayerOps

/-!
[observed] simdutf 9.3.2, vendored simdutf.cpp:15694–15700 and 19838–20073
(arm64, generic/utf8_validation/utf8_lookup4_algorithm.h).
[inferred] The 64-byte ASCII shortcut is omitted: all 16-byte chunks take
check_utf8_bytes. Tails use a zero-filled scratch lane; caller padding is unread.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — literal vector lookup algorithm.
-/
namespace Validator.Utf8.Lookup
open Showcase

def firstHigh : V128 := pack 8 16 fun i =>
  BitVec.ofNat 8 (#[2,2,2,2,2,2,2,2,128,128,128,128,33,1,21,73][i]!)
def firstLow : V128 := pack 8 16 fun i =>
  BitVec.ofNat 8 (#[231,163,131,131,139,203,203,203,203,203,203,203,203,219,203,203][i]!)
def secondHigh : V128 := pack 8 16 fun i =>
  BitVec.ofNat 8 (#[1,1,1,1,1,1,1,1,230,174,186,186,1,1,1,1][i]!)

def special (input prev1 : V128) : V128 :=
  tbl firstHigh (vshr prev1 4) &&& tbl firstLow (prev1 &&& splat 15) &&&
    tbl secondHigh (vshr input 4)

def errors (previous input : V128) : V128 :=
  let prev1 := vext previous input 15
  let prev2 := vext previous input 14
  let prev3 := vext previous input 13
  let must23 := vge prev2 (splat 0xe0) ^^^ vge prev3 (splat 0xf0)
  special input prev1 ^^^ (must23 &&& splat 0x80)

def incomplete (input : V128) : V128 :=
  vgt input (pack 8 16 fun i => if i = 15 then 0xbf else
    if i = 14 then 0xdf else if i = 13 then 0xef else 0xff)

def allZero (v : V128) : Bool := (List.range 16).all fun i => lane v i == 0

def load (bytes : List Byte) : V128 := pack 8 16 fun i => bytes[i]?.getD 0

/-- [inferred] `previous` really is the preceding lane; the empty case performs
simdutf's check_eof. A partial final lane is copied to zero-filled scratch. -/
def blocks (previous : V128) (bytes : List Byte) : Bool :=
  if bytes.isEmpty then allZero (incomplete previous) else
    let input := load bytes
    allZero (errors previous input) && blocks input (bytes.drop 16)
termination_by bytes.length
decreasing_by
  have hn : bytes.length > 0 := by cases bytes <;> simp_all
  simp only [List.length_drop]
  omega

def valid (bytes : List Byte) : Bool := blocks (splat 0) bytes

/-- [inferred] The API makes independence of arbitrary caller padding explicit. -/
def validate (bytes _padding : List Byte) : Bool := valid bytes

end Validator.Utf8.Lookup
