import Diag1k.Parameterized
import Layout.Dscan.SliceG.Blocks01
import Layout.Dscan.SliceG.Blocks28

-- @ref LLP 0010.002#2-choices — representative unchanged statements through the fixed inventory.
namespace Diag1k.FinalReps
open Layout Layout.Dscan.SliceG
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0043 : accepted blocks[43]! = true :=
  (congrArg accepted (show blocks[43]! = ⟨281,74,2424,.unchanged⟩ from rfl)).trans
    ((searched_eq ⟨281,74,2424,.unchanged⟩).trans
      ((Parameterized.frozen_eq ⟨281,74,2424,.unchanged⟩).symm.trans (by decide +kernel)))

theorem block_0906 : accepted blocks[906]! = true :=
  (congrArg accepted (show blocks[906]! = ⟨4254,1,297,.unchanged⟩ from rfl)).trans
    ((searched_eq ⟨4254,1,297,.unchanged⟩).trans
      ((Parameterized.frozen_eq ⟨4254,1,297,.unchanged⟩).symm.trans (by decide +kernel)))

#print axioms block_0043
#print axioms block_0906

end Diag1k.FinalReps
