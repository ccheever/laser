import Validator.Showcase.LexerCore.Rules.PureCertificates

/-!
[inferred] Select an already-proved scalar branch without reducing its body.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — shallow checked conditional certificates.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic
 theorem pure_if_true (test : eval env lengths condition = .ok (.bool true))
    (branch : exec locals readonly lengths env yes = .ok result) :
    exec locals readonly lengths env (.ite .skip condition yes no) = .ok result := by
  simpa only [exec,test,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,↓reduceIte] using branch
end Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic
