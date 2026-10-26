import S4Shape.V2.ScanMemory.FrozenReturn
import S4Shape.V2.ScanMemory.ScopedCells

-- @ref LLP 0002.003#118-s4-the-route — expose scan-only residuals over the same actual returned executions.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

/-- The non-byte clauses of Effect. Byte footprints and actual-write bounds
are derived from the matched traces, rather than duplicated as hypotheses. -/
def CellEffect (fn : Function) (c t : Config) (mutable : List Name) : Prop :=
  t.frame = c.frame ∧
  (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
  (∀ cell, cell < c.state.nextCell →
    (∀ b ∈ c.frame.bindings, b.cell ≠ cell) → t.state.cells cell = c.state.cells cell) ∧
  ∀ name ∈ fn.params.flatMap paramNames, name ∉ mutable →
    t.frame.read t.state name = c.frame.read c.state name

theorem CellEffect.of_effect (effect : Effect fn c t allowed mutable) :
    CellEffect fn c t mutable :=
  ⟨effect.1,effect.2.2.2.1,
    effect.2.2.2.2.2.2.1,effect.2.2.2.2.2.2.2.1⟩

theorem CellEffect.with_bytes (cells : CellEffect fn c t mutable)
    (callers : t.callers = c.callers) (counter : c.state.nextCell ≤ t.state.nextCell)
    (bytes : ByteEffect allowed c.state t.state) : Effect fn c t allowed mutable :=
  ⟨cells.1,callers,counter,cells.2.1,
    bytes.1,bytes.2.1,cells.2.2.1,cells.2.2.2,bytes.2.2⟩

/-- Align stores through scan's changed local/predicate preparation, all routes,
emit, ident, and vendor_end's nested ident call. Reads and sites may differ. -/
def StoreTracesMatch : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre
    (fun af av c d _ => ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
      ∃ ws, Trace c.state runs.frozenExit.state ws ∧ Trace d.state runs.variantExit.state ws)

/-- Only V2's frame, cell allocation and protected formal values remain here;
the store trace assembly proves its memory, initialization and write clauses. -/
def VariantCellFrame : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre
    (fun af av c d _ => ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
      CellEffect shapeScan d runs.variantExit scanMutable)

/-- Only preservation of the five protected formals remains from the original
cell row. Frame restoration, fresh cells and old external cells are proved. -/
def VariantReadonly : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre
    (fun af av c d _ => ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
      ∀ name ∈ shapeScan.params.flatMap paramNames, name ∉ scanMutable →
        runs.variantExit.frame.read runs.variantExit.state name = d.frame.read d.state name)

theorem variant_cell_frame (readonly : VariantReadonly) : VariantCellFrame := by
  intro af av c d pre entries same contract pools runs
  obtain ⟨fresh,outside⟩ := variant_cells entries runs
  exact ⟨variant_frame entries runs,fresh,outside,
    readonly af av c d pre entries same contract pools runs⟩

structure Rows : Prop where
  storeTraces : EmitRefines → IdentRefines → StoreTracesMatch
  variantReadonly : EmitRefines → IdentRefines → VariantReadonly

/-- Both safe runs have byte traces before any scan-specific matching lemma. -/
theorem paired_traces (runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d) :
    ∃ xs ys, Trace c.state runs.frozenExit.state xs ∧ Trace d.state runs.variantExit.state ys := by
  obtain ⟨xs,frozen⟩ := segment_trace runs.frozenRun runs.frozenSafe
  obtain ⟨ys,variant⟩ := segment_trace runs.variantRun runs.variantSafe
  exact ⟨xs,ys,frozen,variant⟩

/-- The caller-stack, allocation-counter and initialization clauses hold for
every actual paired execution, with no residual row premises. -/
theorem paired_basic_effects (runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d) :
    runs.frozenExit.callers = c.callers ∧ runs.variantExit.callers = d.callers ∧
    c.state.nextCell ≤ runs.frozenExit.state.nextCell ∧
    d.state.nextCell ≤ runs.variantExit.state.nextCell ∧
    (∀ addr, c.state.initialized addr = true → runs.frozenExit.state.initialized addr = true) ∧
    (∀ addr, d.state.initialized addr = true → runs.variantExit.state.initialized addr = true) := by
  obtain ⟨xs,ys,frozen,variant⟩ := paired_traces runs
  exact ⟨by cases runs.frozenRun <;> assumption,
    by cases runs.variantRun <;> assumption,
    segment_nextCell runs.frozenRun,segment_nextCell runs.variantRun,
    fun _ h => frozen.initialized_mono h,fun _ h => variant.initialized_mono h⟩

/-- All byte clauses follow from store matching and S3's footprint on the
identified frozen endpoint. None are asserted for a different execution. -/
theorem assemble (rows : Rows) (emit : EmitRefines) (ident : IdentRefines) :
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable := by
  intro af av c d pre entries same contract pools runs
  obtain ⟨frozen,endpoint⟩ := frozen_return_matches af av c d pre entries same contract pools runs
  have frozenEffect : Effect LaserFragment.fn_934 c runs.frozenExit (scanWritesFor af c) scanMutable :=
    endpoint ▸ frozen.effect
  obtain ⟨ws,frozenTrace,variantTrace⟩ :=
    rows.storeTraces emit ident af av c d pre entries same contract pools runs
  have frozenLog := frozenEffect
  obtain ⟨_,_,_,_,_,_,_,_,delta,accesses,bounded⟩ := frozenLog
  have within := frozenTrace.within_of_log accesses bounded
  have basic := paired_basic_effects runs
  have variantEffect := (variant_cell_frame (rows.variantReadonly emit ident) af av c d pre entries same contract pools runs).with_bytes
    basic.2.1 basic.2.2.2.1 (variantTrace.byteEffect within)
  refine ⟨?_,frozenEffect,variantEffect⟩
  intro addr visible
  obtain ⟨memory,initialized⟩ := entries.memory addr visible
  exact traces_agree frozenTrace variantTrace memory initialized

#print axioms assemble
#print axioms paired_basic_effects
end S4Shape.V2.ScanMemory
