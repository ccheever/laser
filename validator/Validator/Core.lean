/-!
Shared machine vocabulary for the Arm64 instruction semantics (`Validator.Arm64`)
and the systems fragment (`Validator.Showcase`): addresses, bytes and
byte-addressed memory with little-endian access.
@ref LLP 0002.003#31-the-theorem-and-its-trusted-base — both sides of the
theorem read and write the same memory type, so refinement compares it directly.
-/

namespace Validator

abbrev Addr := BitVec 64
abbrev Byte := BitVec 8

/-- Byte-addressed memory. Total; an entry contract says which addresses a
program may touch. -/
abbrev Mem := Addr → Byte

namespace Mem

/-- Little-endian value of the `n` bytes starting at `a`. -/
def readLE (m : Mem) (a : Addr) : (n : Nat) → BitVec (8 * n)
  | 0 => 0#0
  | n + 1 => (readLE m (a + 1) n ++ m a).cast (by omega)

/-- Store the `n`-byte little-endian value `v` at `a`. -/
def writeLE (m : Mem) (a : Addr) : (n : Nat) → BitVec (8 * n) → Mem
  | 0, _ => m
  | n + 1, v =>
    let low : Byte := v.extractLsb' 0 8
    let high : BitVec (8 * n) := v.extractLsb' 8 (8 * n)
    writeLE (fun x => if x = a then low else m x) (a + 1) n high

end Mem

end Validator
