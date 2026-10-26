import S4Shape.V2.RootMemory.RunTrace

-- @ref LLP 0002.003#118-s4-the-route — derive all public byte rows and the byte footprint from one actual matched store trace.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
variable {writes : List ScanMemory.Write}

def StoreTracesMatch : Prop :=
  AtRootEntries fun af av c d _ => Prepared d → ∀ runs : RootRuns af av c d,
    ∃ writes, ScanMemory.Trace c.state runs.frozenResult.config.state writes ∧
      ScanMemory.Trace d.state runs.variantResult.config.state writes

def VariantCellFrame : Prop :=
  AtRootEntries fun af av c d _ => Prepared d → ∀ runs : RootRuns af av c d,
    ScanMemory.CellEffect shapeRoot d runs.variantResult.config []

structure TraceRows : Prop where
  returned : EmitRefines → ScanRefines → ReturnedRow Prepared
  stores : EmitRefines → ScanRefines → StoreTracesMatch
  cells : EmitRefines → ScanRefines → VariantCellFrame

theorem traces_public_equal (entries : EntryPair fn vn visible c d)
    (frozen : ScanMemory.Trace c.state t.state writes)
    (variant : ScanMemory.Trace d.state u.state writes) : PublicEqual visible t u := by
  intro addr atPublic
  obtain ⟨memory,initialized⟩ := entries.memory addr atPublic
  exact ScanMemory.traces_agree frozen variant memory initialized

theorem variant_effect_of_traces (pre : RootPre af c)
    (entries : EntryPair LaserFragment.fn_935 shapeRoot visible c d)
    (runs : RootRuns af av c d)
    (frozen : ScanMemory.Trace c.state runs.frozenResult.config.state writes)
    (variant : ScanMemory.Trace d.state runs.variantResult.config.state writes)
    (cells : ScanMemory.CellEffect shapeRoot d runs.variantResult.config []) :
    Effect shapeRoot d runs.variantResult.config (rootWrites af) [] := by
  have frozenEffect := frozen_effect af c _ _ pre runs.frozenRun _ runs.frozenReturn
  obtain ⟨_,_,_,_,_,_,_,_,delta,accesses,bounded⟩ := frozenEffect
  have within := frozen.within_of_log accesses bounded
  have basic := variant_basic_effects entries runs
  exact cells.with_bytes basic.1 basic.2.1 (variant.byteEffect within)

theorem root_memory_of_trace_rows (rows : TraceRows) (emit : EmitRefines)
    (scan : ScanRefines) : RootMemoryAgrees := by
  intro af av c d pre entries same contract pools prepared runs
  obtain ⟨writes,frozen,variant⟩ := rows.stores emit scan af av c d pre entries same contract pools prepared runs
  have bytes := traces_public_equal entries frozen variant
  have frozenEffect := frozen_effect af c _ _ pre runs.frozenRun _ runs.frozenReturn
  have variantEffect := variant_effect_of_traces pre entries runs frozen variant
    (rows.cells emit scan af av c d pre entries same contract pools prepared runs)
  have values := rows.returned emit scan af av c d pre entries same contract pools prepared runs
  have outcomes : runs.frozenResult.outcome = runs.variantResult.outcome :=
    runs.frozenReturn.trans ((congrArg Outcome.returned values).trans runs.variantReturn.symm)
  obtain ⟨_,m,valid,_⟩ := pre
  exact ⟨result_observation_equal valid same _ _ bytes outcomes _ _
    runs.frozenObserved runs.variantObserved,bytes,frozenEffect,variantEffect⟩

#print axioms root_memory_of_trace_rows
end S4Shape.V2.RootMemory
