import SInline.RootScanPair
import SInline.RootScanSourceReturn

-- @ref LLP 0002.003#118-s4-the-route — close actual scanner preparation, borrowed nested execution, return, caller effects and the joint source recovery resources under the scanner refinement.
namespace SInline.RootScan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.Callee S4Shape.V2.RootMemory S4Shape.V2.RootJoint
open S4Shape.V2.RootJoint.Indentation.Scan RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem calls : Calls := by
  intro scan a c d l s count savedDepth ready pair liveV
  let cf := {c with todo := .stmt (scanStatement scanSite) :: c.todo}
  let dv := {d with todo := .stmt callV :: d.todo}
  have readyF : ScanBoundary a cf l s count savedDepth :=
    ⟨ready.facts,Structural.current_todo ready.current _,ready.nref,ready.line,ready.base,ready.depth,ready.depthBound,
      ready.stack,ready.saved,ready.balance,ready.seen,ready.first,ready.second,ready.arguments⟩
  have paired := AttributeStep.pair_todo pair cf.todo dv.todo
  have live : LiveFrame inlineRoot dv := Split.live_todo liveV _
  obtain ⟨setup⟩ := scan_setup a cf dv l s count savedDepth readyF paired live rfl rfl
  obtain ⟨values,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,effectF,effectV,memory,cells,frozenPost⟩ :=
    scan_runs scan setup.core readyF.current paired live
  obtain ⟨resumedF,resumedV,returnedF,returnedV,_⟩ := return_success setup readyF.current paired live effectF effectV frozenPost
  obtain ⟨after,code,badCol,resources⟩ := source_resources setup readyF runF live effectF returnedF
  obtain ⟨parentF,parentV⟩ := parent_effects setup readyF.current paired live effectF effectV returnedF returnedV
  have finalPair := returned_pair setup readyF.current paired live effectF effectV memory cells frozenPost returnedF returnedV
    (by simp [Stages.readNames,Stages.coreNames,Stages.lineNames])
  obtain ⟨rf,rv,retF,retV,_frameF,_frameV,_todoF,_todoV,_scopeF,_scopeV,⟨resultCode,valuesEq,resultF,resultV⟩,_⟩ :=
    return_success setup readyF.current paired live effectF effectV frozenPost
  have eqF := Transition.next.inj (Except.ok.inj (retF.symm.trans returnedF))
  have eqV := Transition.next.inj (Except.ok.inj (retV.symm.trans returnedV))
  subst rf; subst rv
  have inputsV : Inputs resumedV [("$callResult267",u32 code),("bad_col@6782",u32 badCol)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl
    · exact (resultV.trans resultF.symm).trans (resources.inputs ("$callResult267",u32 code) (by simp))
    · rw [←RootPairRead.named finalPair (Split.live_after live parentV) "bad_col@6782" (by simp [Stages.readNames])]
      exact resources.inputs ("bad_col@6782",u32 badCol) (by simp)
  obtain ⟨pathF⟩ := S4Shape.Callee.call_prefix setup.core.frozen runF safeF immutableF returnedF
  obtain ⟨pathV⟩ := S4Shape.Callee.call_prefix setup.core.variant runV safeV immutableV returnedV
  have tailF : resumedF.todo=c.todo :=
    (setup.core.frozen.resumed effectF.2.1 returnedF).2.1.trans (List.cons.inj setup.core.frozen.todo.symm).2
  have tailV : resumedV.todo=d.todo :=
    (setup.core.variant.resumed effectV.2.1 returnedV).2.1.trans (List.cons.inj setup.core.variant.todo.symm).2
  exact ⟨resumedF,resumedV,⟨pathF.count,.normal pathF.steps tailF parentF.2.1,pathF.safe,pathF.immutable⟩,
    ⟨pathV.count,.normal pathV.steps tailV parentV.2.1,pathV.safe,pathV.immutable⟩,
    after,code,badCol,resources,finalPair,parentF,parentV,inputsV⟩

#print axioms calls
end SInline.RootScan
