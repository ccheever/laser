import SInline.ScanPunctRead
import SInline.ScanPunctCall

-- @ref LLP 0002.003#118-s4-the-route — compose actual initialized punctuation arguments with the proved cloned call and retain the caller checkpoint.
namespace SInline.ScanPunctInvoke
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.ScanProgress
open S4Shape.V2.ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

def code (cp : ScanPunctRead.Point o entry b p q) : Nat :=
  punctCode (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)).toNat cp.right.toNat

structure Returned (cp : ScanPunctRead.Point o entry b p q) where
  frozen : Config
  actual : Config
  path : ScanRelation.PairedPath o cp.frozen cp.actual frozen actual
  sync : Sync o frozen (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state actual)
    b.logical.current b.logical.cursor
  live : LiveFrame inlineScan actual
  effect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable
  frozenReads : Inputs frozen (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
    b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1))
  actualReads : Inputs actual (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
    b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1))
  frozenResult : Inputs frozen [("$callResult377",u32 (code cp))]
  actualResult : Inputs actual [("$callResult377",u32 (code cp))]
  bound : code cp ≤ 41
  two : 0 < code cp → code cp ≤ 22 → cp.right ≠ 0
  frozenTodo : frozen.todo = punctCallRest false o b.logical
  actualTodo : actual.todo = ScanPunctRead.targetRest o entry b

theorem invoke (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (p : ScanNondash.Point o entry b)
    (q : ScanPunctEntry.Point o entry b p) (cp : ScanPunctRead.Point o entry b p q) :
    Nonempty (Returned cp) := by
  obtain ⟨f,v,path,sync,live,effect,resultF,resultV,bound,two,todoF,todoV,keepF,keepV⟩ :=
    ScanPunctCall.call o entry cp.frozen cp.actual b.logical.current b.logical.cursor
      originFrame entryLive cp.live cp.sync cp.effect
      (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) cp.right
      cp.frozenArgs cp.actualArgs cp.frozenTodo cp.actualTodo
  have carryF : Inputs f (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
      b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1)) := by
    intro nv member
    have different : nv.1 ≠ "$callResult377" := by
      simp only [carry,List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl | rfl | rfl <;> (dsimp only; decide +kernel)
    exact (keepF nv.1 different).trans (cp.frozenReads nv member)
  have carryV : Inputs v (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
      b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1)) := by
    intro nv member
    have readonly_ : nv.1 ∈ Punct.readonly := by
      simp only [carry,List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl | rfl | rfl <;> (dsimp only; decide +kernel)
    exact (keepV nv.1 readonly_).trans (cp.actualReads nv member)
  exact ⟨⟨f,v,path,sync,live,effect,carryF,carryV,resultF,resultV,bound,two,todoF,todoV⟩⟩

#print axioms invoke
end SInline.ScanPunctInvoke
