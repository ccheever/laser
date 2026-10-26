import S4Shape.V2.RootJoint.CallsScanPost
import S4Shape.V2.RootJoint.CallsScanPair
import S4Shape.V2.RootJoint.CallsScanSourceReturn

-- @ref LLP 0002.003#118-s4-the-route — close all six direct root-call families by reusing S3's frozen scan resources and the nine-cell joint return.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem scan_return_post : Indentation.Scan.ReturnPost := by
  intro a c d l s count savedDepth ready pair setup values t u n runF effectF effectV memory cells frozenPost resumedF resumedV returnedF returnedV
  obtain ⟨after,code,badCol,resources⟩ := Indentation.Scan.source_resources setup ready runF effectF returnedF
  have paired := Indentation.Scan.returned_pair setup ready.current pair effectF effectV memory cells frozenPost returnedF returnedV
    (by simp [Stages.readNames,Stages.coreNames,Stages.lineNames])
  obtain ⟨rf,rv,retF,retV,frameF,frameV,todoF,todoV,scopeF,scopeV,⟨resultCode,valuesEq,resultF,resultV⟩,_⟩ :=
    Indentation.Scan.return_success setup ready.current pair effectF effectV frozenPost
  have eqF := Transition.next.inj (Except.ok.inj (retF.symm.trans returnedF))
  have eqV := Transition.next.inj (Except.ok.inj (retV.symm.trans returnedV))
  subst rf; subst rv
  refine ⟨after,code,badCol,resources,paired,?_⟩
  intro nv member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl|rfl
  · exact (resultV.trans resultF.symm).trans (resources.inputs ("$callResult267",u32 code) (by simp))
  · rw [←paired.reads "bad_col@6782" (by simp [Stages.readNames])]
    exact resources.inputs ("bad_col@6782",u32 badCol) (by simp)

 theorem direct_scan_calls : CallsDirect.scanCalls := Indentation.Scan.call_pair_of_post scan_return_post

 theorem direct_rows : CallsDirect.Rows := CallsDirect.rows_of_scan direct_scan_calls

#print axioms scan_return_post
#print axioms direct_scan_calls
#print axioms direct_rows
end S4Shape.V2.RootJoint
