import S4Shape.V2.ScanMemory.CallTrace
import S4Shape.V2.ScanMemory.Assembly
import S4Shape.Callee.HelperRows

-- @ref LLP 0002.003#118-s4-the-route — isolate literal scan call alignment from the two memory-writing callee families.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def TemplateStoreTracesMatch : Prop :=
  AtEntries LaserFragment.fn_947 LaserFragment.fn_947 S4Shape.Callee.TemplatePre
    (fun af av c d _ => ∀ runs : PairedRuns LaserFragment.fn_947 LaserFragment.fn_947 af av c d,
      ∃ ws, Trace c.state runs.frozenExit.state ws ∧ Trace d.state runs.variantExit.state ws)

/-- Only actual non-store transitions may stutter. The only grouped calls
are emit and template_end, at fully related prepared entries. Their bodies
and both explicit result-assignment transitions are retained. -/
inductive CallLockstep : Config → Config → Config → Config → Prop where
  | done (c d : Config) : CallLockstep c d c d
  | left {c d middle t u : Config} (next : step lexerS3 c = .next middle)
      (head : storeHead c = false) (tail : CallLockstep middle d t u) : CallLockstep c d t u
  | right {c d middle t u : Config} (next : step shapeProgram d = .next middle)
      (head : storeHead d = false) (tail : CallLockstep c middle t u) : CallLockstep c d t u
  | emit {c d t u resumedF resumedV : Config}
      (setup : S4Shape.Callee.PreparedPair shapeProgram LaserFragment.fn_933 shapeEmit EmitPre c d)
      (runs : PairedRuns LaserFragment.fn_933 shapeEmit setup.entry.af setup.entry.av
        setup.entry.frozen setup.entry.variant)
      (returnedF : returnValues runs.frozenExit runs.frozenValues = .ok (.next resumedF))
      (returnedV : returnValues runs.variantExit runs.variantValues = .ok (.next resumedV))
      (tail : CallLockstep resumedF resumedV t u) : CallLockstep c d t u
  | template {c d t u resumedF resumedV : Config}
      (setup : S4Shape.Callee.PreparedPair shapeProgram LaserFragment.fn_947 LaserFragment.fn_947
        S4Shape.Callee.TemplatePre c d)
      (runs : PairedRuns LaserFragment.fn_947 LaserFragment.fn_947 setup.entry.af setup.entry.av
        setup.entry.frozen setup.entry.variant)
      (returnedF : returnValues runs.frozenExit runs.frozenValues = .ok (.next resumedF))
      (returnedV : returnValues runs.variantExit runs.variantValues = .ok (.next resumedV))
      (tail : CallLockstep resumedF resumedV t u) : CallLockstep c d t u

theorem CallLockstep.traces (templates : TemplateStoreTracesMatch) (replay : CallLockstep c d t u) :
    ∃ ws, Trace c.state t.state ws ∧ Trace d.state u.state ws := by
  induction replay with
  | done c d => exact ⟨[],.refl _,.refl _⟩
  | left next head tail ih =>
    obtain ⟨ws,frozen,variant⟩ := ih
    exact ⟨ws,by simpa only [List.nil_append] using (step_silent_trace next head).trans frozen,variant⟩
  | right next head tail ih =>
    obtain ⟨ws,frozen,variant⟩ := ih
    exact ⟨ws,frozen,by simpa only [List.nil_append] using (step_silent_trace next head).trans variant⟩
  | emit setup runs returnedF returnedV tail ih =>
    obtain ⟨prefix_,frozen,variant⟩ := emit_call_traces setup runs returnedF returnedV
    obtain ⟨suffix_,frozenTail,variantTail⟩ := ih
    exact ⟨prefix_ ++ suffix_,frozen.trans frozenTail,variant.trans variantTail⟩
  | template setup runs returnedF returnedV tail ih =>
    let i := setup.entry
    obtain ⟨prefix_,frozen,variant⟩ := templates i.af i.av i.frozen i.variant
      i.pre i.entries i.same i.contract i.pools runs
    obtain ⟨suffix_,frozenTail,variantTail⟩ := ih
    exact ⟨prefix_ ++ suffix_,(call_trace setup.frozen frozen returnedF).trans frozenTail,
      (call_trace setup.variant variant returnedV).trans variantTail⟩

/-- The remaining literal-body work is a call-skeleton alignment. It contains
no final-byte-equality, byte-effect, or store-payload premise. Prepared
callee entries retain the existing EntryPair, including public bytes. Both endpoints are
the arbitrary actual returned executions in the canonical semantic row. -/
def ScanCallAlignment : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre
    (fun af av c d _ => ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
      CallLockstep {c with todo := .stmt LaserFragment.fn_934.body :: c.todo}
        {d with todo := .stmt shapeScan.body :: d.todo} runs.frozenExit runs.variantExit)

theorem store_traces_of_call_alignment (templates : TemplateStoreTracesMatch)
    (alignment : ScanCallAlignment) : StoreTracesMatch := by
  intro af av c d pre entries same contract pools runs
  have traces := CallLockstep.traces templates (alignment af av c d pre entries same contract pools runs)
  exact traces

structure ReplayRows : Prop where
  calls : EmitRefines → IdentRefines → ScanCallAlignment
  templates : TemplateStoreTracesMatch
  readonly : EmitRefines → IdentRefines → VariantReadonly

theorem rows_of_replay (rows : ReplayRows) : Rows :=
  ⟨fun emit ident => store_traces_of_call_alignment rows.templates (rows.calls emit ident),rows.readonly⟩

theorem scan_memory_of_replay (rows : ReplayRows) (emit : EmitRefines) (ident : IdentRefines) :
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable :=
  assemble (rows_of_replay rows) emit ident

#print axioms store_traces_of_call_alignment
#print axioms scan_memory_of_replay
end S4Shape.V2.ScanMemory
