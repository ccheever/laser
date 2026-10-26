import S4Shape.V2.RootJoint.CallsScanRuns
import S4Shape.V2.RootJoint.CallsDirect

-- @ref LLP 0002.003#118-s4-the-route — isolate the last root scan obligation to actual checked scalar returns and joint caller restoration, after admission and both helper executions are proved.
namespace S4Shape.V2.RootJoint.Indentation.Scan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- Both actual preparations, initialized formals, the nine-cell EntryPair,
nested executions, safety, immutable memory and the frozen ScanReturned
contract are already proved. This row supplies only the real returns and the
existing joint caller postcondition. -/
def Returns : Prop := ∀ (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count savedDepth : Nat),
  ScanBoundary a c l s count savedDepth → Stages.StatePair a (.recovery l.header.s.base) c d →
  ∀ (setup : Setup a c d s l.pos l.finish (l.finish-l.pos)) values t u n k,
    Segment lexerS3 LaserFragment.fn_934.body setup.core.source .returned values t n →
    Segment shapeProgram shapeScan.body setup.core.target .returned values u k →
    Effect LaserFragment.fn_934 setup.core.source t (scanWritesFor a setup.core.entry.frozen) scanMutable →
    Effect shapeScan setup.core.target u (scanWritesFor a setup.core.entry.frozen) scanMutable →
    PublicEqual (Public a) t u →
    (∀ cell, setup.core.entry.entries.cells.owns cell → t.state.cells cell = u.state.cells (setup.core.entry.entries.cells.rename cell)) →
    ScanReturned a setup.core.source s l.pos l.finish (l.finish-l.pos) values t →
    ∃ resumedF resumedV, returnValues t values = .ok (.next resumedF) ∧
      returnValues u values = .ok (.next resumedV) ∧ CallPost a l count savedDepth c d resumedF resumedV

theorem call_pair_of_returns (returns_ : Returns) : CallsDirect.scanCalls := by
  intro scan a c d l s count savedDepth ready pair
  let cf := {c with todo := .stmt (scanStatement scanSite) :: c.todo}
  let dv := {d with todo := .stmt callV :: d.todo}
  have readyF : ScanBoundary a cf l s count savedDepth :=
    ⟨ready.facts,Structural.current_todo ready.current _,ready.nref,ready.line,ready.base,ready.depth,ready.depthBound,
      ready.stack,ready.saved,ready.balance,ready.seen,ready.first,ready.second,ready.arguments⟩
  have paired := AttributeStep.pair_todo pair cf.todo dv.todo
  obtain ⟨setup⟩ := scan_setup a cf dv l s count savedDepth readyF paired rfl rfl
  obtain ⟨values,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,effectF,effectV,memory,cells,post⟩ :=
    scan_runs scan setup.core readyF.current paired
  obtain ⟨resumedF,resumedV,returnedF,returnedV,after⟩ :=
    returns_ a cf dv l s count savedDepth readyF paired setup values t u n k runF runV effectF effectV memory cells post
  obtain ⟨pathF⟩ := S4Shape.Callee.call_prefix setup.core.frozen runF safeF immutableF returnedF
  obtain ⟨pathV⟩ := S4Shape.Callee.call_prefix setup.core.variant runV safeV immutableV returnedV
  have tailF : resumedF.todo = c.todo :=
    (setup.core.frozen.resumed effectF.2.1 returnedF).2.1.trans (List.cons.inj setup.core.frozen.todo.symm).2
  have tailV : resumedV.todo = d.todo :=
    (setup.core.variant.resumed effectV.2.1 returnedV).2.1.trans (List.cons.inj setup.core.variant.todo.symm).2
  obtain ⟨state,code,badCol,resources,afterPair,parentF,parentV,inputsV⟩ := after
  exact ⟨resumedF,resumedV,⟨pathF.count,.normal pathF.steps tailF parentF.2.1,pathF.safe,pathF.immutable⟩,
    ⟨pathV.count,.normal pathV.steps tailV parentV.2.1,pathV.safe,pathV.immutable⟩,
    state,code,badCol,resources,afterPair,parentF,parentV,inputsV⟩

theorem direct_rows_of_returns (returns_ : Returns) : CallsDirect.Rows :=
  CallsDirect.rows_of_scan (call_pair_of_returns returns_)

#print axioms call_pair_of_returns
#print axioms direct_rows_of_returns
end S4Shape.V2.RootJoint.Indentation.Scan
