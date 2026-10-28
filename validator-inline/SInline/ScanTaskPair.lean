import SInline.ScanRelation
import S4Shape.V2.RootMemory.CallLockstep

-- @ref LLP 0002.003#118-s4-the-route — pair administrative task changes and read-only helper tails without requiring a header invariant at an internal cursor.
namespace SInline.ScanTaskPair
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.ScanProgress (Path)

 theorem pair (o : S4Shape.V2.ScanProgress.Origin) (f v : Config)
    (first : step lexerS3 f = .next {f with todo := todoF})
    (second : step inlineProgram v = .next {v with todo := todoV}) :
    ScanRelation.PairedPath o f v {f with todo := todoF} {v with todo := todoV} :=
   ⟨Path.todoStep lexerS3 o.af f first,Path.todoStep inlineProgram o.av v second,ByteEffect.refl _ _⟩

 theorem read (pathF : Path lexerS3 o.af f t) (pathV : Path inlineProgram o.av v u)
    (_effectF : Effect LaserFragment.fn_934 f t (fun _ => False))
    (effectV : Effect inlineScan v u (fun _ => False)) : ScanRelation.PairedPath o f v t u :=
   ⟨pathF,pathV,S4Shape.V2.RootMemory.CallLockstep.effect_bytes (effectV.weaken (fun _ h => h.elim))⟩

 theorem seq (o : S4Shape.V2.ScanProgress.Origin) (f v : Config)
    (todoF : f.todo = .stmt (.seq a b) :: restF) (todoV : v.todo = .stmt (.seq c d) :: restV) :
    ScanRelation.PairedPath o f v {f with todo := .stmt a :: .stmt b :: restF}
      {v with todo := .stmt c :: .stmt d :: restV} :=
   pair o f v (by simp [step,perform,todoF,performStmt,Pure.pure,Except.pure])
     (by simp [step,perform,todoV,performStmt,Pure.pure,Except.pure])

#print axioms read
end SInline.ScanTaskPair
