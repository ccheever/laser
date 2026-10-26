import S4Shape.V2.ScanJoint.Vendor
import S4Shape.V2.ScanJoint.IdentifierDispatch

-- @ref LLP 0002.003#118-s4-the-route — one joint identifier prefix covers vendor_end and the actual identifier/punctuation split.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync BodyPoint LoadedPoint Header)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def tailTasks (variant : Bool) (o : ScanProgress.Origin) (b : BodyPoint o) : List Task :=
  if variant then ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o)
  else ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)

def commitRest (variant : Bool) (o : ScanProgress.Origin) (b : BodyPoint o) : List Task :=
  .stmt (code variant "RLBRLRLR") :: .stmt (code variant "RLBRLRR") ::
    .stmt (code variant "RLBRR") :: tailTasks variant o b

structure RoutedPoint (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) where
  frozen : Config
  variant : Config
  vendor : Nat
  path : PairedPath o r.frozen r.variant frozen variant
  sync : Sync o frozen variant b.current b.cursor
  frozenReads : Inputs frozen (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
    b.cursor o.finish (b.cursor-b.current.base+1))
  variantReads : Inputs variant (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
    b.cursor o.finish (b.cursor-b.current.base+1))
  frozenVendor : Inputs frozen [("vendor@1684",u64 vendor),("kind@1773",u32 0)]
  variantVendor : Inputs variant [("vendor@1684",u64 vendor),("kind@1773",u32 0)]
  lower : b.cursor ≤ vendor
  upper : vendor ≤ o.finish
  frozenTodo : frozen.todo = .stmt (if ScanSplit.IdentPunct.identifierFlag
    (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) vendor b.cursor
      then identifierArm false else nonIdentifier false) :: commitRest false o b
  variantTodo : variant.todo = .stmt (if ScanSplit.IdentPunct.identifierFlag
    (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) vendor b.cursor
      then identifierArm true else nonIdentifier true) :: commitRest true o b

theorem routing_after_vendor
    (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (entry : EntryPoint o b r) (value : Nat)
    (vendor : ∃ t u, PairedPath o entry.frozen entry.variant t u ∧
      Sync o t u b.current b.cursor ∧
      Inputs t (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
        b.cursor o.finish (b.cursor-b.current.base+1)) ∧
      Inputs u (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
        b.cursor o.finish (b.cursor-b.current.base+1)) ∧
      Inputs t [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧
      Inputs u [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧
      b.cursor ≤ value ∧ value ≤ o.finish ∧
      t.todo = vendorRest false o b ∧ u.todo = vendorRest true o b) :
    ∃ point : RoutedPoint o b r, point.vendor = value := by
  obtain ⟨t,u,vendorPath,sync,carryT,carryU,vendorT,vendorU,lower,upper,todoT,todoU⟩ := vendor
  let f1 := {t with todo := (.stmt (code false "RLBRLRL") :: .stmt (code false "RLBRLRR") ::
    .stmt (code false "RLBRR") :: tailTasks false o b)}
  let v1 := {u with todo := (.stmt (code true "RLBRLRL") :: .stmt (code true "RLBRLRR") ::
    .stmt (code true "RLBRR") :: tailTasks true o b)}
  have p1 : PairedPath o t u f1 v1 := seq_pair o t u
    (by change t.todo = .stmt (code false "RLBRLR") :: _; exact todoT)
    (by change u.todo = .stmt (code true "RLBRLR") :: _; exact todoU)
  let f2 := {t with todo := .stmt (route false) :: commitRest false o b}
  let v2 := {u with todo := .stmt (route true) :: commitRest true o b}
  have p2 : PairedPath o f1 v1 f2 v2 := seq_pair o f1 v1 rfl rfl
  let byte := b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)
  have inputF : Inputs f2 (dispatchInput byte value b.cursor) := by
    intro nv member
    simp only [dispatchInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact carryT _ (by simp [carry,byte])
    · exact vendorT _ (by simp)
    · exact frozen_state_inputs sync _ (by simp)
  have inputV : Inputs v2 (dispatchInput byte value b.cursor) := by
    intro nv member
    simp only [dispatchInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact carryU _ (by simp [carry,byte])
    · exact vendorU _ (by simp)
    · exact sync.cursorRead _ (by simp)
  have boundV : value < 2^64 := by
    have := sync.finish_bound
    have : o.af.n ≤ 16777214 := sync.frozenInv.1.1.1.1
    omega
  have boundC : b.cursor < 2^64 := Nat.lt_of_le_of_lt lower boundV
  obtain ⟨outF,execF,testF⟩ := dispatch_certificate false byte value b.cursor boundV boundC
  obtain ⟨outV,execV,testV⟩ := dispatch_certificate true byte value b.cursor boundV boundC
  obtain ⟨f,v,selected,after,_,_,todoF,todoV,keepsF,keepsV⟩ := select_pair
    (sync.with_todo f2.todo v2.todo)
    (by intro name member; exact List.mem_append_left _ (List.mem_append_left _ member))
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV) rfl rfl execF execV testF testV
  have outF : Inputs f [("vendor@1684",u64 value),("kind@1773",u32 0)] := by
    intro nv member
    have keep : nv.1 ∈ dispatchKeep := by
      simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl <;> simp [dispatchKeep]
    exact (keepsF nv.1 keep).trans (vendorT nv member)
  have outV : Inputs v [("vendor@1684",u64 value),("kind@1773",u32 0)] := by
    intro nv member
    have keep : nv.1 ∈ dispatchKeep := by
      simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl <;> simp [dispatchKeep]
    exact (keepsV nv.1 keep).trans (vendorU nv member)
  exact ⟨⟨f,v,value,entry.path.trans (vendorPath.trans (p1.trans (p2.trans selected))),after,
    carry_preserved carryT (fun name member => keepsF name (List.mem_append_left _ member)),
    carry_preserved carryU (fun name member => keepsV name (List.mem_append_left _ member)),
    outF,outV,lower,upper,todoF,todoV⟩,rfl⟩

theorem routing_pair (vendorRefines : S4Shape.Callee.VendorRefines shapeProgram) (calls : VendorCalls)
    (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (entry : EntryPoint o b r) :
    Nonempty (RoutedPoint o b r) := by
  obtain ⟨t,u,value,rest⟩ := vendor_pair vendorRefines calls entry.sync entry.frozenReads entry.variantReads entry.frozenTodo entry.variantTodo
  obtain ⟨point,_⟩ := routing_after_vendor o b r entry value ⟨t,u,rest⟩
  exact ⟨point⟩

#print axioms routing_pair
end S4Shape.V2.ScanJoint.Identifier
