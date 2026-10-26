import S4Shape.V2.RootJoint.CallsScanResume
import S4Shape.V2.RootJoint.CallsScanReturnSuccess
import S4Shape.V2.RootJoint.CallsScanEffects

-- @ref LLP 0002.003#118-s4-the-route — expose only resumed recovery resources and the joint caller relation after proving both scan calls and complete root Effects.
namespace S4Shape.V2.RootJoint.Indentation.Scan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def JointReturnPost (a : EntryInput) (l : Line) (count savedDepth : Nat) (resumedF resumedV : Config) : Prop :=
  ∃ after code badCol, Resources a resumedF l after count savedDepth code badCol ∧
    Stages.StatePair a (.recovery l.header.s.base) resumedF resumedV ∧
    Inputs resumedV [("$callResult267",u32 code),("bad_col@6782",u32 badCol)]

/-- This final local row receives real prepared entries, both callee Effects,
all final mapped inout cells, the complete frozen scan postcondition, and both
successful scalar returns. It supplies no execution, safety or parent-Effect
proofs; those components have been discharged. -/
def ReturnPost : Prop := ∀ (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count savedDepth : Nat),
  ScanBoundary a c l s count savedDepth → Stages.StatePair a (.recovery l.header.s.base) c d →
  ∀ (setup : Setup a c d s l.pos l.finish (l.finish-l.pos)) values t u n,
    Segment lexerS3 LaserFragment.fn_934.body setup.core.source .returned values t n →
    Effect LaserFragment.fn_934 setup.core.source t (scanWritesFor a setup.core.entry.frozen) scanMutable →
    Effect shapeScan setup.core.target u (scanWritesFor a setup.core.entry.frozen) scanMutable →
    PublicEqual (Public a) t u →
    (∀ cell, setup.core.entry.entries.cells.owns cell → t.state.cells cell = u.state.cells (setup.core.entry.entries.cells.rename cell)) →
    ScanReturned a setup.core.source s l.pos l.finish (l.finish-l.pos) values t →
    ∀ resumedF resumedV, returnValues t values = .ok (.next resumedF) → returnValues u values = .ok (.next resumedV) →
      JointReturnPost a l count savedDepth resumedF resumedV

theorem returns_of_post (post : ReturnPost) : Returns := by
  intro a c d l s count savedDepth ready pair setup values t u n k runF runV effectF effectV memory cells frozenPost
  obtain ⟨resumedF,resumedV,returnedF,returnedV,_⟩ := return_success setup ready.current pair effectF effectV frozenPost
  obtain ⟨parentF,parentV⟩ := parent_effects setup ready.current pair effectF effectV returnedF returnedV
  obtain ⟨after,code,badCol,resources,paired,inputsV⟩ :=
    post a c d l s count savedDepth ready pair setup values t u n runF effectF effectV memory cells frozenPost resumedF resumedV returnedF returnedV
  exact ⟨resumedF,resumedV,returnedF,returnedV,after,code,badCol,resources,paired,parentF,parentV,inputsV⟩

theorem call_pair_of_post (post : ReturnPost) : CallsDirect.scanCalls := call_pair_of_returns (returns_of_post post)

theorem direct_rows_of_post (post : ReturnPost) : CallsDirect.Rows := CallsDirect.rows_of_scan (call_pair_of_post post)

#print axioms returns_of_post
#print axioms direct_rows_of_post
end S4Shape.V2.RootJoint.Indentation.Scan
