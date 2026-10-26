import S4Shape.V2.RootJoint.ScanResources

-- @ref LLP 0002.003#118-s4-the-route — apply the given V2 scan refinement at its actual prepared call and caller return.
namespace S4Shape.V2.RootJoint.Indentation.Scan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootMemory RootSplit RootSplit.IndentScan RootSplit.Structural
open S4Shape.Callee (PreparedPair ResumeData)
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

def Calls : Prop := ∀ a c d l s count savedDepth,
  ScanBoundary a c l s count savedDepth → Stages.StatePair a (.recovery l.header.s.base) c d →
  ∀ restF restV, c.todo = .stmt (scanStatement scanSite) :: restF → d.todo = .stmt callV :: restV →
  ∃ setup : PreparedPair shapeProgram LaserFragment.fn_934 shapeScan ScanPre c d,
    setup.entry.af = a ∧ setup.entry.av = a ∧
    ResumeData setup scanWritesFor scanMutable (CallPost a l count savedDepth c d)

theorem call_pair (calls : Calls) (scan : ScanRefines) (a : EntryInput) (c d : Config) (l : Line)
    (s : LexState) (count savedDepth : Nat) (ready : ScanBoundary a c l s count savedDepth)
    (pair : Stages.StatePair a (.recovery l.header.s.base) c d) :
    ∃ t u, Hoare.CoreRules.Checked lexerS3 a (scanStatement scanSite) c .normal [] t ∧
      Hoare.CoreRules.Checked shapeProgram a callV d .normal [] u ∧ CallPost a l count savedDepth c d t u := by
  let cf := {c with todo := .stmt (scanStatement scanSite) :: c.todo}
  let dv := {d with todo := .stmt callV :: d.todo}
  have readyF : ScanBoundary a cf l s count savedDepth :=
    ⟨ready.facts,current_todo ready.current _,ready.nref,ready.line,ready.base,ready.depth,ready.depthBound,
      ready.stack,ready.saved,ready.balance,ready.seen,ready.first,ready.second,ready.arguments⟩
  obtain ⟨setup,inputF,inputV,resume⟩ := calls a cf dv l s count savedDepth readyF
    (AttributeStep.pair_todo pair _ _) c.todo d.todo rfl rfl
  obtain ⟨t,u,⟨pathF⟩,⟨pathV⟩,after,tailF,tailV⟩ := prepared_call (scan_function scan) setup inputF inputV resume
  obtain ⟨state,code,badCol,resources,afterPair,effectF,effectV,inputsV⟩ := after
  have tailF' : t.todo = c.todo := tailF.trans (List.cons.inj setup.frozen.todo.symm).2
  have tailV' : u.todo = d.todo := tailV.trans (List.cons.inj setup.variant.todo.symm).2
  exact ⟨t,u,⟨pathF.count,.normal pathF.steps tailF' effectF.2.1,pathF.safe,pathF.immutable⟩,
    ⟨pathV.count,.normal pathV.steps tailV' effectV.2.1,pathV.safe,pathV.immutable⟩,
    state,code,badCol,resources,afterPair,effectF,effectV,inputsV⟩

#print axioms call_pair
end S4Shape.V2.RootJoint.Indentation.Scan
