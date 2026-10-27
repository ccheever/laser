import SInline.ScanTemplateTail

-- @ref LLP 0002.003#118-s4-the-route — join the existing template helper proof, actual inline call snapshots and local Option tail.
namespace SInline.ScanTemplate
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2 ScanJoint ScanJoint.Quoted
 theorem execute (o : ScanProgress.Origin) (entry : Config) (originFrame : o.variant = Projection.config shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (q : ScanQuotedEntry.Point o entry b startF startV .template (arm false .template) (arm true .template)) :
    (∃ f v, ScanRelation.PairedPath o q.frozen q.actual f v ∧ ScanFinished.Finished o entry f v) ∨
      ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o q.frozen q.actual c.logical.frozen c.actual := by
  obtain ⟨tp⟩ := ScanTemplateSetup.setup o entry originFrame entryLive b q
  obtain ⟨f,v,path,⟨data⟩⟩ := ScanTemplateCall.invoke o entry originFrame entryLive b q tp
  rcases ScanTemplateTail.after_call o entry originFrame entryLive b r q tp data with ⟨t,u,suffix_,finish⟩ | ⟨c,suffix_⟩
  · exact Or.inl ⟨t,u,tp.path.trans (path.trans suffix_),finish⟩
  · exact Or.inr ⟨c,tp.path.trans (path.trans suffix_)⟩
#print axioms execute
end SInline.ScanTemplate
