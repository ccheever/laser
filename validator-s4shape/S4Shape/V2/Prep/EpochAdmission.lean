import S4Shape.V2.Prep.AllocationCuts
import S4Shape.V2.Prep.ResourceRows

-- @ref LLP 0002.003#118-s4-the-route — turn constructed source checkpoints into admissions for every actually reachable call in the same unchanged-allocation prefix.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
variable {writes : Addr → Prop}

 def NoAllocationSourcePrefix (c d : Config) : Prop :=
   ∃ n, Steps lexerS3 n c d ∧ d.state.nextCell = c.state.nextCell

 theorem size_admission_on_source_epoch
    (helper : SizeHelper)
    (checkpoint : ∃ p n, Steps lexerS3 n origin p ∧ p.frame = origin.frame ∧
      p.state.nextCell = origin.state.nextCell ∧ SizeSiteFacts helper caller mutable a entry p)
    (reached : NoAllocationSourcePrefix origin c)
    (pending : c.todo = .stmt (.call dst helper.row.frozen.name args site) :: rest) :
    SizeSiteFacts helper caller mutable a entry c := by
  obtain ⟨p,n,path,_,allocation,facts⟩ := checkpoint
  obtain ⟨count,prefix_,sameAllocation⟩ := reached
  obtain ⟨arg0,arg1,dst0,site0,rest0,tail0,begin0,finish0,pending0,_⟩ := facts.arguments
  have equal := allocating_calls_same_no_allocation_epoch path allocation pending0 prefix_ sameAllocation pending
    (show lexerS3.function helper.row.frozen.name = .ok helper.row.frozen from by cases helper <;> rfl)
    (show 0 < helper.row.frozen.locals.length from by cases helper <;> decide)
  rw [equal]
  exact facts

 theorem scan_admission_on_source_epoch
    (checkpoint : ∃ p n, Steps lexerS3 n origin p ∧ p.frame = origin.frame ∧
      p.state.nextCell = origin.state.nextCell ∧ ScanSiteFacts a entry p)
    (reached : NoAllocationSourcePrefix origin c)
    (pending : c.todo = .stmt (.call dst "scan_line" args site) :: rest) : ScanSiteFacts a entry c := by
  obtain ⟨p,n,path,_,allocation,facts⟩ := checkpoint
  obtain ⟨count,prefix_,sameAllocation⟩ := reached
  obtain ⟨s,start,finish,available,site0,rest0,tail0,ready,inputs,badRead,endRead,startRead,pending0,_⟩ := facts.resources
  have equal := allocating_calls_same_no_allocation_epoch path allocation pending0 prefix_ sameAllocation pending
    (show lexerS3.function "scan_line" = .ok LaserFragment.fn_934 from rfl) (by decide)
  rw [equal]
  exact facts

 theorem template_admission_on_source_epoch
    (checkpoint : ∃ p n, Steps lexerS3 n origin p ∧ p.frame = origin.frame ∧
      p.state.nextCell = origin.state.nextCell ∧ TemplateSiteFacts caller mutable a entry p writes)
    (reached : NoAllocationSourcePrefix origin c)
    (pending : c.todo = .stmt (.call dst "template_end" args site) :: rest) :
    TemplateSiteFacts caller mutable a entry c writes := by
  obtain ⟨p,n,path,_,allocation,facts⟩ := checkpoint
  obtain ⟨count,prefix_,sameAllocation⟩ := reached
  obtain ⟨arg0,arg1,arg2,dst0,dst1,start,limit,committed,scratch,slots,syntax_,_⟩ := facts.resources
  obtain ⟨site0,rest0,tail0,pending0,_⟩ := syntax_.tasks
  have equal := allocating_calls_same_no_allocation_epoch path allocation pending0 prefix_ sameAllocation pending
    (show lexerS3.function "template_end" = .ok LaserFragment.fn_947 from rfl) (by decide)
  rw [equal]
  exact facts

 theorem emit_admission_on_source_epoch
    (checkpoint : ∃ p n, Steps lexerS3 n origin p ∧ p.frame = origin.frame ∧
      p.state.nextCell = origin.state.nextCell ∧ EmitSiteFacts parent a entry p writes)
    (reached : NoAllocationSourcePrefix origin c)
    (pending : c.todo = .stmt (.call dst "emit" args site) :: rest) :
    EmitSiteFacts parent a entry c writes := by
  obtain ⟨p,n,path,_,allocation,facts⟩ := checkpoint
  obtain ⟨count,prefix_,sameAllocation⟩ := reached
  obtain ⟨s,kind,begin,finish,col,available,arg0,arg1,arg2,arg3,bounded,prefixTok,credit,kindBound,ordered,
    endBound,colLower,colUpper,space,inputs,r0,r1,r2,r3,⟨site0,rest0,tail0,pending0,_⟩,_⟩ := facts.resources
  have equal := allocating_calls_same_no_allocation_epoch path allocation pending0 prefix_ sameAllocation pending
    (show lexerS3.function "emit" = .ok LaserFragment.fn_933 from rfl) (by decide)
  rw [equal]
  exact facts

#print axioms size_admission_on_source_epoch
#print axioms scan_admission_on_source_epoch
#print axioms template_admission_on_source_epoch
#print axioms emit_admission_on_source_epoch
end S4Shape.Callee
