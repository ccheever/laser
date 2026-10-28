import SInline.ScanScalar
import S4Shape.V2.ScanJoint.Vendor

-- @ref LLP 0002.003#118-s4-the-route — replay the unchanged vendor-result copy and assignment under the extended frame.
namespace SInline.ScanVendorFinish
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress
open S4Shape.V2.ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
theorem finish (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (live : LiveFrame inlineScan v)
    (sync : Sync o f (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v) current cursor)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (carryF : Inputs f (carry byte cursor o.finish bad)) (carryV : Inputs v (carry byte cursor o.finish bad))
    (inputF : Inputs f (vendorResultInput value)) (inputV : Inputs v (vendorResultInput value))
    (todoF : f.todo = .stmt (vendorResult false) :: .stmt (vendorCopy false) :: .stmt (vendorAssign false) :: restF)
    (todoV : v.todo = .stmt (vendorResult true) :: .stmt (vendorCopy true) :: .stmt (vendorAssign true) :: restV) :
    ∃ t u, ScanRelation.PairedPath o f v t u ∧ Sync o t (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state u) current cursor ∧
      LiveFrame inlineScan u ∧ Effect inlineScan entry u (scanWrites o.af o.initial o.start o.finish) scanMutable ∧
      Inputs t (carry byte cursor o.finish bad) ∧ Inputs u (carry byte cursor o.finish bad) ∧
      Inputs t [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧
      Inputs u [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧ t.todo = restF ∧ u.todo = restV := by
  have protects : ∀ name ∈ Scan.scanKeep, name ∈ routeKeep := fun _ h => List.mem_append_left _ h
  obtain ⟨m,n,p1,s1,l1,e1,a1,b1,todoM,todoN,keepsF,keepsV⟩ := ScanScalar.pair (codeV := vendorResult true) o entry f v originFrame entryLive live sync cumulative protects
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV) todoF todoV
    (vendor_result_certificate false value) (vendor_result_certificate true value)
  have carryM := carry_preserved carryF keepsF
  have carryN := carry_preserved carryV keepsV
  have mInput : Inputs m [("$ifResult35",u64 value)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact a1 _ _ rfl
  have nInput : Inputs n [("$ifResult35",u64 value)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact b1 _ _ rfl
  obtain ⟨copyF,execF,readF⟩ := vendor_copy_certificate false value
  obtain ⟨copyV,execV,readV⟩ := vendor_copy_certificate true value
  obtain ⟨q,r,p2,s2,l2,e2,a2,b2,todoQ,todoR,keepsQ,keepsR⟩ := ScanScalar.pair (codeV := vendorCopy true) o entry m n originFrame entryLive l1 s1 e1 protects
    (Simple.agrees_of_inputs mInput) (Simple.agrees_of_inputs nInput) todoM todoN execF execV
  have qInput : Inputs q [("$initializer41",u64 value)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact a2 _ _ readF
  have rInput : Inputs r [("$ifResult35",u64 value)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact b2 _ _ readV
  obtain ⟨assignF,execF,readF⟩ := vendor_assign_certificate false value
  obtain ⟨assignV,execV,readV⟩ := vendor_assign_certificate true value
  obtain ⟨t,u,p3,s3,l3,e3,a3,b3,todoT,todoU,keepsT,keepsU⟩ := ScanScalar.pair (codeV := vendorAssign true) o entry q r originFrame entryLive l2 s2 e2 protects
    (Simple.agrees_of_inputs qInput) (Simple.agrees_of_inputs rInput) todoQ todoR execF execV
  exact ⟨t,u,p1.trans (p2.trans p3),s3,l3,e3,
    carry_preserved (carry_preserved carryM keepsQ) keepsT,
    carry_preserved (carry_preserved carryN keepsR) keepsU,
    inputs_of_agrees a3 readF,inputs_of_agrees b3 readV,todoT,todoU⟩


#print axioms finish
end SInline.ScanVendorFinish
