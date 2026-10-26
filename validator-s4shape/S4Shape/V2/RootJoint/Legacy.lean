import S4Shape.V2.RootJoint.Trim
import S4Shape.V2.RootJoint.DeclarationCalls
import S4Shape.V2.RootJoint.DeclarationEmission
import S4Shape.V2.RootJoint.PushEmit
import S4Shape.V2.RootJoint.DedentCalls
import S4Shape.V2.RootJoint.ScanCalls

-- @ref LLP 0002.003#118-s4-the-route — retain the refuted prepared-call interface solely as a counterexample, outside the live assembly.
namespace S4Shape.V2.RootJoint.Legacy
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootMemory RootSplit RootSplit.Snapshot RootSplit.Structural RootSplit.IndentScan
open S4Shape.Callee (PreparedPair ResumeData)

namespace Physical
open S4Shape.V2.RootJoint.Physical

def TrimCalls : Prop := ∀ a s count physical next previous c d,
  s.base ≤ physical → physical ≤ a.n →
  RootPhysical.Ready a s count
    [("next@5638",u64 next),("$callArgument67",u64 s.base),("$callArgument68",u64 physical)] c →
  Stages.StatePair a (.header previous) c d →
  Inputs d ([("next@5638",u64 next),("physical_end@5453",u64 physical)] ++ RootPhysical.env a s count) →
  ∀ restF restV, c.todo = .stmt RootPhysical.trimCall :: restF → d.todo = .stmt trimCall :: restV →
  ∃ setup : PreparedPair shapeProgram LaserFragment.fn_950 LaserFragment.fn_950 S4Shape.Callee.TrimmedPre c d,
    setup.entry.af = a ∧ setup.entry.av = a ∧
    ResumeData setup (fun _ _ _ => False) [] (TrimPost a s count physical next previous c d)

end Physical

namespace SnapshotCopy.Declaration
open S4Shape.V2.RootJoint.SnapshotCopy.Declaration

def Calls : Prop := ∀ a c d s count base begin finish,
  Current a c s count → Stages.StatePair a (.lineTail base) c d → begin ≤ finish → finish ≤ a.n →
  Inputs c [("$callArgument121",u64 begin),("$callArgument122",u64 finish)] → Inputs d (declArgsEnv begin finish) →
  ∀ restF restV, c.todo = .stmt declarationCall :: restF → d.todo = .stmt callV :: restV →
  ∃ setup : PreparedPair shapeProgram LaserFragment.fn_948 LaserFragment.fn_948 S4Shape.Callee.DeclarationPre c d,
    setup.entry.af = a ∧ setup.entry.av = a ∧ ResumeData setup (fun _ _ _ => False) [] (CallPost a s count base c d)

end SnapshotCopy.Declaration

namespace SnapshotCopy.Declaration
open S4Shape.V2.RootJoint.SnapshotCopy.Declaration

def EmitCalls : Prop := ∀ a c d s count paid base,
  Current a c s count → IndentStack a c a.scratch count paid → Credit a s.ntok 1 →
  Stages.StatePair a (.lineTail base) c d →
  Inputs c [("$callArgument162",u32 6),("$callArgument163",u64 s.base),("$callArgument164",u64 s.base),("$callArgument165",u64 1)] →
  ∀ restF restV, c.todo = .stmt fbCall :: restF → d.todo = .stmt fallbackCall :: restV →
  ∃ setup : PreparedPair shapeProgram LaserFragment.fn_933 shapeEmit EmitPre c d,
    setup.entry.af = a ∧ setup.entry.av = a ∧
    ResumeData setup emitWrites ["s@989.ntok"] (EmitPost a s count paid base c d)

end SnapshotCopy.Declaration

namespace Indentation.PushEmit
open S4Shape.V2.RootJoint.Indentation.PushEmit

def Calls : Prop := ∀ a c d s count base,
  Current a c s count → Credit a s.ntok 1 → Stages.StatePair a (.afterSnapshot base) c d →
  Inputs c [("$callArgument196",u32 7),("$callArgument197",u64 s.base),("$callArgument198",u64 s.base),("$callArgument199",u64 1)] →
  ∀ restF restV, c.todo = .stmt pushCall :: restF → d.todo = .stmt S4Shape.V2.RootJoint.Indentation.ChangeCode.pushCall :: restV →
  ∃ setup : PreparedPair shapeProgram LaserFragment.fn_933 shapeEmit EmitPre c d,
    setup.entry.af = a ∧ setup.entry.av = a ∧ ResumeData setup emitWrites ["s@989.ntok"] (Post a s count base c d)

end Indentation.PushEmit

namespace Indentation.Dedent
open S4Shape.V2.RootJoint.Indentation.Dedent

def Calls : Prop := ∀ a c d s count base,
  Current a c s count → Credit a s.ntok 1 → Stages.StatePair a (.afterSnapshot base) c d →
  Inputs c [("$callArgument244",u32 8),("$callArgument245",u64 s.base),("$callArgument246",u64 s.base),("$callArgument247",u64 1)] →
  ∀ restF restV, c.todo = .stmt dedentCall :: restF → d.todo = .stmt callV :: restV →
  ∃ setup : PreparedPair shapeProgram LaserFragment.fn_933 shapeEmit EmitPre c d,
    setup.entry.af=a ∧ setup.entry.av=a ∧ ResumeData setup emitWrites ["s@989.ntok"] (Post a s count base c d)

end Indentation.Dedent

namespace Indentation.Scan
open S4Shape.V2.RootJoint.Indentation.Scan

def Calls : Prop := ∀ a c d l s count savedDepth,
  ScanBoundary a c l s count savedDepth → Stages.StatePair a (.recovery l.header.s.base) c d →
  ∀ restF restV, c.todo = .stmt (scanStatement scanSite) :: restF → d.todo = .stmt callV :: restV →
  ∃ setup : PreparedPair shapeProgram LaserFragment.fn_934 shapeScan ScanPre c d,
    setup.entry.af = a ∧ setup.entry.av = a ∧
    ResumeData setup scanWritesFor scanMutable (CallPost a l count savedDepth c d)

end Indentation.Scan

structure Subrows : Prop where
  trimCalls : Physical.TrimCalls
  declarationCalls : SnapshotCopy.Declaration.Calls
  declarationEmitCalls : SnapshotCopy.Declaration.EmitCalls
  scanCalls : Indentation.Scan.Calls
  pushEmitCalls : Indentation.PushEmit.Calls
  dedentEmitCalls : Indentation.Dedent.Calls

end S4Shape.V2.RootJoint.Legacy
