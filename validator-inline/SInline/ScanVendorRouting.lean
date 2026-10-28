import SInline.ScanVendorPair
import SInline.ScanNondash

-- @ref LLP 0002.003#118-s4-the-route — select identifier or punctuation after the real dash/vendor result, preserving its bounds and actual inline continuation.
namespace SInline.ScanVendorRouting
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape.V2 ScanProgress ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
structure Point (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) where
  frozen : Config
  actual : Config
  value : Nat
  sync : Sync o frozen (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state actual)
    b.logical.current b.logical.cursor
  live : LiveFrame inlineScan actual
  effect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable
  frozenReads : Inputs frozen (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
    b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1))
  actualReads : Inputs actual (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
    b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1))
  frozenVendor : Inputs frozen [("vendor@1684",u64 value),("kind@1773",u32 0)]
  actualVendor : Inputs actual [("vendor@1684",u64 value),("kind@1773",u32 0)]
  lower : b.logical.cursor ≤ value
  upper : value ≤ o.finish
  frozenTodo : frozen.todo = .stmt (if ScanSplit.IdentPunct.identifierFlag
    (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) value b.logical.cursor
      then identifierArm false else nonIdentifier false) :: S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical
  actualTodo : actual.todo = .stmt (ScanCode.rewrite (if ScanSplit.IdentPunct.identifierFlag
    (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) value b.logical.cursor
      then identifierArm true else nonIdentifier true)) :: ScanNondash.commitRest o entry b

 theorem route (o : ScanProgress.Origin) (entry : Config) (originFrame : o.variant = Projection.config shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (p : ScanEntry.Point o entry b)
    (dash : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) = 45) :
    ∃ q : Point o entry b, ScanRelation.PairedPath o p.frozen p.actual q.frozen q.actual := by
  let byte := b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)
  obtain ⟨t,u,value,vendorPath,sync,live,effect,carryT,carryU,vendorT,vendorU,lower,upper,todoT,todoU⟩ :=
    ScanVendorPair.pair o entry originFrame entryLive p.live p.sync p.effect
      (by simpa only [dash] using p.frozenReads) (by simpa only [dash] using p.actualReads) p.frozenTodo p.actualTodo
  have carryT : Inputs t (carry byte b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1)) := by simpa only [byte,dash] using carryT
  have carryU : Inputs u (carry byte b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1)) := by simpa only [byte,dash] using carryU
  let f1 := {t with todo := (.stmt (code false "RLBRLRL") :: .stmt (code false "RLBRLRR") ::
    .stmt (code false "RLBRR") :: tailTasks false o b.logical)}
  let v1 := {u with todo := (.stmt (ScanCode.rewrite (code true "RLBRLRL")) ::
    .stmt (ScanCode.rewrite (code true "RLBRLRR")) :: .stmt (ScanCode.rewrite (code true "RLBRR")) ::
    ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry))}
  have first : ScanRelation.PairedPath o t u f1 v1 := ScanTasks.seq_pair o t u todoT todoU
  let f2 := {t with todo := (.stmt (S4Shape.V2.ScanJoint.Identifier.route false) :: S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical)}
  let v2 := {u with todo := (.stmt (ScanCode.rewrite (S4Shape.V2.ScanJoint.Identifier.route true)) :: ScanNondash.commitRest o entry b)}
  have second : ScanRelation.PairedPath o f1 v1 f2 v2 := ScanTasks.seq_pair o f1 v1 rfl rfl
  have dispatchF : Inputs f2 (dispatchInput byte value b.logical.cursor) := by
    intro nv member
    simp only [dispatchInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact carryT _ (by simp [carry,byte])
    · exact vendorT _ (by simp)
    · exact frozen_state_inputs sync _ (by simp)
  have dispatchV : Inputs v2 (dispatchInput byte value b.logical.cursor) := by
    intro nv member
    simp only [dispatchInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact carryU _ (by simp [carry,byte])
    · exact vendorU _ (by simp)
    · exact (PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan u entry.state scan_original_locals
        live.shape live.distinct "i@1393" (by decide +kernel)).symm.trans (sync.cursorRead ("i@1393",u64 b.logical.cursor) (by simp))
  have boundV : value < 2^64 := by
    have := sync.finish_bound; have : o.af.n ≤ 16777214 := sync.frozenInv.1.1.1.1; omega
  have boundC : b.logical.cursor < 2^64 := by omega
  obtain ⟨outF,execF,testF⟩ := dispatch_certificate false byte value b.logical.cursor boundV boundC
  obtain ⟨outV,execV,testV⟩ := dispatch_certificate true byte value b.logical.cursor boundV boundC
  obtain ⟨f,v,selected,after,afterLive,complete,_,_,todoF,todoV,keepsF,keepsV⟩ := ScanSelect.pair o entry f2 v2
    originFrame entryLive (Split.live_todo live _) (sync.with_todo f2.todo v2.todo) effect
    (by intro name member; exact List.mem_append_left _ (List.mem_append_left _ member))
    (Simple.agrees_of_inputs dispatchF) (Simple.agrees_of_inputs dispatchV) rfl rfl
    (CorePureControl.execute _ _ _ _ _ _ execF) (CorePureControl.execute _ _ _ _ _ _ execV) testF testV
  have outVendorF : Inputs f [("vendor@1684",u64 value),("kind@1773",u32 0)] := by
    intro nv member
    have keep : nv.1 ∈ dispatchKeep := by
      simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl <;> simp [dispatchKeep]
    exact (keepsF nv.1 keep).trans (vendorT nv member)
  have outVendorV : Inputs v [("vendor@1684",u64 value),("kind@1773",u32 0)] := by
    intro nv member
    have keep : nv.1 ∈ dispatchKeep := by
      simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl <;> simp [dispatchKeep]
    exact (keepsV nv.1 keep).trans (vendorU nv member)
  exact ⟨⟨f,v,value,after,afterLive,complete,
      carry_preserved carryT (fun n h => keepsF n (List.mem_append_left _ h)),
      carry_preserved carryU (fun n h => keepsV n (List.mem_append_left _ h)),
      outVendorF,outVendorV,lower,upper,todoF,todoV⟩,vendorPath.trans (first.trans (second.trans selected))⟩

#print axioms route
end SInline.ScanVendorRouting
