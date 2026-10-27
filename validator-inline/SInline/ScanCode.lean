import SInline.QuoteChecks
import SInline.CodeContext
import S4Shape.V2.Scan.Initialization

-- @ref LLP 0002.003#118-s4-the-route — map only scan-local control and preserve the enclosing caller continuation literally.
namespace SInline.ScanCode
open Validator Showcase.FragmentV1
open S4Shape.V2.ScanProgress
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

 def rewrite := _root_.inlineBody S4Shape.V2.shapeProgram.functions
 def outer := rewrite S4Shape.V2.ScanProgress.outer
 def prep := rewrite S4Shape.V2.ScanProgress.prep
 def body := rewrite S4Shape.V2.ScanProgress.body
 def tail (entry : Config) : List Task := .stmt ret::entry.todo
 def headTasks (previous : Option (List Nat)) (tail : List Task) : List Task :=
   .loopHead prep condition annotation body previous::tail
 def marker (finish cursor : Nat) (tail : List Task) : List Task :=
   .loopNext prep condition annotation body [finish-cursor]::tail

 theorem body_shape : inlineScan.body = .seq initialization (.seq outer ret) := by
   rw [inline_scan_body]
   rfl
 theorem outer_shape : outer = .while prep condition annotation body := rfl
 theorem prep_shape : prep = .seq .skip .skip := rfl
 theorem initialization_shape : initialization = .seq .skip (.assign "i@1393" (.local "start@1300")) := rfl
 theorem cursor_decl : inlineScan.locals.find? (·.name == "i@1393") =
   some ⟨"i@1393",.int .w64 .unsigned .size,"i@1393"⟩ := rfl

#print axioms body_shape
end SInline.ScanCode
