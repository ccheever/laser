import SClean.Split.Memory.Proof

/-!
[inferred] Pin the exact frozen memory-row type and print its complete axiom set.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the closed row directly.
-/
namespace SClean.Split.Memory.Axioms
example : SClean.Split.MemoryRow := SClean.Split.Memory.proof
#print axioms SClean.Split.Memory.proof
end SClean.Split.Memory.Axioms
