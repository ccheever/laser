import Validator.Showcase.LexerCore.Rules.Certificates

-- @ref LLP 0002.003#118-s4-the-route — compose small literal replay certificates without unfolding unselected continuation trees.
namespace S4Shape.V2.ScanValues.Lockstep
open Validator Showcase.FragmentV1 Hoare.CoreRules.Symbolic

theorem control_ite_true
    (prepare : execControl atom locals readonly lengths env prep = .ok (ready,.normal))
    (test : eval ready lengths condition = .ok (.bool true))
    (branch : execControl atom locals readonly lengths ready yes = .ok (out,flow)) :
    execControl atom locals readonly lengths env (.ite prep condition yes no) = .ok (out,flow) := by
  simpa only [execControl,prepare,Bind.bind,Except.bind,test,Value.asBool,
    Bool.true_eq,ite_true,Pure.pure,Except.pure] using branch

theorem seq_continue
    (first : execControl atom locals readonly lengths env left = .ok (out,.continueLoop)) :
    execControl atom locals readonly lengths env (.seq left right) = .ok (out,.continueLoop) := by
  simp only [execControl,first,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms control_ite_true
#print axioms seq_continue
end S4Shape.V2.ScanValues.Lockstep
