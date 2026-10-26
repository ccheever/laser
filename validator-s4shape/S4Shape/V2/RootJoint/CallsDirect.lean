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

def trimCalls : Prop := ∀ {restF restV : List Task}, ∀ (a : EntryInput) (s : LexState) (count physical next : Nat)
    (previous : Option (List Nat)) (c d : Config) (ordered : s.base ≤ physical) (bound : physical ≤ a.n)
    (ready : RootPhysical.Ready a s count
      [("next@5638",u64 next),("$callArgument67",u64 s.base),("$callArgument68",u64 physical)] c)
    (pair : Stages.StatePair a (.header previous) c d)
    (inputs : Inputs d ([("next@5638",u64 next),("physical_end@5453",u64 physical)] ++ RootPhysical.env a s count))
    (todoF : c.todo = .stmt RootPhysical.trimCall :: restF) (todoV : d.todo = .stmt Physical.trimCall :: restV),
    ∃ t u, Nonempty (S4Shape.Callee.Prefix lexerS3 a c t) ∧
      Nonempty (S4Shape.Callee.Prefix shapeProgram a d u) ∧ Physical.TrimPost a s count physical next previous c d t u ∧
      t.todo = restF ∧ u.todo = restV

def declarationCalls : Prop := ∀ {restF restV : List Task}, ∀ (a : EntryInput) (s : LexState) (count base begin finish : Nat)
    (c d : Config) (current : Current a c s count) (pair : Stages.StatePair a (.lineTail base) c d)
    (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (argsF : Inputs c [("$callArgument121",u64 begin),("$callArgument122",u64 finish)])
    (argsV : Inputs d (declArgsEnv begin finish))
    (todoF : c.todo = .stmt declarationCall :: restF) (todoV : d.todo = .stmt SnapshotCopy.Declaration.callV :: restV),
    ∃ t u, Nonempty (S4Shape.Callee.Prefix lexerS3 a c t) ∧
      Nonempty (S4Shape.Callee.Prefix shapeProgram a d u) ∧ SnapshotCopy.Declaration.CallPost a s count base c d t u ∧
      t.todo = restF ∧ u.todo = restV

def declarationEmitCalls : Prop := ∀ {restF restV : List Task}, ∀ (a : EntryInput) (c d : Config) (s : LexState) (count paid base : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (credit : Credit a s.ntok 1) (pair : Stages.StatePair a (.lineTail base) c d)
    (arguments : Inputs c [("$callArgument162",u32 6),("$callArgument163",u64 s.base),
      ("$callArgument164",u64 s.base),("$callArgument165",u64 1)])
    (todoF : c.todo = .stmt fbCall :: restF)
    (todoV : d.todo = .stmt SnapshotCopy.Declaration.fallbackCall :: restV),
    CallsEmitFamilies.Resumed a c d (SnapshotCopy.Declaration.EmitPost a s count paid base c d) restF restV

def pushEmitCalls : Prop := ∀ {restF restV : List Task}, ∀ (a : EntryInput) (c d : Config) (s : LexState) (count base : Nat)
    (current : Current a c s count) (credit : Credit a s.ntok 1)
    (pair : Stages.StatePair a (.afterSnapshot base) c d)
    (arguments : Inputs c [("$callArgument196",u32 7),("$callArgument197",u64 s.base),
      ("$callArgument198",u64 s.base),("$callArgument199",u64 1)])
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (todoF : c.todo = .stmt pushCall :: restF)
    (todoV : d.todo = .stmt Indentation.ChangeCode.pushCall :: restV),
    CallsEmitFamilies.Resumed a c d (Indentation.PushEmit.Post a s count base c d) restF restV

def dedentEmitCalls : Prop := ∀ {restF restV : List Task}, ∀ (a : EntryInput) (c d : Config) (s : LexState) (count base : Nat)
    (current : Current a c s count) (credit : Credit a s.ntok 1)
    (pair : Stages.StatePair a (.afterSnapshot base) c d)
    (arguments : Inputs c [("$callArgument244",u32 8),("$callArgument245",u64 s.base),
      ("$callArgument246",u64 s.base),("$callArgument247",u64 1)])
    (todoF : c.todo = .stmt dedentCall :: restF)
    (todoV : d.todo = .stmt Indentation.Dedent.callV :: restV),
    CallsEmitFamilies.Resumed a c d (Indentation.Dedent.Post a s count base c d) restF restV

def scanCalls : Prop := ∀ (scan : ScanRefines) (a : EntryInput) (c d : Config) (l : Line)
    (s : LexState) (count savedDepth : Nat) (ready : ScanBoundary a c l s count savedDepth)
    (pair : Stages.StatePair a (.recovery l.header.s.base) c d),
    ∃ t u, Hoare.CoreRules.Checked lexerS3 a (scanStatement scanSite) c .normal [] t ∧
      Hoare.CoreRules.Checked shapeProgram a Indentation.Scan.callV d .normal [] u ∧ Indentation.Scan.CallPost a l count savedDepth c d t u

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
