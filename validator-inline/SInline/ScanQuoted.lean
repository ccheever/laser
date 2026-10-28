import SInline.ScanString
import SInline.ScanTemplate
import SInline.ScanColor

-- @ref LLP 0002.003#118-s4-the-route — exhaust the frozen quoted selector and join each checked actual inline arm to the shared token interface.
namespace SInline.ScanQuoted
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2 ScanJoint.Quoted
 theorem route : ScanTokenRows.Route ScanProgress.Quoted := by
  intro o entry originFrame live b r selected
  have flavor : ∃ f : Flavor, byteAt o.af b.logical.frozen.state.mem b.logical.cursor = f.byte := by
    rcases selected.2.2 with string | template | color
    · exact ⟨.stringLiteral,string⟩
    · exact ⟨.template,template⟩
    · exact ⟨.color,color⟩
  obtain ⟨f,eq⟩ := flavor
  obtain ⟨q⟩ := ScanQuotedEntry.quoted_entry o entry originFrame live b r f selected.1 eq
  cases f with
  | stringLiteral =>
    rcases ScanString.execute o entry b r q with ⟨t,u,path,finish⟩ | ⟨c,path⟩
    · exact Or.inl ⟨t,u,q.path.trans path,finish⟩
    · exact Or.inr ⟨c,q.path.trans path⟩
  | template =>
    rcases ScanTemplate.execute o entry originFrame live b r q with ⟨t,u,path,finish⟩ | ⟨c,path⟩
    · exact Or.inl ⟨t,u,q.path.trans path,finish⟩
    · exact Or.inr ⟨c,q.path.trans path⟩
  | color =>
    rcases ScanColor.execute o entry b r q with ⟨t,u,path,finish⟩ | ⟨c,path⟩
    · exact Or.inl ⟨t,u,q.path.trans path,finish⟩
    · exact Or.inr ⟨c,q.path.trans path⟩
#print axioms route
end SInline.ScanQuoted
