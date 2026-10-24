import Validator.Showcase.Variant.IdentStep2

/-!
[inferred] Deterministic executable differential evidence; not part of the proof.
It compares cursor, flag and every byte of the finite test arena (including
source, padding, output and surrounding sentinels). Arbitrary-memory equality
is reserved for the theorem, not approximated in its statement.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — differential evidence before proof.
-/
open Validator Validator.Showcase

def memory (bytes : Array UInt8) : Mem := fun a =>
  let i := a.toNat
  if 256 ≤ i && i < 256 + bytes.size then BitVec.ofNat 8 bytes[i-256]!.toNat
  else if 256 + bytes.size ≤ i && i < 256 + bytes.size + 64 then 10
  else 173

def checkOne (bytes : Array UInt8) (p : Nat) (line : BitVec 32 := 7)
    (lineStart : Nat := 0) : IO Nat := do
  let a : Spec.Args := ⟨256, bytes.size, p, line, lineStart, BitVec.ofNat 64 (bytes.size+512)⟩
  let m := memory bytes
  let expected := Spec.step m a
  let some actual := IdentStep2.run2 m a
    | throw (IO.userError s!"fuel exhaustion: n={a.n}, p={p}")
  if actual.cursor != expected.cursor || actual.wrote != expected.wrote then
    throw (IO.userError s!"cursor/flag mismatch n={a.n}, p={p}: got {actual.cursor}/{actual.wrote}, expected {expected.cursor}/{expected.wrote}")
  let mut count := 0
  for j in [0:bytes.size+544] do
    let addr := BitVec.ofNat 64 j
    if actual.mem addr != expected.mem addr then
      throw (IO.userError s!"memory mismatch n={a.n}, p={p}, address={j}")
    count := count + 1
  return count

def appendText (a : Array UInt8) (s : String) : Array UInt8 := a ++ s.toUTF8.data

def next (s : UInt64) : UInt64 := s * 6364136223846793005 + 1442695040888963407

def full : IO Unit := do
  let mut cases := 0
  let mut checks := 0
  -- Every tail offset, several block crossings, and hyphen at lane 15.
  for leading in [0:33] do
    for len in [0:81] do
      for suffix in ["", "-a!", "-1", "--a", "_9-z", "é", "\t ", "\n"] do
        let bytes := appendText (Array.replicate leading 32 ++ Array.replicate len 97) suffix
        if bytes.size > 0 then
          checks := checks + (← checkOne bytes 0)
          cases := cases + 1
  for len in [255, 256, 257, 1023, 4096] do
    for text in ["a", " ", "\t", "a-b_c9"] do
      let bytes := appendText ((String.join (List.replicate len text)).toUTF8.data) ""
      checks := checks + (← checkOne bytes 0)
      cases := cases + 1
  for b in [0:256] do
    checks := checks + (← checkOne #[UInt8.ofNat b, 10] 0 4294967295)
    cases := cases + 1
  let alphabet := "abAZ09_- \t!\n=é".toUTF8.data
  let mut seed : UInt64 := 0x51cafe
  for _ in [0:3000] do
    seed := next seed
    let len := seed.toNat % 192 + 1
    let mut bytes := #[]
    for _ in [0:len] do
      seed := next seed
      bytes := bytes.push alphabet[seed.toNat % alphabet.size]!
    seed := next seed
    let p := seed.toNat % len
    checks := checks + (← checkOne bytes p (BitVec.ofNat 32 (seed.toNat / 4294967296)) (p/2))
    cases := cases + 1
  IO.println s!"showcase-check2: {cases} cases passed; {checks} byte comparisons; deterministic seed 0x51cafe"

/-- [inferred] Cheap byte and cross-block evidence before invoking Lean proofs. -/
def smoke : IO Unit := do
  let mut count := 0
  for b in [0:256] do
    count := count + (← checkOne #[UInt8.ofNat b, 10] 0)
    count := count + (← checkOne #[97, 45, UInt8.ofNat b, 10] 0)
  for k in [15, 16, 31, 32, 47, 63, 64] do
    count := count + (← checkOne ((Array.replicate k 97) ++ #[45, 65, 10]) 0)
  IO.println s!"showcase-check2 smoke: 519 cases passed; {count} byte comparisons"

def main (args : List String) : IO Unit :=
  if args == ["--smoke"] then smoke else full
