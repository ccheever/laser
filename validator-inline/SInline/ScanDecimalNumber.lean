import SInline.ScanExtend
import SInline.ScanDecimalEntry
import S4Shape.V2.ScanJoint.DecimalNumber

-- @ref LLP 0002.003#118-s4-the-route — reuse both checked numeric prefixes and the existing endpoint model; lift V2's loop execution through added private homes.
namespace SInline.ScanDecimalNumber
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2
open ScanProgress.Decimal
set_option maxRecDepth 1000000
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem arm_unchanged : ScanCode.rewrite ScanProgress.Decimal.arm = ScanProgress.Decimal.arm := by rfl
 theorem overflow_unchanged : ScanCode.rewrite overflow = overflow := by rfl
 theorem kind_unchanged : ScanCode.rewrite kind = kind := by rfl

 theorem run (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanDecimalEntry.Point o entry b) :
    ∃ t u,
      ScanRelation.PairedPath o q.frozen q.actual t u ∧
      CoreRules.ReadEffect numberKeep q.frozen.frame q.frozen.state t.state ∧
      CoreRules.ReadEffect numberKeep q.actual.frame q.actual.state u.state ∧
      Inputs t (numberValues o q.frozen b.logical.cursor) ∧
      Inputs u (numberValues o q.frozen b.logical.cursor) ∧
      t.todo = .stmt ScanDecimal.overflow :: .stmt ScanDecimal.kind :: S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical ∧
      u.todo = .stmt overflow :: .stmt kind :: ScanNondash.commitRest o entry b := by
   let baseF := {q.frozen with todo := S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical}
   let baseV := {q.actual with todo := ScanNondash.commitRest o entry b}
   have inputsF : Inputs baseF (ScanDecimal.numberEnv b.logical.cursor b.logical.cursor o.finish) := by
     intro nv member
     simp only [ScanDecimal.numberEnv,List.mem_cons,List.not_mem_nil,or_false] at member
     rcases member with rfl | rfl | rfl
     · exact S4Shape.V2.ScanJoint.Identifier.frozen_state_inputs q.sync _ (by simp)
     · exact q.frozenReads _ (by simp [S4Shape.V2.ScanJoint.Identifier.carry])
     · exact q.sync.endRead _ (by simp)
   have inputsV : Inputs (ScanExtend.detach baseV) (numberEnv b.logical.cursor b.logical.cursor o.finish) := by
     intro nv member
     simp only [numberEnv,List.mem_cons,List.not_mem_nil,or_false] at member
     rcases member with rfl | rfl | rfl
     · exact (PrivateProjection.read _ _ _ _ q.live.distinct _).symm.trans (q.sync.cursorRead _ (by simp))
     · exact (Projection.named_read shapeScan inlineScan q.actual scan_original_locals q.live.shape _ (by change "begin@1610" ∈ shapeScan.locals.map Local.name; decide +kernel)).trans
         (q.actualReads _ (by simp [S4Shape.V2.ScanJoint.Identifier.carry]))
     · exact (PrivateProjection.read _ _ _ _ q.live.distinct _).symm.trans (q.sync.header_inputs _ (by simp))
   have sourceV : S4Shape.V2.IdentProof.VSource o.av (ScanExtend.detach baseV) :=
     ⟨q.sync.contract,q.sync.variant_source,q.sync.source_initialized⟩
   obtain ⟨t,readF,todoF,valuesF⟩ := frozen_number_prefix o.af baseF b.logical.cursor o.finish
     q.sync.frozenLive.shape q.sync.frozenLive.distinct q.sync.frozenInv.1 inputsF q.sync.cursor_bound q.sync.finish_bound
   obtain ⟨oldU,oldReadV,todoV,oldValuesV⟩ := number_prefix o.av (ScanExtend.detach baseV) b.logical.cursor o.finish
     (ScanExtend.old_shape (Split.live_todo q.live _)) (Projection.scan_live _ q.live).distinct sourceV inputsV q.sync.cursor_bound
     (by have := q.sync.finish_bound; have := o.same.2.2.2.2.1; omega)
   let startV := {baseV with todo := .stmt ScanProgress.Decimal.arm :: baseV.todo}
   have readV := ScanExtend.read_path (actual := startV) (Split.live_todo q.live _)
     (readonly := numberKeep) (by decide +kernel) oldReadV
   let u := ScanExtend.restore startV oldU
   have atF : {baseF with todo := .stmt ScanDecimal.arm :: baseF.todo} = q.frozen := Split.restore_todo q.frozenTodo
   have atV : startV = q.actual := by
     have same : q.actual.todo = .stmt ScanProgress.Decimal.arm :: ScanNondash.commitRest o entry b := by
       simpa only [arm_unchanged] using q.actualTodo
     exact Split.restore_todo same
   rw [atF] at readF
   rw [atV] at readV
   have bytes : BytesThrough o.af o.av q.frozen.state.mem q.actual.state.mem o.finish := by
     intro i bound
     exact q.sync.byte_eq i (by have := q.sync.finish_bound; omega)
   have same := numeric_snapshot_congr bytes b.logical.cursor q.sync.cursor_bound
   have valuesV : Inputs u (numberValues o q.frozen b.logical.cursor) := by
     intro nv member
     have oldMember : nv ∈ [("i@1393",u64 (numericEnd o.av (ScanExtend.detach baseV).state.mem b.logical.cursor o.finish)),
         ("begin@1610",u64 b.logical.cursor),("end@1289",u64 o.finish),
         ("exponent@2293",.bool (numericExponent o.av (ScanExtend.detach baseV).state.mem b.logical.cursor o.finish))] := by
       simpa only [numberValues,same.1,same.2,ScanExtend.detach,baseV,Projection.config] using member
     have declared : nv.1 ∈ shapeScan.locals.map Local.name := by
       simp only [numberValues,List.mem_cons,List.not_mem_nil,or_false] at member
       rcases member with rfl | rfl | rfl | rfl <;> (dsimp only; decide +kernel)
     exact (ScanExtend.read (actual := startV) (Split.live_todo q.live _) declared (HomeExtension.path oldReadV).frame).trans (oldValuesV nv oldMember)
   have pathF := HomeExtension.path readF
   have pathV := HomeExtension.path readV
   exact ⟨t,u,⟨pathF,pathV,HomeExtension.read_bytes (HomeExtension.effect readV)⟩,
     HomeExtension.effect readF,HomeExtension.effect readV,valuesF,valuesV,todoF,todoV⟩

#print axioms run
end SInline.ScanDecimalNumber
