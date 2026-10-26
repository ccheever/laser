import S4Shape.V2.ScanJoint.Loop

-- @ref LLP 0002.003#118-s4-the-route — project one route relation into the canonical three scan fields, deriving scalar effects from its memory projection.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem ExactReplay.progress (replay : ExactReplay) :
    Completes LaserFragment.fn_934 shapeScan ScanPre := by
  intro af av c d pre entries same contract pools
  obtain ⟨runs,_⟩ := replay af av c d pre entries same contract pools
  exact ⟨runs⟩

theorem ExactReplay.memory (replay : ExactReplay) :
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable := by
  intro af av c d pre entries same contract pools actual
  obtain ⟨chosen,result⟩ := replay af av c d pre entries same contract pools
  have endpointF := ScanMemory.ControlOrder.returned_segment_unique actual.frozenRun chosen.frozenRun
  have endpointV := ScanMemory.ControlOrder.returned_segment_unique actual.variantRun chosen.variantRun
  obtain ⟨frozen,endpoint⟩ := ScanMemory.frozen_return_matches af av c d pre entries same contract pools actual
  have frozenEffect : Effect LaserFragment.fn_934 c actual.frozenExit (scanWritesFor af c) scanMutable :=
    endpoint ▸ frozen.effect
  have cells : ScanMemory.CellEffect shapeScan d actual.variantExit scanMutable := by
    simpa only [endpointV] using result.cells
  have bytes : ByteEffect (scanWritesFor af c) d.state actual.variantExit.state := by
    simpa only [endpointV] using result.bytes
  exact ⟨by simpa only [endpointF,endpointV] using result.memory,frozenEffect,
    cells.with_bytes (by cases actual.variantRun <;> assumption)
      (ScanMemory.segment_nextCell actual.variantRun) bytes⟩

theorem ExactReplay.stores (replay : ExactReplay) : ScanMemory.StoreTracesMatch := by
  intro af av c d pre entries same contract pools actual
  obtain ⟨chosen,result⟩ := replay af av c d pre entries same contract pools
  have endpointF := ScanMemory.ControlOrder.returned_segment_unique actual.frozenRun chosen.frozenRun
  have endpointV := ScanMemory.ControlOrder.returned_segment_unique actual.variantRun chosen.variantRun
  simpa only [endpointF,endpointV] using result.stores

theorem ExactReplay.values (replay : ExactReplay) :
    ValuesAgree LaserFragment.fn_934 shapeScan ScanPre := by
  have sites : ScanValues.ScanReturnSitesMatch := by
    intro af av c d pre entries same contract pools actual
    obtain ⟨chosen,result⟩ := replay af av c d pre entries same contract pools
    have endpointF := ScanMemory.ControlOrder.returned_segment_unique actual.frozenRun chosen.frozenRun
    have endpointV := ScanMemory.ControlOrder.returned_segment_unique actual.variantRun chosen.variantRun
    simpa only [endpointF,endpointV] using result.values.1
  have mutable : ScanMutableValues := by
    intro af av c d pre entries same contract pools actual
    obtain ⟨chosen,result⟩ := replay af av c d pre entries same contract pools
    have endpointF := ScanMemory.ControlOrder.returned_segment_unique actual.frozenRun chosen.frozenRun
    have endpointV := ScanMemory.ControlOrder.returned_segment_unique actual.variantRun chosen.variantRun
    simpa only [endpointF,endpointV] using result.values.2
  exact scan_values_of_memory (ScanValues.scan_return_values_of_sites sites) mutable replay.memory

theorem scanProgress (rows : Rows) (emit : EmitRefines) (ident : IdentRefines) :
    Completes LaserFragment.fn_934 shapeScan ScanPre :=
  (replay_of_routes rows emit ident).progress

theorem scanMemory (rows : Rows) (emit : EmitRefines) (ident : IdentRefines) :
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable :=
  (replay_of_routes rows emit ident).memory

theorem scanValues (rows : Rows) (emit : EmitRefines) (ident : IdentRefines) :
    ValuesAgree LaserFragment.fn_934 shapeScan ScanPre :=
  (replay_of_routes rows emit ident).values

theorem scanStoreTraces (rows : Rows) (emit : EmitRefines) (ident : IdentRefines) :
    ScanMemory.StoreTracesMatch := (replay_of_routes rows emit ident).stores

theorem scanRefines (rows : Rows) (emit : EmitRefines) (ident : IdentRefines) :
    FunctionRefines LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable :=
  function_assembly _ _ _ _ _ (scanProgress rows emit ident)
    (scanValues rows emit ident) (scanMemory rows emit ident)

#print axioms scanProgress
#print axioms scanValues
#print axioms scanMemory
#print axioms scanStoreTraces
#print axioms scanRefines
end S4Shape.V2.ScanJoint
