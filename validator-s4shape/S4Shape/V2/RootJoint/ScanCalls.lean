import S4Shape.V2.RootJoint.ScanResources

-- @ref LLP 0002.003#118-s4-the-route — consume actual scan call execution under the given V2 scan refinement.
namespace S4Shape.V2.RootJoint.Indentation.Scan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootMemory RootSplit RootSplit.IndentScan RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def callV : Stmt := .call ["$callResult267"] "scan_line"
  [.buffer "b",.value (.local "end@5725"),.value (.local "pos@5780"),
   .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]] scanSite

def CallPost (a : EntryInput) (l : Line) (count savedDepth : Nat) (c d t u : Config) : Prop :=
  ∃ after code badCol, Resources a t l after count savedDepth code badCol ∧
    Stages.StatePair a (.recovery l.header.s.base) t u ∧
    Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Effect shapeRoot d u (rootWrites a) ∧
    Inputs u [("$callResult267",u32 code),("bad_col@6782",u32 badCol)]

def Calls : Prop := ∀ (scan : ScanRefines) (a : EntryInput) (c d : Config) (l : Line)
    (s : LexState) (count savedDepth : Nat) (ready : ScanBoundary a c l s count savedDepth)
    (pair : Stages.StatePair a (.recovery l.header.s.base) c d),
    ∃ t u, Hoare.CoreRules.Checked lexerS3 a (scanStatement scanSite) c .normal [] t ∧
      Hoare.CoreRules.Checked shapeProgram a callV d .normal [] u ∧ CallPost a l count savedDepth c d t u

theorem call_pair (calls : Calls) (scan : ScanRefines) (a : EntryInput) (c d : Config) (l : Line)
    (s : LexState) (count savedDepth : Nat) (ready : ScanBoundary a c l s count savedDepth)
    (pair : Stages.StatePair a (.recovery l.header.s.base) c d) :
    ∃ t u, Hoare.CoreRules.Checked lexerS3 a (scanStatement scanSite) c .normal [] t ∧
      Hoare.CoreRules.Checked shapeProgram a callV d .normal [] u ∧ CallPost a l count savedDepth c d t u := by
  exact calls scan a c d l s count savedDepth ready pair

#print axioms call_pair
end S4Shape.V2.RootJoint.Indentation.Scan
