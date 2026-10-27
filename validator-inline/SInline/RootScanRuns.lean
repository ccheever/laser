import SInline.RootScanPrepared
import S4Shape.V2.ScanMemory.ReturnBarrier
import Validator.Showcase.LexerCore.Composition

-- @ref LLP 0002.003#118-s4-the-route — execute the admitted borrowed scan under its actual root callers, retaining S3's complete returned-scan contract.
namespace SInline.RootScan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.IndentScan
open S4Shape.V2.RootJoint.CallsReadTransport
open SInline.BorrowedEntries
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem no_root_calls : S4Shape.V2.RootJoint.CallsNestedCallers.NoRootCalls inlineProgram := by
  unfold S4Shape.V2.RootJoint.CallsNestedCallers.NoRootCalls
  decide +kernel

 theorem scan_runs {s : LexState} {start finish available : Nat} (scan : S4Shape.Callee.ScanRefines inlineProgram inlineScan)
    (setup : BorrowedSetup inlineProgram LaserFragment.fn_934 inlineScan (ScanAt s start finish available) a c d)
    (current : Current a c initial count) (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) (liveV : LiveFrame inlineRoot d) :
    ∃ values t u n k,
      Segment lexerS3 LaserFragment.fn_934.body setup.source .returned values t n ∧
      Segment inlineProgram inlineScan.body setup.target .returned values u k ∧
      AccessSafe lexerS3 a n {setup.source with todo := .stmt LaserFragment.fn_934.body :: setup.source.todo} ∧
      AccessSafe inlineProgram a k {setup.target with todo := .stmt inlineScan.body :: setup.target.todo} ∧
      ImmutablePreserved lexerS3 a setup.source.state.mem t.state.mem ∧
      ImmutablePreserved inlineProgram a setup.target.state.mem u.state.mem ∧
      Effect LaserFragment.fn_934 setup.source t (scanWritesFor a setup.entry.frozen) scanMutable ∧
      Effect inlineScan setup.target u (scanWritesFor a setup.entry.frozen) scanMutable ∧
      PublicEqual (Public a) t u ∧
      (∀ cell, setup.entry.entries.cells.owns cell → t.state.cells cell = u.state.cells (setup.entry.entries.cells.rename cell)) ∧
      ScanReturned a setup.source s start finish available values t := by
  obtain ⟨values,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,effectF,effectV,memory,cells⟩ :=
    BorrowedEntries.borrowed_runs setup (scan_at_refines scan) no_root_calls current.2.2.1 pair.callers current.2.1.function liveV.function (by rfl) (by rfl)
  have pre := setup.entry.pre
  rw [setup.sourceInput,setup.sourceEntry] at pre
  have sourcePre : ScanAt s start finish available a setup.source := ⟨⟨rfl,setup.readySource⟩,pre.2.1,pre.2.2⟩
  obtain ⟨exit_,vs,stopped,m,other,post,_,_⟩ := (scan_line_summary a (helper_summaries a)) setup.source s start finish available
    LaserFragment.fn_934 (by rfl) setup.source ⟨setup.readySource.1,sourcePre⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned =>
    have sameState := V2.ScanMemory.ControlOrder.returned_segment_unique runF other
    have sameValues := V2.ScanMemory.ControlOrder.returned_segment_values runF other
    subst stopped
    subst vs
    exact ⟨values,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,effectF,effectV,memory,cells,post⟩

#print axioms scan_runs
end SInline.RootScan
