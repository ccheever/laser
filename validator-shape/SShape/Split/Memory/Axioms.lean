import SShape.Split.Memory.Proof

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — independently print the closed frozen memory row's axiom closure.
namespace SShape.Split.Memory
set_option Elab.async false
example : SShape.Split.MemoryRow := proof
#print axioms SShape.Split.Memory.proof
end SShape.Split.Memory
