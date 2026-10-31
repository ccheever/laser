import SDscan.Split.Line.ScopedStores
import SDscan.Split.Line.SourceMonitor

/-! [inferred] Store footprints alone determine the root and return monitor;
read-domain obligations are not used by this monitor.
-- @ref LLP 0002.003#34-producers — separate root-value recovery from unchanged-image read footprints.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem store_structural_provenance (run : Run 3) (trace : SourceTrace run)
    (stores : SourceStoreScope run trace) : StructuralProvenance run trace :=
  ⟨source_store_homes run trace stores,
    fun instruction following rest source history => source_returns run trace (source_store_links run trace stores)
      instruction (following::rest) source history⟩

theorem line_contract_of_stores (run : Run 3) (trace : SourceTrace run)
    (stores : SourceStoreScope run trace) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (position : sourceIndex run source = 76) :
    descriptor source.machine = run.a.source ∧ source.machine.x 9 = BitVec.ofNat 64 run.a.n ∧
      (source.machine.x 13).toNat ≤ run.a.n :=
  source_line_contract run trace (store_structural_provenance run trace stores) instruction rest source history position

#print axioms line_contract_of_stores
end SDscan.Split.Line
