import SInline.ScanTokenRows
import SInline.ScanDecimalNoExponent
import SInline.ScanDecimalAfterCall

-- @ref LLP 0002.003#118-s4-the-route — close both decimal routes, including the actual overflow helper call, before common cloned emission.
namespace SInline.ScanDecimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem route : ScanTokenRows.Route ScanProgress.Decimal := by
   intro o entry originFrame live b r selected
   obtain ⟨q,entryPath⟩ := ScanDecimalEntry.enter o entry originFrame live b r selected
   obtain ⟨np⟩ := ScanDecimalPoint.point o entry b q selected
   cases accepted : np.exponent with
   | false =>
     obtain ⟨c,path⟩ := ScanDecimalNoExponent.no_exponent o entry b r q np accepted
     exact Or.inr ⟨c,entryPath.trans path⟩
   | true =>
     obtain ⟨cp⟩ := ScanDecimalCallPoint.point o entry b q np accepted
     obtain ⟨f,v,result,callPath,data⟩ := ScanNumberCall.invoke o entry b q np cp
     have before := entryPath.trans (np.path.trans (cp.path.trans callPath))
     rcases ScanDecimalAfterCall.after_call o entry b r q np cp data with ⟨t,u,path,finish⟩ | ⟨c,path⟩
     · exact Or.inl ⟨t,u,before.trans path,finish⟩
     · exact Or.inr ⟨c,before.trans path⟩

#print axioms route
end SInline.ScanDecimal
