import STune.Split.Memory.Proof

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — independently print the closed row's actual axiom closure.
namespace STune.Split.Memory
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
#print axioms STune.Split.Memory.proof
end STune.Split.Memory
