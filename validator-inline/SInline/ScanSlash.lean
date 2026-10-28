import SInline.ScanRangeRead
import SInline.ScanEntry
import S4Shape.V2.ScanJoint.Slash

-- @ref LLP 0002.003#118-s4-the-route — execute noncomment slash lookahead before the shared begin/column and punctuation routes.
namespace SInline.ScanSlash
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open S4Shape.V2.ScanProgress (Sync)
open S4Shape.V2.ScanJoint.Identifier
set_option maxRecDepth 1000000
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem slash_front (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (slash : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) = 47)
    (noncomment : ¬(byteAt o.af b.logical.frozen.state.mem b.logical.cursor = 47 ∧
      byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1) = 47)) :
    ∃ p : ScanFront.Point o entry b,
      ScanRelation.PairedPath o r.logical.frozen r.actual p.frozen p.actual := by
  have sync : Sync o r.logical.frozen
      (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state r.actual)
      b.logical.current b.logical.cursor := by
    have law := r.logical.sync.with_todo r.logical.frozen.todo r.actual.todo
    rw [r.projected] at law
    exact law
  have inputF : Inputs r.logical.frozen (frontInput 47 b.logical.cursor b.logical.current.base) := by
    intro nv member
    simp only [frontInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · simpa only [slash] using r.logical.frozenByte ("c@1484",.bits .w8 (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))) (by simp)
    · exact frozen_state_inputs sync _ (by simp)
    · exact frozen_state_inputs sync _ (by simp [LexState.values])
  have inputV : Inputs r.actual (frontInput 47 b.logical.cursor b.logical.current.base) := by
    intro nv member
    simp only [frontInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · apply ScanLoaded.reads r; simpa only [slash] using r.logical.variantByte ("c@1484",.bits .w8 (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))) (by simp)
    · exact ProjectionObservations.reads _ _ _ _ r.live.distinct _ _ (variant_state_inputs sync _ (by simp))
    · exact ProjectionObservations.reads _ _ _ _ r.live.distinct _ _ (variant_state_inputs sync _ (by simp [LexState.values]))
  have bound : b.logical.cursor+1 < o.af.n+64 := by have := b.logical.inside; have := b.logical.sync.finish_bound; omega
  have hn : o.af.n ≤ 16777214 := b.logical.sync.frozenInv.1.1.1.1
  have lookF : r.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 (b.logical.cursor+1)) ≠ 47 := by
    intro eq
    apply noncomment
    refine ⟨by change (b.logical.frozen.state.mem _).toNat = 47; rw [slash]; rfl,?_⟩
    have same := (checkpoint_source sync (b.logical.cursor+1) bound).trans
      (checkpoint_source b.logical.sync (b.logical.cursor+1) bound).symm
    change (b.logical.frozen.state.mem _).toNat = 47
    rw [← same,eq]
    rfl
  have lookV : r.actual.state.mem (o.av.source+BitVec.ofNat 64 (b.logical.cursor+1)) ≠ 47 := by
    have bytes := (sync.source_bytes (b.logical.cursor+1) bound).1
    change r.logical.frozen.state.mem _ = r.actual.state.mem _ at bytes
    rw [← bytes]
    exact lookF
  obtain ⟨outF,execF,readsF⟩ := slash_front_frozen o.af r.logical.frozen.state.mem b.logical.cursor b.logical.current.base bound hn lookF
  obtain ⟨outV,execV,readsV⟩ := slash_front_variant o.av r.actual.state.mem b.logical.cursor b.logical.current.base
    (by simpa only [o.same.2.2.2.2.1] using bound) (by simpa only [o.same.2.2.2.2.1] using hn) lookV
  have unchanged : ScanCode.rewrite (frontRest true) = frontRest true := by rfl
  obtain ⟨f,v,path,after,live,effect,agreeF,agreeV,todoF,todoV,_,_⟩ := ScanRangeRead.pair
    (codeF := frontRest false) (codeV := frontRest true) (readonly := frontKeep)
    (argF := "$callArgument21") (argV := "i@1393") (dst := "$callResult22") (site := slashSite)
    o entry r.logical.frozen r.actual originFrame entryLive r.live sync r.effect
    (fun _ h => List.mem_append_left _ h) (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    r.logical.frozenTodo r.actualTodo unchanged execF execV
  refine ⟨⟨f,v,after,live,effect,?_,?_,todoF,todoV⟩,path⟩
  · simpa only [slash] using (inputs_of_agrees agreeF readsF)
  · simpa only [slash] using (inputs_of_agrees agreeV readsV)

#print axioms slash_front
end SInline.ScanSlash
