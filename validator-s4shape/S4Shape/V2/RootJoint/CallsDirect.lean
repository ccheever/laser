import S4Shape.V2.RootJoint.CallsTrimReplay
import S4Shape.V2.RootJoint.CallsDeclarationReplay
import S4Shape.V2.RootJoint.CallsEmitReplay
import S4Shape.V2.RootJoint.ScanCalls

-- @ref LLP 0002.003#118-s4-the-route — collect five closed direct call families and expose the remaining scan execution row without an impossible suspended-cell map.
namespace S4Shape.V2.RootJoint.CallsDirect
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory RootSplit RootSplit.Structural RootSplit.Snapshot RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

abbrev trimCalls : Prop := Physical.TrimCalls

abbrev declarationCalls : Prop := SnapshotCopy.Declaration.Calls

abbrev declarationEmitCalls : Prop := SnapshotCopy.Declaration.EmitCalls

abbrev pushEmitCalls : Prop := Indentation.PushEmit.Calls

abbrev dedentEmitCalls : Prop := Indentation.Dedent.Calls

abbrev scanCalls : Prop := Indentation.Scan.Calls

structure Rows : Prop where
  trim : trimCalls
  declaration : declarationCalls
  declarationEmit : declarationEmitCalls
  scan : scanCalls
  pushEmit : pushEmitCalls
  dedentEmit : dedentEmitCalls

theorem rows_of_scan (scan : scanCalls) : Rows where
  trim := Physical.trim_direct
  declaration := SnapshotCopy.Declaration.declaration_direct
  declarationEmit := CallsEmitFamilies.declaration_emit
  scan := scan
  pushEmit := CallsEmitFamilies.push_emit
  dedentEmit := CallsEmitFamilies.dedent_emit

#print axioms rows_of_scan
end S4Shape.V2.RootJoint.CallsDirect
