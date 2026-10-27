import SInline.ScanExtend
import SInline.ScanQuotedEntry
import S4Shape.V2.ScanJoint.ColorOrigin

-- @ref LLP 0002.003#118-s4-the-route — instantiate the existing color/string interior facts on a plain projection of the actual state, independent of caller-entry path fields.
namespace SInline.ScanQuotedFacts
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2
open ScanProgress (Sync Path)
open ScanJoint.Quoted
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem facts {entry : Config} (live : LiveFrame inlineScan actual)
    (sync : Sync o frozen (PrivateProjection.config shapeScan.locals.length entry.state actual) current cursor) :
    Color.Facts o frozen (Projection.config shapeScan.locals.length actual) cursor o.finish := by
   refine ⟨⟨sync.frozenInv.1,sync.frozenLive,?_⟩,
     ⟨(Projection.scan_live actual live).shape,(Projection.scan_live actual live).distinct,
       ⟨sync.contract,sync.variant_source,sync.source_initialized⟩,?_⟩,
     Projection.scan_live actual live,sync.byte_eq⟩
   · intro nv member
     simp only [ScanSplit.Quoted.colorEnv,List.mem_cons,List.not_mem_nil,or_false] at member
     rcases member with rfl | rfl
     · exact ScanJoint.Identifier.frozen_state_inputs sync _ (by simp)
     · exact sync.endRead _ (by simp)
   · intro nv member
     exact (PrivateProjection.read _ _ _ _ live.distinct nv.1).symm.trans (sync.header_inputs nv member)

 theorem lift {readonly : List Name} (live : LiveFrame inlineScan actual)
    (names : ∀ name ∈ readonly, name ∈ shapeScan.locals.map Local.name)
    (path : ScanJoint.PairedPath o frozen (Projection.config shapeScan.locals.length actual) t old)
    (read : CoreRules.ReadEffect readonly (Projection.config shapeScan.locals.length actual).frame actual.state old.state) :
    ScanRelation.PairedPath o frozen actual t (ScanExtend.restore actual old) ∧
      CoreRules.ReadEffect readonly actual.frame actual.state (ScanExtend.restore actual old).state := by
   have readPath : CoreRules.ReadPath shapeProgram o.av readonly
       (Projection.config shapeScan.locals.length actual) old :=
     ⟨path.variant.count,path.variant.steps,path.variant.safe,path.variant.immutable,path.variant.frame,path.variant.callers,read⟩
   have lifted := ScanExtend.scoped_read_path live names readPath
   exact ⟨⟨path.frozen,HomeExtension.path lifted,HomeExtension.read_bytes (HomeExtension.effect lifted)⟩,
     HomeExtension.effect lifted⟩

 theorem inputs {values : List (Name × Value)} (live : LiveFrame inlineScan actual)
    (oldFrame : old.frame = (Projection.config shapeScan.locals.length actual).frame)
    (declared : ∀ nv ∈ values, nv.1 ∈ shapeScan.locals.map Local.name)
    (reads : Inputs old values) : Inputs (ScanExtend.restore actual old) values := by
   intro nv member
   exact (ScanExtend.read live (declared nv member) oldFrame).trans (reads nv member)

#print axioms lift
end SInline.ScanQuotedFacts
