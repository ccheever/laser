import S6.LexSpans.ScanArguments
import Validator.Showcase.LexerCore.RootIndentScan.ScanReturn

/-!
[inferred] The real root caller establishes every frozen ScanLineEntry clause.
The fresh callee contains only the six actual arguments, including the original
State record in its current field order and the writable bad_col scalar.
-- @ref LLP 0002.003.001#8-the-s6-pilot — non-vacuous root scan entry construction.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {start finish : Nat}

theorem root_scan_entry (view : RootView a c source initial count)
    (read : machineRead source.context source.loans "s" = .ok (.record actual))
    (agree : ∀ name, getField (.record actual) name = getField (.record (stateFields initial)) name)
    (scan : ScanReady a c initial start finish available)
    (inputs : Inputs callee (initial.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]))
    (calleeScan : ScanReady a callee initial start finish available)
    (heap : Joint.Entry.heap callee source) :
    ScanLineEntry a callee (rootScanScope source a actual start finish) := by
  have sourceReadable := buffer_readable (context_read_of_machine_read view.params.source)
  have tokensReadable := buffer_readable (context_read_of_machine_read view.params.tokens)
  refine ⟨initial,start,finish,available,calleeScan,inputs,?_,?_,?_,rfl,rfl,rfl,rfl,rfl,view.params.free,?_,heap⟩
  · simp [Joint.Entry.source,rootScanScope,calleeScope,callEntry,machineRead,Surface.Context.read,
      sourceReadable,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simp [Joint.Entry.tokens,rootScanScope,calleeScope,callEntry,machineRead,Surface.Context.read,
      tokensReadable,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · exact ⟨actual,by rfl,agree⟩
  · intro name member
    rfl

theorem root_scan_schema (schema : Schema.StateOK source)
    (read : machineRead source.context source.loans "s" = .ok (.record actual)) :
    Schema.ContextOK (rootScanScope source a actual start finish).context := by
  obtain ⟨fields,lookup,plain⟩ := schema
  have equal : fields = actual := Val.record.inj (Except.ok.inj (lookup.symm.trans read))
  subst fields
  intro pair member
  simp only [rootScanScope,calleeScope,callEntry,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl
  · trivial
  · rfl
  · rfl
  · exact plain
  · trivial
  · rfl

#print axioms root_scan_entry
end S6.LexSpans
