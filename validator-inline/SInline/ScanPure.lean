import SInline.ScanControl
import S4Shape.V2.ScanJoint.ControlSelect

-- @ref LLP 0002.003#118-s4-the-route — reuse successful finite V2 scalar and selector certificates at internal cursors without requiring a loop-header Sync.
namespace SInline.ScanPure
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanJoint
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem path (live : LiveFrame inlineScan c) (agree : Agrees c.frame c.state env)
    (todo : c.todo = .stmt (ScanCode.rewrite code) :: rest)
    (run : pureExec S4Shape.V2.shapeScan.locals readonly env code = .ok (out,.normal)) :
    ∃ t, S4Shape.V2.ScanProgress.Path inlineProgram a c t ∧ LiveFrame inlineScan t ∧ t.frame = c.frame ∧
      LocalEffect c.frame readonly c.state t.state ∧ Agrees t.frame t.state out ∧ t.todo = rest := by
   exact control_path live agree todo
     (ControlPureRewrite.extend ScanCode.rewrite (CodeContext.inline_homomorphic _)
       S4Shape.V2.shapeScan.locals inlineScan.locals CallerDeclarations.scan readonly code env out .normal run)

 theorem select (live : LiveFrame inlineScan c) (agree : Agrees c.frame c.state env)
    (todo : c.todo = .stmt (ScanCode.rewrite (.ite prep condition yes no)) :: rest)
    (run : pureExec S4Shape.V2.shapeScan.locals readonly env prep = .ok (out,.normal))
    (test : Symbolic.eval out noLengths condition = .ok (.bool flag)) :
    ∃ t, S4Shape.V2.ScanProgress.Path inlineProgram a c t ∧ LiveFrame inlineScan t ∧ t.frame = c.frame ∧
      LocalEffect c.frame readonly c.state t.state ∧ Agrees t.frame t.state out ∧
      t.todo = .stmt (ScanCode.rewrite (if flag then yes else no)) :: rest := by
   have run' := ControlPureRewrite.extend ScanCode.rewrite (CodeContext.inline_homomorphic _)
     S4Shape.V2.shapeScan.locals inlineScan.locals CallerDeclarations.scan readonly prep env out .normal run
   have result := control_select_path (p := inlineProgram) (a := a) live agree todo run' test
   cases flag <;> exact result

#print axioms path
#print axioms select
end SInline.ScanPure
