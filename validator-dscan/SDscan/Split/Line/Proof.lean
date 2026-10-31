import SDscan.Split.Line.ReducedBridge
import SDscan.Split.Line.SafetyGap
import SDscan.Split.Line.Startup.Prefix
import SDscan.Split.Line.Empty.Proof
import SDscan.Split.Line.Prior.Monitored
import SDscan.Split.Line.Prior.Homes
import SDscan.Split.Line.Prior.Sentinel
import SDscan.Split.Line.Prior.FirstExit
import SDscan.Split.Line.Prior.ReturnFlow
import SDscan.Split.Line.Prior.PrivateChecks
import SDscan.Split.Line.Prior.ByteAt.CallerResult

/-! [observed] Checked local scan, complete conditional replay, and predecessor
prefix certificates. The requested closed `SDscan.Split.Line.proof` remains
open; the exact remaining premise is `ReducedBaselineBridge`. See REPORT.md.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit proved facts without postulating the frozen row.
-/
namespace SDscan.Split.Line
set_option autoImplicit false

#check Startup.boundary_line
#print axioms Startup.boundary_line
#check Startup.first_line
#print axioms Startup.first_line
#check Empty.completion
#print axioms Empty.completion
#check Prior.completion_or_obstruction
#print axioms Prior.completion_or_obstruction
#check Prior.boundary_line
#print axioms Prior.boundary_line
#check Prior.descriptor
#print axioms Prior.descriptor
#check Prior.capacity
#print axioms Prior.capacity
#check Prior.completion_or_first_scan_exit
#print axioms Prior.completion_or_first_scan_exit
#print axioms Prior.Sentinel.actual_letter_bound
#print axioms Prior.Sentinel.actual_quote_next_bound
#print axioms Prior.Returns.source_at
#print axioms Prior.Returns.old_inline_unreachable
#print axioms Prior.Private.joins_demand
#print axioms Prior.Private.helper_cells_dead
#print axioms Prior.ByteAt.actual_matched_return
#print axioms Prior.ByteAt.caller_letter_bound
#print axioms Prior.ByteAt.caller_quote_next_bound
#check entry_execution
#check line_contract_of_stores
#check root_byte_domain
#check Baseline.baseline_domain
#check Baseline.shaped_stores
#check proof_of_reduced_baseline_bridge
#print axioms entry_execution
#print axioms proof_of_reduced_baseline_bridge
#print axioms surrogate_safe
#print axioms surrogate_in_code
#print axioms surrogate_read_not_shared

end SDscan.Split.Line
