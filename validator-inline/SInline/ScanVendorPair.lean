import SInline.ScanVendorCall
import SInline.ScanVendorFinish
import SInline.ScanSelect
import SInline.ScanTaskPair
import S4Shape.V2.ScanJoint.SitesExecuteVendor

-- @ref LLP 0002.003#118-s4-the-route — replay the dash-only vendor call path using the real endpoint invocation and unchanged scalar certificates.
namespace SInline.ScanVendorPair
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape.V2
open ScanProgress (Sync)
open ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
 theorem pair (o : ScanProgress.Origin) (entry : Config) (originFrame : o.variant = Projection.config shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (live : LiveFrame inlineScan v)
    (sync : Sync o f (PrivateProjection.config shapeScan.locals.length entry.state v) current cursor)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (carryF : Inputs f (carry 45 cursor o.finish bad)) (carryV : Inputs v (carry 45 cursor o.finish bad))
    (todoF : f.todo = .stmt (vendor false) :: restF) (todoV : v.todo = .stmt (vendor true) :: restV) :
    ∃ t u value, ScanRelation.PairedPath o f v t u ∧ Sync o t (PrivateProjection.config shapeScan.locals.length entry.state u) current cursor ∧
      LiveFrame inlineScan u ∧ Effect inlineScan entry u (scanWrites o.af o.initial o.start o.finish) scanMutable ∧
      Inputs t (carry 45 cursor o.finish bad) ∧ Inputs u (carry 45 cursor o.finish bad) ∧
      Inputs t [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧ Inputs u [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧
      cursor ≤ value ∧ value ≤ o.finish ∧ t.todo = restF ∧ u.todo = restV := by
  have protects : ∀ name ∈ Scan.scanKeep, name ∈ routeKeep := fun _ h => List.mem_append_left _ h
  let f1 := {f with todo := .stmt (vendorPair false) :: .stmt (vendorAssign false) :: restF}
  let v1 := {v with todo := .stmt (vendorPair true) :: .stmt (vendorAssign true) :: restV}
  have p1 : ScanRelation.PairedPath o f v f1 v1 := ScanTaskPair.seq o f v
    (by change f.todo = .stmt (vendor false) :: restF; exact todoF)
    (by change v.todo = .stmt (vendor true) :: restV; exact todoV)
  let f2 := {f with todo := .stmt (vendorChoice false) :: .stmt (vendorCopy false) :: .stmt (vendorAssign false) :: restF}
  let v2 := {v with todo := .stmt (vendorChoice true) :: .stmt (vendorCopy true) :: .stmt (vendorAssign true) :: restV}
  have p2 : ScanRelation.PairedPath o f1 v1 f2 v2 := ScanTaskPair.seq o f1 v1 rfl rfl
  have inputF : Inputs f2 [("c@1484",u8 45)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact carryF ("c@1484",.bits .w8 45) (by simp [carry,u8,Width.bits])
  have inputV : Inputs v2 [("c@1484",u8 45)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact carryV ("c@1484",.bits .w8 45) (by simp [carry,u8,Width.bits])
  obtain ⟨prepF,execF,testF⟩ := vendor_prep_certificate false
  obtain ⟨prepV,execV,testV⟩ := vendor_prep_certificate true
  obtain ⟨m,n,p3,s3,l3,e3,_,_,todoM,todoN,keepsM,keepsN⟩ := ScanSelect.pair (prepV := vendorPrep true) (condV := vendorCondition true)
    (yesV := vendorYes true) (noV := vendorNo true) o entry f2 v2 originFrame entryLive
    (Split.live_todo live _) (sync.with_todo f2.todo v2.todo) cumulative protects
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    rfl rfl (CorePureControl.execute _ _ _ _ _ none execF) (CorePureControl.execute _ _ _ _ _ none execV) testF testV
  have carryM := carry_preserved carryF keepsM
  have carryN := carry_preserved carryV keepsN
  let f4 := {m with todo := (.stmt (vendorArgs false) :: .stmt (vendorCallTail false) :: .stmt (vendorCopy false) :: .stmt (vendorAssign false) :: restF)}
  let v4 := {n with todo := (.stmt (vendorArgs true) :: .stmt (vendorCallTail true) :: .stmt (vendorCopy true) :: .stmt (vendorAssign true) :: restV)}
  have p4 : ScanRelation.PairedPath o m n f4 v4 := ScanTaskPair.seq o m n
    (by change m.todo = .stmt (vendorYes false) :: _ at todoM; exact todoM)
    (by change n.todo = .stmt (vendorYes true) :: _ at todoN; exact todoN)
  have argsF : Inputs f4 [("i@1393",u64 cursor),("end@1289",u64 o.finish)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact frozen_state_inputs s3 _ (by simp)
    · exact s3.endRead _ member
  have argsV : Inputs v4 [("i@1393",u64 cursor),("end@1289",u64 o.finish)] := fun nv member => ProjectionObservations.reads _ _ _ _ l3.distinct _ _ (s3.header_inputs nv member)
  obtain ⟨argsOutF,execF,readsF⟩ := vendor_args_certificate false cursor o.finish
  obtain ⟨argsOutV,execV,_⟩ := vendor_args_certificate true cursor o.finish
  obtain ⟨q,r,p5,s5,l5,e5,agreeF,_,todoQ,todoR,keepsQ,keepsR⟩ := ScanScalar.pair (codeV := vendorArgs true) o entry f4 v4 originFrame entryLive
    (Split.live_todo l3 _) (s3.with_todo f4.todo v4.todo) e3 protects
    (Simple.agrees_of_inputs argsF) (Simple.agrees_of_inputs argsV) rfl rfl execF execV
  have carryQ := carry_preserved carryM keepsQ
  have carryR := carry_preserved carryN keepsR
  let callRestF := .stmt (vendorResult false) :: .stmt (vendorCopy false) :: .stmt (vendorAssign false) :: restF
  let callRestV := .stmt (vendorResult true) :: .stmt (vendorCopy true) :: .stmt (vendorAssign true) :: restV
  let cf := {q with todo := .stmt (vendorCall false) :: callRestF}
  let cv := {r with todo := .stmt (vendorCall true) :: callRestV}
  have p6 : ScanRelation.PairedPath o q r cf cv := ScanTaskPair.seq o q r
    (by change q.todo = .stmt (vendorCallTail false) :: _ at todoQ; exact todoQ)
    (by change r.todo = .stmt (vendorCallTail true) :: _ at todoR; exact todoR)
  obtain ⟨x,y,p7,l7,e7,value,s7,resultX,resultY,guarantee,todoX,todoY,keepCallF,keepCallV⟩ :=
    ScanVendorCall.invoke (c := cf) (d := cv) (restF := callRestF) (restV := callRestV) o entry originFrame entryLive (Split.live_todo l5 _) (s5.with_todo cf.todo cv.todo) e5
      (inputs_of_agrees agreeF readsF) rfl rfl
  have absent : (Scan.endpointSite EndpointHelper.vendor).destination ∉ routeKeep := by decide +kernel
  have carryX := carry_preserved carryQ (fun name member => keepCallF name (by intro same; subst name; exact absent member))
  have carryY := carry_preserved carryR (fun name member => keepCallV name (by intro same; subst name; exact absent member))
  have lower := guarantee.1
  have upper := guarantee.2.1
  obtain ⟨t,u,p8,s8,l8,e8,carryT,carryU,valuesT,valuesU,todoT,todoU⟩ :=
    ScanVendorFinish.finish o entry originFrame entryLive l7 s7 e7 carryX carryY resultX resultY todoX todoY
  exact ⟨t,u,value,p1.trans (p2.trans (p3.trans (p4.trans (p5.trans (p6.trans (p7.trans p8)))))),
    s8,l8,e8,carryT,carryU,valuesT,valuesU,lower,upper,todoT,todoU⟩

#print axioms pair
end SInline.ScanVendorPair
