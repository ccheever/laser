import SInline.ScanRelation

-- @ref LLP 0002.003#118-s4-the-route — retain actual caller continuations through paired administrative sequence steps.
namespace SInline.ScanTasks
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2.ScanProgress

theorem seq_pair (o : S4Shape.V2.ScanProgress.Origin) (f v : Config)
    (todoF : f.todo = .stmt (.seq firstF secondF) :: restF)
    (todoV : v.todo = .stmt (ScanCode.rewrite (.seq firstV secondV)) :: restV) :
    ScanRelation.PairedPath o f v
      {f with todo := (.stmt firstF :: .stmt secondF :: restF)}
      {v with todo := (.stmt (ScanCode.rewrite firstV) :: .stmt (ScanCode.rewrite secondV) :: restV)} := by
  refine ⟨Path.todoStep lexerS3 o.af f ?_,Path.todoStep inlineProgram o.av v ?_,Hoare.ByteEffect.refl _ _⟩
  · simp only [step,perform,todoF,performStmt,Pure.pure,Except.pure]
  · simp only [step,perform,todoV,ScanCode.rewrite,_root_.inlineBody,performStmt,Pure.pure,Except.pure]

#print axioms seq_pair
end SInline.ScanTasks
