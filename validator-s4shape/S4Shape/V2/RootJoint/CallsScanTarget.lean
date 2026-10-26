import S4Shape.V2.RootJoint.CallsScanSource
import S4Shape.V2.RootJoint.CallsDirect

-- @ref LLP 0002.003#118-s4-the-route — expose only the target scan execution and joint return as the remaining direct root-call obligation; the frozen call is closed.
namespace S4Shape.V2.RootJoint.CallsDirect
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory RootSplit RootSplit.IndentScan RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- Source execution, all recovery resources and fixed reads are supplied by
`Indentation.Scan.source_call`. The row must prepare, run and return V2's
literal scan under its actual root, preserving the joint recovery relation. -/
def ScanTarget : Prop := ∀ (scan : ScanRefines) (a : EntryInput) (c d : Config) (l : Line)
    (s : LexState) (count savedDepth : Nat),
  ScanBoundary a c l s count savedDepth → Stages.StatePair a (.recovery l.header.s.base) c d →
  ∀ t after code badCol,
    Hoare.CoreRules.Checked lexerS3 a (scanStatement scanSite) c .normal [] t →
    Effect LaserFragment.fn_935 c t (rootWrites a) [] →
    Indentation.Scan.Resources a t l after count savedDepth code badCol →
    Inputs t [("$callResult267",u32 code),("bad_col@6782",u32 badCol)] → Keeps fixedNames c t →
    ∃ u, Hoare.CoreRules.Checked shapeProgram a Indentation.Scan.callV d .normal [] u ∧
      Stages.StatePair a (.recovery l.header.s.base) t u ∧ Effect shapeRoot d u (rootWrites a) [] ∧
      Inputs u [("$callResult267",u32 code),("bad_col@6782",u32 badCol)]

theorem scan_calls_of_target (target : ScanTarget) : scanCalls := by
  intro scan a c d l s count savedDepth ready pair
  obtain ⟨t,after,code,badCol,checked,effect,resources,inputs,kept⟩ :=
    Indentation.Scan.source_call a c l s count savedDepth ready
  obtain ⟨u,checkedV,paired,effectV,inputsV⟩ :=
    target scan a c d l s count savedDepth ready pair t after code badCol checked effect resources inputs kept
  exact ⟨t,u,checked,checkedV,after,code,badCol,resources,paired,effect,effectV,inputsV⟩

theorem rows_of_scan_target (target : ScanTarget) : Rows := rows_of_scan (scan_calls_of_target target)

#print axioms scan_calls_of_target
#print axioms rows_of_scan_target
end S4Shape.V2.RootJoint.CallsDirect
