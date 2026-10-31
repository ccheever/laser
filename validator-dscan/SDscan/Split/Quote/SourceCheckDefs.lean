import SDscan.Split.Quote.Reserved
import SDscan.Split.Quote.Dead

/-! [inferred] Kernel-check the complete predecessor fetch prefix in small
regions, including the already-installed identifier scans.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — annotations describe exactly the existing predecessor words.
-/
namespace SDscan.Split.Quote
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def sourceCheck (j : Nat) : Bool := (List.range (min 64 (4359-64*j))).all fun k =>
  let i := 64*j+k
  decide (Arm64.decode ((before 2).words[i]!) = some (Dead.code i)) && reservedCheck (Dead.code i)

end SDscan.Split.Quote
